//! The socket half of a gameplay connection: what it reads becomes a queue of whole messages, and what
//! its session queued is scrambled and written. It runs no handler.
//!
//! Reference: `src/server/game/Server/WorldSocket.cpp`. The socket reads a header and a body, builds the
//! packet and hands it to its session with `WorldSession::QueuePacket` (`WorldSocket.cpp:496`); the
//! session's handlers run later, from the world's update (`WorldSessionMgr::UpdateSessions`) or from the
//! update of the map its player is in (`Map::Update`, `Map.cpp:442-456`). What a session sends goes the
//! other way: `WorldSession::SendPacket` puts it on the socket's queue and the socket writes it. Two
//! messages never reach a session: `CMSG_PING` is answered by the socket itself
//! (`WorldSocket.cpp:418-430`, `HandlePing`), and so is this world's `GAME_CMSG_PING_REQUEST`.
//!
//! The handshake before the queue - the version message, the seed exchange and the travel claim - is
//! the socket's as well (`WorldSocket::HandleAuthSession`), and is still written in `WorldSession.rs`.

use std::collections::VecDeque;
use std::future::Future;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::Mutex;
use std::task::Poll;

use common::logging::LogLevel;
use shared::cryptography::AuthCrypt;
use shared::network::socket::SessionIo;

use crate::server::packets::misc_packets;
use crate::server::protocol::FrameError;
use crate::server::world_session::WorldSession;

/// `GAME_CMSG_PING_REQUEST` (`0x800D`): answered here, as the reference's socket answers `CMSG_PING`.
pub(crate) const GAME_PING: u16 = 0x800D;

/// The two queues between a socket and its session, and the flags each side reads.
///
/// Reference: the session's receive queue (`LockedQueue<WorldPacket*> _recvQueue`, `WorldSession.h:1329`)
/// and the socket's send queue (`WorldSocket::SendPacket`, `_bufferQueue`).
#[derive(Default)]
pub struct SessionQueues {
    /// Whole messages the client sent, header and bytes, oldest first.
    incoming: Mutex<VecDeque<(u16, Vec<u8>)>>,
    /// Whole frames to send, plaintext: the socket scrambles them with the connection's own cipher.
    outgoing: Mutex<Vec<Vec<u8>>>,
    /// Wakes the socket when frames were queued, or when the session asks it to close.
    wake: tokio::sync::Notify,
    /// The socket has gone: the world removes the session on its next update
    /// (`WorldSession::HandleSocketClosed`, `WorldSessionMgr.cpp:135`).
    closed: AtomicBool,
    /// The session asked the socket to close once what is queued has been written
    /// (`WorldSession::KickPlayer`).
    kicked: AtomicBool,
    /// The player id the session drew, zero before: how a running copy finds the session of a player
    /// inside it (the reference reaches it as `player->GetSession()`).
    player: AtomicU32,
}

impl SessionQueues {
    /// Empty queues for a connection that has said nothing yet.
    pub fn new() -> Self {
        Self::default()
    }

    /// A whole message the client sent (`WorldSession::QueuePacket`).
    pub(crate) fn queue_packet(&self, header: u16, message: Vec<u8>) {
        if let Ok(mut incoming) = self.incoming.lock() {
            incoming.push_back((header, message));
        }
    }

    /// The oldest message, when `accept` takes its header; nothing otherwise. A message the filter
    /// refuses stays at the front, so messages are handled in the order they came
    /// (`LockedQueue::next(packet, checker)`).
    pub(crate) fn next(&self, accept: impl Fn(u16) -> bool) -> Option<(u16, Vec<u8>)> {
        let mut incoming = self.incoming.lock().ok()?;
        let header = incoming.front()?.0;
        if accept(header) {
            incoming.pop_front()
        } else {
            None
        }
    }

    /// Queue frames for the socket to write (`WorldSession::SendPacket`), and wake it.
    pub(crate) fn send(&self, frames: &[Vec<u8>]) {
        if let Ok(mut outgoing) = self.outgoing.lock() {
            outgoing.extend(frames.iter().cloned());
        }
        self.wake.notify_one();
    }

    /// Everything queued to send, taken.
    pub(crate) fn take_outgoing(&self) -> Vec<Vec<u8>> {
        match self.outgoing.lock() {
            Ok(mut outgoing) => std::mem::take(&mut *outgoing),
            Err(_) => Vec::new(),
        }
    }

    /// Ask the socket to close after writing what is queued.
    pub(crate) fn kick(&self) {
        self.kicked.store(true, Ordering::Release);
        self.wake.notify_one();
    }

    /// Whether the session asked to close.
    pub(crate) fn is_kicked(&self) -> bool {
        self.kicked.load(Ordering::Acquire)
    }

    /// The socket has gone.
    pub(crate) fn close(&self) {
        self.closed.store(true, Ordering::Release);
    }

    /// Whether the socket has gone.
    pub(crate) fn is_closed(&self) -> bool {
        self.closed.load(Ordering::Acquire)
    }

    /// Remember the player id the session drew.
    pub(crate) fn set_player(&self, player: u32) {
        self.player.store(player, Ordering::Release);
    }

    /// The player id the session drew, zero before.
    pub(crate) fn player(&self) -> u32 {
        self.player.load(Ordering::Acquire)
    }
}

/// What woke the socket.
enum Woken {
    Read(std::io::Result<usize>),
    Queued,
}

/// Wait for the client's next bytes or for the session's next frames, whichever comes first. Neither is
/// a poll: a read that loses the race has read nothing (a socket read is cancel-safe).
async fn read_or_wake(io: &mut SessionIo, buffer: &mut [u8], wake: &tokio::sync::Notify) -> Woken {
    let mut read = std::pin::pin!(io.read(buffer));
    let mut queued = std::pin::pin!(wake.notified());
    std::future::poll_fn(|cx| {
        if let Poll::Ready(result) = read.as_mut().poll(cx) {
            return Poll::Ready(Woken::Read(result));
        }
        if let Poll::Ready(()) = queued.as_mut().poll(cx) {
            return Poll::Ready(Woken::Queued);
        }
        Poll::Pending
    })
    .await
}

/// The socket's loop, once the handshake is done: write what the session queued, cut what the client
/// sent into whole messages and queue them, and wait for either side. It ends when the client closes,
/// when a message cannot be framed, when a write fails, when the session asked to close, or when the
/// world is closing; the queues are then marked closed and the world unloads the session.
///
/// `creation` says the connection is on the character-creation screen, whose inbound trace lines and
/// closing line are its own (the wording the conversation had before its loop moved here).
pub(crate) async fn run(
    session: &WorldSession,
    queues: &SessionQueues,
    io: &mut SessionIo,
    peer: &str,
    crypt: &mut AuthCrypt,
    creation: bool,
) {
    let mut pending: Vec<u8> = Vec::new();
    let mut buffer = vec![0u8; 1024];
    // A message that never finishes framing is otherwise invisible: the client sends one, this world
    // waits for bytes that are not coming, and all the client can say is its own connection error. It
    // happens when a header's row disagrees with the client's own packing, so a wait longer than a
    // client tolerates is said out loud, once.
    let mut stalled: Option<(u16, usize, std::time::Instant)> = None;
    'connection: loop {
        // The world is going down (`KickAll`): a socket that keeps turning would answer a client that is
        // being kicked.
        if session.closing() {
            break;
        }
        // What the session queued, scrambled with this connection's own cipher and written in one go.
        let frames = queues.take_outgoing();
        if !frames.is_empty() {
            let mut answer = Vec::new();
            for frame in &frames {
                answer.extend_from_slice(frame);
            }
            crypt.encrypt(&mut answer);
            if let Err(error) = io.write_all(&answer).await {
                session.say(
                    LogLevel::Warn,
                    format!("Gameplay connection from {peer} could not be answered: {error}"),
                );
                break;
            }
            // The batch the client has just been handed is evidence the moment it is sent: put it on
            // the disk now, so a program killed moments later still holds its last messages
            // (`server/Capture.rs`, FLUSH_EVERY is the bound for everything else).
            crate::server::capture::flush();
            session.log.out(
                LogLevel::Debug,
                "network.trace",
                format!(
                    "trace {peer} game out {} bytes: {}",
                    answer.len(),
                    shared::network::socket::hex(&answer[..answer.len().min(64)])
                ),
            );
        }
        if queues.is_kicked() {
            break;
        }

        // Everything already unscrambled, cut into whole messages.
        while let Some(bytes) = pending.first_chunk::<2>() {
            let header = u16::from_le_bytes(*bytes);
            // The table decides where the message ends: a counted field carries its own count, so the
            // walk is exact for every header the protocol has, not just the ones answered.
            let used = match crate::server::protocol::decode_game_message(&pending, true) {
                Ok((frame, used)) => {
                    if creation {
                        session.log.out(
                            LogLevel::Debug,
                            "network.trace",
                            format!(
                                "trace {peer} game in  {} bytes, {}",
                                used,
                                crate::server::protocol::label(frame.header())
                            ),
                        );
                    }
                    used
                }
                Err(FrameError::Incomplete { needed }) => {
                    let now = std::time::Instant::now();
                    let held = pending.len();
                    match stalled {
                        Some((seen, seen_len, since)) if seen == header && seen_len == held => {
                            if now.duration_since(since) >= std::time::Duration::from_millis(900) {
                                session.say(
                                    LogLevel::Warn,
                                    format!(
                                        "Gameplay connection from {peer}: a message with header 0x{header:04X} has been waiting {held} byte(s) for {} ms, and the row needs at least {needed}; the client is not sending the rest. The bytes so far are {}.",
                                        now.duration_since(since).as_millis(),
                                        shared::network::socket::hex(&pending[..pending.len().min(64)])
                                    ),
                                );
                                stalled = None;
                            }
                        }
                        _ => stalled = Some((header, held, now)),
                    }
                    break;
                }
                Err(error) => {
                    let said = if creation {
                        format!(
                            "Gameplay connection from {peer}: a message with header 0x{header:04X} cannot be framed ({error}), so the stream cannot be split any further. The bytes so far are {}.",
                            shared::network::socket::hex(&pending[..pending.len().min(64)])
                        )
                    } else {
                        format!(
                            "Gameplay connection from {peer}: a message could not be framed ({error}); the load stops here."
                        )
                    };
                    session.say(LogLevel::Warn, said);
                    break 'connection;
                }
            };
            let message: Vec<u8> = pending.drain(..used).collect();

            // One complete incoming frame: the capture records the wire layer, after ARC4 came off.
            crate::server::capture::record("CToS", header, &message);

            if creation {
                session.log.out(
                    LogLevel::Debug,
                    "network.trace",
                    format!(
                        "trace {peer} game in  {} bytes: {}",
                        message.len(),
                        shared::network::socket::hex(&message[..message.len().min(64)])
                    ),
                );
            }

            // `GAME_CMSG_PING_REQUEST`: the client asks to be pinged back, and the answer is the ping
            // reply - `0x000D` and the value this world runs with, **not** the request echoed
            // (`ASURA/crates/asura-world/src/connection.rs:579-587`, `handle_ping_request`). The
            // socket answers it, as the reference's socket answers `CMSG_PING`.
            if header == GAME_PING {
                session.send(
                    peer,
                    &[misc_packets::ping_reply(session.world.settings().ping_value)],
                    "the ping reply",
                );
                continue;
            }
            queues.queue_packet(header, message);
        }

        match read_or_wake(io, &mut buffer, &queues.wake).await {
            Woken::Queued => {}
            Woken::Read(Ok(0)) => {
                if creation {
                    session.say(LogLevel::Debug, format!("Gameplay connection from {peer} closed."));
                }
                break;
            }
            Woken::Read(Ok(count)) => {
                // The asks after the seed are scrambled with the key both sides derive.
                let mut plain = buffer[..count].to_vec();
                crypt.decrypt(&mut plain);
                pending.extend_from_slice(&plain);
            }
            Woken::Read(Err(error)) => {
                session.say(
                    LogLevel::Warn,
                    format!("Gameplay connection from {peer} could not be read: {error}"),
                );
                break;
            }
        }
    }
    queues.close();
    let _ = io.close().await;
}

//! Every gameplay session the world holds, and the update that runs their messages.
//!
//! Reference: `src/server/game/Server/WorldSessionMgr.cpp`. A socket that finished its handshake hands
//! its session over with `AddSession`, which only queues it (`_addSessQueue`); the world's own update
//! takes the queue in `UpdateSessions` (`WorldSessionMgr.cpp:116-122`, `AddSession_`), then updates every
//! session with the world's filter, and unloads a session whose socket has gone
//! (`WorldSessionMgr.cpp:125-160`, `HandleSocketClosed`). The messages a player in a map may have handled
//! inside that map's update are left for it: `Map::Update` updates each of its players' sessions with the
//! map's filter (`Map.cpp:442-456`).
//!
//! Which message runs where is the reference's opcode table: every handler is marked `PROCESS_INPLACE`,
//! `PROCESS_THREADSAFE` or `PROCESS_THREADUNSAFE` (`Opcodes.cpp`), and the two filters read that mark
//! (`WorldSession.cpp:66-107`).

use std::sync::{Arc, Mutex};

use crate::server::world_session::{Live, WorldSession};

/// Where a message's handler may run (`OpcodeHandler::ProcessingPlace`, `Opcodes.h`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ProcessingPlace {
    /// Wherever the session is updated first (`PROCESS_INPLACE`).
    InPlace,
    /// Inside the update of the map the player is in, when it is in one (`PROCESS_THREADSAFE`).
    ThreadSafe,
    /// Only in the world's own update (`PROCESS_THREADUNSAFE`).
    ThreadUnsafe,
}

/// Which update is reading a session's messages.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PacketFilter {
    /// `WorldSessionFilter`: the world's update.
    World,
    /// `MapSessionFilter`: the update of the map the player is in.
    Map,
}

impl PacketFilter {
    /// Whether this update handles a message marked `place`, for a player that is or is not in a map
    /// (`MapSessionFilter::Process`, `WorldSession.cpp:66-84`; `WorldSessionFilter::Process`,
    /// `WorldSession.cpp:88-107`).
    pub(crate) fn accepts(self, place: ProcessingPlace, in_world: bool) -> bool {
        match (self, place) {
            (_, ProcessingPlace::InPlace) => true,
            (PacketFilter::Map, ProcessingPlace::ThreadUnsafe) => false,
            (PacketFilter::Map, ProcessingPlace::ThreadSafe) => in_world,
            (PacketFilter::World, ProcessingPlace::ThreadUnsafe) => true,
            (PacketFilter::World, ProcessingPlace::ThreadSafe) => !in_world,
        }
    }
}

/// One session the world holds: what it is for its whole life, and what it is doing.
pub struct LiveSession {
    pub(crate) session: WorldSession,
    pub(crate) live: Mutex<Live>,
}

impl LiveSession {
    /// Handle this session's messages that `filter` takes (`WorldSession::Update`).
    pub(crate) fn update(&self, filter: PacketFilter) {
        if let Ok(mut live) = self.live.lock() {
            self.session.update(&mut live, filter);
        }
    }

    /// Update the player's body by the map's clock (`Player::Update`, from `Map::Update`, `Map.cpp:489`).
    pub(crate) fn update_player(&self) {
        if let Ok(mut live) = self.live.lock() {
            self.session.update_player(&mut live);
        }
    }
}

/// Every session the world holds.
#[derive(Default)]
pub struct WorldSessionMgr {
    /// Sessions whose socket finished its handshake, waiting for the world's next update.
    add_queue: Mutex<Vec<Arc<LiveSession>>>,
    /// Sessions the world updates.
    sessions: Mutex<Vec<Arc<LiveSession>>>,
}

impl WorldSessionMgr {
    /// No sessions.
    pub fn new() -> Self {
        Self::default()
    }

    /// Hand a session to the world (`WorldSessionMgr::AddSession`): it is taken on the next update.
    pub(crate) fn add_session(&self, session: Arc<LiveSession>) {
        if let Ok(mut queue) = self.add_queue.lock() {
            queue.push(session);
        }
    }

    /// The world's pass over its sessions (`WorldSessionMgr::UpdateSessions`): new sessions are taken and
    /// enter the world, a session whose socket has gone is unloaded, and every other one handles the
    /// messages the world's filter takes.
    pub(crate) fn update_sessions(&self) {
        let added: Vec<Arc<LiveSession>> = match self.add_queue.lock() {
            Ok(mut queue) => std::mem::take(&mut *queue),
            Err(_) => Vec::new(),
        };
        for session in added {
            // `AddSession_`: the session is the world's from here on, and what a login does with it -
            // here, the block the world sends unasked - is done now.
            if let Ok(mut live) = session.live.lock() {
                session.session.enter_world(&mut live);
            }
            if let Ok(mut sessions) = self.sessions.lock() {
                sessions.push(session);
            }
        }

        let all: Vec<Arc<LiveSession>> = match self.sessions.lock() {
            Ok(sessions) => sessions.clone(),
            Err(_) => return,
        };
        for session in all {
            if session.session.queues.is_closed() {
                // `HandleSocketClosed`, then `LogoutPlayer`: the session leaves the world.
                if let Ok(mut sessions) = self.sessions.lock() {
                    sessions.retain(|held| !Arc::ptr_eq(held, &session));
                }
                if let Ok(mut live) = session.live.lock() {
                    session.session.logout(&mut live);
                }
                continue;
            }
            session.update(PacketFilter::World);
        }
    }

    /// The session of a player in a copy, by the queue the copy holds for it (`player->GetSession()`).
    /// Not by its player number: that number is its copy's own, and another copy has the same one.
    pub(crate) fn by_outbox(
        &self,
        outbox: &Arc<crate::server::world_socket::SessionQueues>,
    ) -> Option<Arc<LiveSession>> {
        let sessions = self.sessions.lock().ok()?;
        sessions
            .iter()
            .find(|session| Arc::ptr_eq(&session.session.queues, outbox))
            .map(Arc::clone)
    }

    /// Ask every session's socket to close after what it has queued (`WorldSessionMgr::KickAll`).
    pub fn kick_all(&self) {
        let queued: Vec<Arc<LiveSession>> = match self.add_queue.lock() {
            Ok(queue) => queue.clone(),
            Err(_) => Vec::new(),
        };
        let held: Vec<Arc<LiveSession>> = match self.sessions.lock() {
            Ok(sessions) => sessions.clone(),
            Err(_) => Vec::new(),
        };
        for session in queued.iter().chain(held.iter()) {
            session.session.queues.kick();
        }
    }

    /// How many sessions the world holds.
    pub fn len(&self) -> usize {
        self.sessions.lock().map(|sessions| sessions.len()).unwrap_or(0)
    }

    /// Whether the world holds no session.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The reference's two filters, case by case (`WorldSession.cpp:66-107`).
    #[test]
    fn the_two_filters_split_the_messages_as_the_reference_does() {
        use ProcessingPlace::*;
        assert!(PacketFilter::World.accepts(InPlace, true));
        assert!(PacketFilter::Map.accepts(InPlace, true));
        assert!(PacketFilter::World.accepts(ThreadUnsafe, true));
        assert!(!PacketFilter::Map.accepts(ThreadUnsafe, true));
        assert!(PacketFilter::Map.accepts(ThreadSafe, true), "a player in a map: the map runs it");
        assert!(!PacketFilter::World.accepts(ThreadSafe, true));
        assert!(!PacketFilter::Map.accepts(ThreadSafe, false), "a player not in a map: the world runs it");
        assert!(PacketFilter::World.accepts(ThreadSafe, false));
    }
}

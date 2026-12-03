//! The movement family: the messages that say where an agent is, where it wants to go and which way
//! it faces.
//!
//! Reference: `src/server/game/Handlers/MovementHandler.cpp`, whose `HandleMovementOpcodes`-family
//! members read the message and call into the movement objects. The behaviours are ASURA's, ported
//! whole - `ASURA/crates/asura-world/src/agent.rs:710` (`handle_move_to_coord`), `:887`
//! (`handle_position_update`), `:1062` (`handle_cancel_movement`) and `:1117` (`handle_last_position`).
//!
//! What lives here is the translation only: the message's fields, and the answer written to the
//! connection that sent it. What the message does is the running copy's
//! (`game/src/Districts/Running.rs`: `walk_to`, `report_position`, `cancel_walk`, `stopping_point`),
//! which also tells the others in the copy - so a body no connection owns walks by the same rules. The
//! doorway check a report can make is the clock's business too: `RunningCopy::step` decides it on the
//! segment the agent's own advance walked (`ASURA/crates/asura-world/src/instance.rs:290-308`), and
//! `cross_portal` serves it.
//!
//! Each handler is an `impl WorldSession` method the session's dispatch calls by header.

use common::logging::LogLevel;
use shared::cryptography::AuthCrypt;
use shared::network::socket::SessionIo;

use crate::districts::WalkAsked;
use crate::server::world_session::{Connection, WorldSession};

impl WorldSession {
    /// `GAME_CMSG_MOVE_TO_COORD` (`0x803E`): the agent is asked to walk to a point.
    ///
    /// `ASURA/crates/asura-world/src/agent.rs:710` (`handle_move_to_coord`), ported whole: the finder
    /// is asked for a path from where the agent stands; an empty path sends **nothing** (GWPS
    /// checks `0 < agent->waypoints.len`), and the answer is the finder's first waypoint -
    /// not the client's destination - because the client predicts a straight line and a straight line
    /// through a wall is what this message corrects.
    ///
    /// A click the finder refuses is answered as retail answers it, not as ASURA does (nothing): a leg
    /// cut short where the ground ends and a stop when it is walked, or a bare stop
    /// (`recordings/client/feature/movement/click-unwalkable.jsonl` seq 407-469, 528-533;
    /// `RunningCopy::walk_to`). A map with no graph still sends nothing.
    pub(crate) async fn answer_move_to_coord(
        &self,
        state: &mut Connection,
        io: &mut SessionIo,
        peer: &str,
        message: &[u8],
        crypt: &mut AuthCrypt,
    ) {
        let body = &message[2..];
        if body.len() < 12 {
            self.say(
                LogLevel::Warn,
                format!(
                    "Gameplay connection from {peer}: a walk request is {} bytes and its point needs 16; it cannot be read.",
                    message.len()
                ),
            );
            return;
        }
        let destination = (
            f32::from_le_bytes([body[0], body[1], body[2], body[3]]),
            f32::from_le_bytes([body[4], body[5], body[6], body[7]]),
        );
        let plane = u32::from_le_bytes([body[8], body[9], body[10], body[11]]) as u16;
        let to = crate::terrain::Pos {
            x: destination.0,
            y: destination.1,
            plane,
        };
        let graphs = std::sync::Arc::clone(self.world.graphs());
        let player_id = state.player_id();
        let asked = match state.copy().map(|copy| copy.lock()) {
            Some(Ok(mut copy)) => copy.walk_to(player_id, to, &graphs),
            _ => WalkAsked::NoBody,
        };
        match asked {
            WalkAsked::NoBody => {}
            WalkAsked::Walking(reply) => {
                if !reply.is_empty() {
                    self.send_quiet(io, peer, crypt, &reply, "the walk").await;
                }
            }
            WalkAsked::Stopped(stop) => {
                self.say(
                    LogLevel::Debug,
                    format!(
                        "Gameplay connection from {peer}: no path and no ground toward ({:.1}, {:.1}) plane {plane}: the agent is stopped.",
                        destination.0, destination.1
                    ),
                );
                self.send_quiet(io, peer, crypt, &[stop], "the stop").await;
            }
            WalkAsked::Standing { agent_id, from } => {
                self.say(
                    LogLevel::Debug,
                    format!(
                        "Gameplay connection from {peer}: agent {agent_id} cannot walk from ({:.1}, {:.1}) plane {} to ({:.1}, {:.1}) plane {plane}: standing still, and nothing is sent.",
                        from.x, from.y, from.plane, destination.0, destination.1
                    ),
                );
            }
        }
    }

    /// `GAME_CMSG_ROTATE_PLAYER` (`0x8040`, ten bytes): the player turned by key - `[angle, amount]`,
    /// both IEEE floats carried as dwords (Rurik, `authsrv.py:13654-13663`).
    ///
    /// The reference turns a player in `HandleMovementOpcodes` (`MSG_MOVE_SET_FACING`,
    /// `src/server/game/Server/Protocol/Opcodes.cpp:349`), so it is here. The answer is retail's:
    /// `0x002E` `[agent, the same angle, 2.0944]` to the turner, for the `+inf` "still turning" form
    /// and for the final angle alike (`recordings/client/feature/movement/strafe-and-turn.jsonl` seq
    /// 1548 -> 1555 and 1661 -> 1667); the facing is kept in the running copy (`RunningCopy::turn`).
    /// The second field, the amount, was 1.0 in both and is not read.
    pub(crate) async fn answer_rotate_player(
        &self,
        state: &mut Connection,
        io: &mut SessionIo,
        peer: &str,
        message: &[u8],
        crypt: &mut AuthCrypt,
    ) {
        let body = &message[2..];
        if body.len() < 8 {
            self.say(
                LogLevel::Warn,
                format!(
                    "Gameplay connection from {peer}: a turn is {} bytes and needs 10; it cannot be read.",
                    message.len()
                ),
            );
            return;
        }
        let angle_bits = u32::from_le_bytes([body[0], body[1], body[2], body[3]]);
        let player_id = state.player_id();
        let answer = match state.copy().map(|copy| copy.lock()) {
            Some(Ok(mut copy)) => copy.turn(player_id, angle_bits),
            _ => None,
        };
        let Some(answer) = answer else {
            return;
        };
        self.say(
            LogLevel::Debug,
            format!(
                "Gameplay connection from {peer}: the player turned to {} (0x{angle_bits:08X}); the turn is echoed.",
                f32::from_bits(angle_bits)
            ),
        );
        self.send_quiet(io, peer, crypt, &[answer], "the turn").await;
    }

    /// `GAME_CMSG_POSITION_UPDATE` (`0x803D`): where the client is, and the offset it is walking in.
    ///
    /// `ASURA/crates/asura-world/src/agent.rs:887` (`handle_position_update`), ported whole: the report
    /// is adopted under its elapsed-time budget, a manual walk follows the offset through the map's
    /// connected cells (`walk_direction`), and the answer is the direction, the movement type and the
    /// destination - the live capture's own order (`agent.rs:1000-1029`). A report that is not finite,
    /// or whose type is outside 1-8, is dropped exactly as it is there (`agent.rs:923-929`).
    pub(crate) async fn answer_position_update(
        &self,
        state: &mut Connection,
        io: &mut SessionIo,
        peer: &str,
        message: &[u8],
        crypt: &mut AuthCrypt,
    ) {
        let body = &message[2..];
        if body.len() < 24 {
            self.say(
                LogLevel::Warn,
                format!(
                    "Gameplay connection from {peer}: a position report is {} bytes and needs 26; it cannot be read.",
                    message.len()
                ),
            );
            return;
        }
        let position = (
            f32::from_le_bytes([body[0], body[1], body[2], body[3]]),
            f32::from_le_bytes([body[4], body[5], body[6], body[7]]),
        );
        let plane = u32::from_le_bytes([body[8], body[9], body[10], body[11]]) as u16;
        let offset = (
            f32::from_le_bytes([body[12], body[13], body[14], body[15]]),
            f32::from_le_bytes([body[16], body[17], body[18], body[19]]),
        );
        let move_type = u32::from_le_bytes([body[20], body[21], body[22], body[23]]) as u8;
        if ![position.0, position.1, offset.0, offset.1]
            .iter()
            .all(|value| value.is_finite())
            || !(1..=8).contains(&move_type)
        {
            return;
        }
        let graphs = std::sync::Arc::clone(self.world.graphs());
        let player_id = state.player_id();
        let now = std::time::Instant::now();
        let reported = match state.copy().map(|copy| copy.lock()) {
            Some(Ok(mut copy)) => {
                let report = crate::districts::Report {
                    position,
                    plane,
                    offset,
                    move_type,
                };
                copy.report_position(player_id, report, now, &graphs)
            }
            _ => None,
        };
        let Some(reported) = reported else {
            return;
        };
        self.say(
            LogLevel::Debug,
            format!(
                "Gameplay connection from {peer}: a position report ({:.1}, {:.1}) plane {plane}: {:?}, server walk running={}, {} message(s) answered.",
                position.0,
                position.1,
                reported.adopted,
                reported.walk_was_running,
                reported.reply.len()
            ),
        );
        if !reported.reply.is_empty() {
            self.send_quiet(io, peer, crypt, &reported.reply, "the walk the report asked for")
                .await;
        }
    }

    /// `GAME_CMSG_CANCEL_MOVEMENT` (`0x8028`): the client stopped walking.
    ///
    /// `ASURA/crates/asura-world/src/agent.rs:1062` (`handle_cancel_movement`): the agent's own walk is
    /// cancelled - destination to where it stands, speed to zero - and every client is told it stopped
    /// with `0x0028`. Cancelling is the load-bearing half: without it the server keeps advancing its
    /// copy along the abandoned path and answers the next click from a position the client left behind.
    pub(crate) async fn answer_cancel_movement(
        &self,
        state: &mut Connection,
        io: &mut SessionIo,
        peer: &str,
        crypt: &mut AuthCrypt,
    ) {
        let player_id = state.player_id();
        let stopped = match state.copy().map(|copy| copy.lock()) {
            Some(Ok(mut copy)) => copy.cancel_walk(player_id),
            _ => None,
        };
        let Some((stop, was_walking)) = stopped else {
            return;
        };
        self.say(
            LogLevel::Debug,
            format!(
                "Gameplay connection from {peer}: the client cancelled walking{}.",
                if was_walking {
                    " and a server-side walk was running: cancelled"
                } else {
                    ""
                }
            ),
        );
        self.send_quiet(io, peer, crypt, &[stop], "the stop").await;
    }

    /// `GAME_CMSG_LAST_POS_BEFORE_MOVE_CANCELED` (`0x8047`): the stopping point a cancel carries.
    ///
    /// `ASURA/crates/asura-world/src/agent.rs:1117` (`handle_last_position`), ported whole: a
    /// correction within the world's `MaxAllowedCorrection` and on the same plane is taken, and the
    /// answer is the movement type 9 followed by a destination at that point; a refused correction
    /// sends **nothing at all**, because the only position it could name is the server's own stale
    /// guess, and the client obeys that message - measured live as one refusal ordering a client 196.7
    /// units backwards (`agent.rs:1108-1116`). The server's own copy stops walking either way.
    pub(crate) async fn answer_last_position(
        &self,
        state: &mut Connection,
        io: &mut SessionIo,
        peer: &str,
        message: &[u8],
        crypt: &mut AuthCrypt,
    ) {
        let body = &message[2..];
        if body.len() < 12 {
            self.say(
                LogLevel::Warn,
                format!(
                    "Gameplay connection from {peer}: a stopping point is {} bytes and needs 16; it cannot be read.",
                    message.len()
                ),
            );
            return;
        }
        let position = (
            f32::from_le_bytes([body[0], body[1], body[2], body[3]]),
            f32::from_le_bytes([body[4], body[5], body[6], body[7]]),
        );
        let plane = u32::from_le_bytes([body[8], body[9], body[10], body[11]]) as u16;
        let ceiling = self.world.settings().max_allowed_correction;
        let player_id = state.player_id();
        let stopped = match state.copy().map(|copy| copy.lock()) {
            Some(Ok(mut copy)) => copy.stopping_point(player_id, position, plane, ceiling),
            _ => None,
        };
        let Some((taken, reply)) = stopped else {
            return;
        };
        self.say(
            LogLevel::Debug,
            format!(
                "Gameplay connection from {peer}: a stopping point ({:.1}, {:.1}) plane {plane} against a ceiling of {ceiling:.1}: {}.",
                position.0,
                position.1,
                if taken {
                    "taken - type 9 and a destination at that point"
                } else {
                    "refused - the agent stops and nothing is sent"
                }
            ),
        );
        if !reply.is_empty() {
            self.send_quiet(io, peer, crypt, &reply, "the stopping point").await;
        }
    }
}

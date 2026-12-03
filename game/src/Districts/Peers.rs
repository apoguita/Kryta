//! Who is in a running copy of a map, and the two sequences that say so.
//!
//! Ported from `ASURA/crates/asura-world/src/instance.rs:406-473` - `PeerView`, `introduction` and
//! `farewell` - and from the block a load builds with them (`player.rs:499-533`).
//!
//! A running copy of a map is a place other players can be in, and the client learns about them from
//! the server alone: `GameSrv_SendWorldAgents` (`GmAgent.c:310-331`) tells a joining player about each
//! body already there - the player, their party size, their party, then the agent itself - and
//! `GameSrv_BroadcastPlayerDestroy` (`GmPlayer.c:314`) with `GameSrv_BroadcastAgentRemove`
//! (`GmAgent.c:60`) takes one back out when it leaves.
//!
//! Who is inside which copy is the copy's own (`Running.rs`); what stays here is what every copy
//! shares: a player's view, the player ids the world hands out, and the two sequences.

use crate::server::packets::{agent_packets, character_packets};

/// Where a body stands, as the messages that carry it want it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Standing {
    /// The point, in the game's own units.
    pub position: (f32, f32),
    /// Which plane it stands on.
    pub plane: u16,
    /// Which way it faces, as the unit vector `WORLD_CREATE_AGENT` carries.
    pub direction: (f32, f32),
}

/// A peer as it is copied out of a running copy: everything a joining player needs to be told.
#[derive(Debug, Clone, PartialEq)]
pub struct PeerView {
    /// The player's id, which the player messages name.
    pub player_id: u32,
    /// The agent the player drives.
    pub agent_id: u32,
    /// The character's name, as the client shows it.
    pub name: String,
    /// Where the body stands.
    pub standing: Standing,
    /// The nine item ids the body is drawn wearing, by slot.
    pub equipped: [u32; 9],
    /// The single rank the player displays, or zero when hidden.
    pub displayed_rank: u32,
    /// Which map this body is in.
    pub map_id: u32,
    /// Which district of it.
    pub district: u32,
}

/// The player ids this world hands out. Who is inside a copy is the copy's (`RunningCopy`); the
/// number a connection is known by is the world's, so two sessions can never name each other's player.
#[derive(Default)]
pub struct Peers {
    /// The last id handed out. The reference allocates one per connection from a pool of its own; this
    /// world counts from the first id.
    next: u32,
}

impl Peers {
    /// No id handed out yet.
    pub fn new() -> Self {
        Self::default()
    }

    /// The next player id, for a connection that has just opened: the first is `CREATION_AGENT`'s
    /// number and every connection after it gets the next.
    pub fn allocate(&mut self) -> u32 {
        self.next += 1;
        self.next
    }
}

/// The frames that introduce one player to another: `GameSrv_SendWorldAgents`'s order for a player
/// agent (`ASURA/crates/asura-world/src/instance.rs:432-464`, `introduction`).
///
/// `GmAgent.c` sends `BroadcastAddPlayerToPlayerParty` rather than the unicast sender, because a
/// joining player's party is news to everyone already there; here it is the same frame either way.
///
/// `speed` is the world's own `World.AgentSpeed`, so the introduction states the same walking speed the
/// instance advances the same body by, and `team_token` is the one a load gives the client.
pub fn introduction(peer: &PeerView, appearance: u32, speed: f32, team_token: u32) -> Vec<Vec<u8>> {
    vec![
        crate::server::packets::instance_packets::player_create(
            peer.player_id,
            peer.agent_id,
            appearance,
            &peer.name,
        ),
        crate::server::packets::party_packets::player_update_party_size(peer.player_id, 1),
        crate::server::packets::party_packets::player_update_party(
            peer.player_id,
            peer.player_id,
        ),
        agent_packets::world_create_agent(&agent_packets::CreateAgent {
            agent_id: peer.agent_id,
            model_id: agent_packets::CHAR_CLASS_PLAYER_BASE | peer.player_id,
            agent_type: agent_packets::AGENT_TYPE_LIVING,
            position: peer.standing.position,
            plane: peer.standing.plane,
            direction: peer.standing.direction,
            speed_base: speed,
            player_team_token: team_token,
        }),
    ]
}

/// The frames that take one player back out of another's world: the player destroyed, then its agent
/// removed, in that order (`ASURA/crates/asura-world/src/instance.rs:466-473`, `farewell`).
pub fn farewell(player_id: u32, agent_id: u32) -> Vec<Vec<u8>> {
    vec![
        character_packets::player_destroy(player_id).1,
        agent_packets::world_remove_agent(agent_id).1,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn view(player_id: u32, map_id: u32, district: u32) -> PeerView {
        PeerView {
            player_id,
            agent_id: player_id,
            name: format!("player {player_id}"),
            standing: Standing {
                position: (1.0, 2.0),
                plane: 0,
                direction: (0.0, 1.0),
            },
            equipped: [0u32; 9],
            displayed_rank: 0,
            map_id,
            district,
        }
    }

    /// The introduction is OpenTyria's four messages in its order: the player, its party size, its
    /// party, and the agent itself.
    #[test]
    fn an_introduction_is_four_messages_in_the_references_order() {
        let frames = introduction(&view(4, 148, 1), 0x0310_0000, 288.0, 0xBAAD_F00D);
        let headers: Vec<u16> = frames
            .iter()
            .map(|frame| u16::from_le_bytes([frame[0], frame[1]]))
            .collect();
        assert_eq!(headers, vec![0x0059, 0x00B0, 0x00B1, 0x0020]);
    }

    #[test]
    fn a_farewell_is_the_player_then_its_agent() {
        let frames = farewell(4, 4);
        let headers: Vec<u16> = frames
            .iter()
            .map(|frame| u16::from_le_bytes([frame[0], frame[1]]))
            .collect();
        assert_eq!(headers, vec![0x005A, 0x0021]);
    }
}

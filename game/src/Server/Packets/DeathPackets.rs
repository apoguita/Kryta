//! The death message family: what a player's client is told when its body dies, while it waits, and
//! when it is brought back at a resurrection point.
//!
//! Reference: the death and repop half of `src/server/game/Server/Packets/` (`SMSG_DEATH_RELEASE_LOC`,
//! `SMSG_RESURRECT_REQUEST`; `Player::KillPlayer`, `Player::RepopAtGraveyard`). A family of its own
//! here, as one file per family is this tree's rule (`AGENTS.md`).
//!
//! Every message is in the retail recording of a death and return on the Isle of the Nameless
//! (`recordings/client/feature/isle/master-of-hexes-death.jsonl`, seq 329-348 and 380-408;
//! `docs/evidence/recordings-2026-12-02/isle-conditions-torches-death.md`, test 29). The layouts are
//! the game table's rows (`game/src/Server/Protocol/Tables.rs`); the countdown's wire form is
//! aeratemark's (`research/Kryta-aeratemark/game/src/Server/Packets/InstancePackets.rs:244-262`).

/// `GAME_SMSG_AGENT_PLAYER_DIE` (`0x002D`, 6 bytes; `Tables.rs:255`).
pub const AGENT_PLAYER_DIE: u16 = 0x002D;
/// `GAME_SMSG_AGENT_UPDATE_FLAGS` (`0x0026`, 7 bytes; `Tables.rs:248`).
pub const AGENT_UPDATE_FLAGS: u16 = 0x0026;
/// `0x00D0` (6 bytes, unnamed; `Tables.rs:418`): the agent alone, in the death tick.
pub const AGENT_DEATH_0X00D0: u16 = 0x00D0;
/// `0x00EE` (10 bytes; `Tables.rs:448`): an attribute of the character and how far it moved.
pub const CHARACTER_ATTRIBUTE_DELTA: u16 = 0x00EE;
/// `GAME_SMSG_INSTANCE_COUNTDOWN` (`0x0180`; `Tables.rs:594`).
pub const INSTANCE_COUNTDOWN: u16 = 0x0180;
/// `GAME_SMSG_INSTANCE_COUNTDOWN_STOP` (`0x017E`, header only; `Tables.rs:592`).
pub const INSTANCE_COUNTDOWN_STOP: u16 = 0x017E;
/// `GAME_SMSG_MISSION_STREAM_START` (`0x00BA`, header only; `Tables.rs:396`).
pub const MISSION_STREAM_START: u16 = 0x00BA;

/// `0x0026`'s flags for a dead player (`master-of-hexes-death.jsonl` seq 346: `[25, 4]`).
pub const FLAGS_DEAD_PLAYER: u8 = 4;
/// `0x0026`'s flags for a living player, sent at the return (seq 408: `[25, 5]`).
pub const FLAGS_LIVING_PLAYER: u8 = 5;
/// The status word's dead bit (seq 329: `0x00F1 [25, 0x60c10]`, the hexes and 0x10; `rurik.md`,
/// section 3, "0x0010 dead").
pub const STATUS_DEAD: u32 = 0x10;
/// `0x00EE`'s attribute for morale (seq 331: `[10, -15]`; Rurik, `toolkit/authsrv/authsrv.py:5911-5960`,
/// as `rurik.md` section 3 quotes it).
pub const ATTRIBUTE_MORALE: u32 = 10;
/// The countdown's caption, one text unit (seq 348: `0x0575`).
pub const COUNTDOWN_TEXT: u16 = 0x0575;
/// The countdown's kind byte (seq 348: 5).
pub const COUNTDOWN_KIND: u8 = 5;

/// `0x009F` kind 3 `[agent, 0]` in the death tick (seq 332). Rurik's "cast family" names 3 a finish or a
/// stop; it is observed at a death and never sent by Rurik (`rurik.md`, section 3).
pub const PROPERTY_DEATH_3: u32 = 3;
/// `0x009F` kind 8 `[agent, 0]` in the return (seq 403). No source names it.
pub const PROPERTY_RETURN_8: u32 = 8;
/// `0x00A2` kind 52: the share of Energy given back (seq 404: 1.0).
pub const PROPERTY_ENERGY_GIVEN: u32 = 52;
/// `0x009F` kind 54: the Energy given back, drawn as "+N" (seq 405: 21; `rurik.md`, "54 draws the
/// +N energy callout").
pub const PROPERTY_ENERGY_CALLOUT: u32 = 54;
/// `0x00A2` kind 55: the share of Health given back (seq 406: 1.0; `rurik.md`, "0x00A2 [55, agent, f]
/// appears in the revive segment 88 of 88 times").
pub const PROPERTY_HEALTH_GIVEN: u32 = 55;

/// A frame: the `u16` header and then the body.
fn frame(header: u16, body: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(2 + body.len());
    out.extend_from_slice(&header.to_le_bytes());
    out.extend_from_slice(body);
    out
}

/// `0x002D`: the player's agent is dead (seq 345).
pub fn agent_player_die(agent: u32) -> Vec<u8> {
    frame(AGENT_PLAYER_DIE, &agent.to_le_bytes())
}

/// `0x0026`: the agent's flags, a dword then a byte (seq 346 and 408).
pub fn agent_update_flags(agent: u32, flags: u8) -> Vec<u8> {
    let mut body = Vec::with_capacity(5);
    body.extend_from_slice(&agent.to_le_bytes());
    body.push(flags);
    frame(AGENT_UPDATE_FLAGS, &body)
}

/// `0x00D0`: the agent alone (seq 333). Rurik reads the `0x00CF`/`0x00D0` family as adrenaline
/// (`Tables.rs:417-418`); at a death it is sent once.
pub fn agent_death_0x00d0(agent: u32) -> Vec<u8> {
    frame(AGENT_DEATH_0X00D0, &agent.to_le_bytes())
}

/// `0x00EE`: an attribute of the character and the signed amount it moved, as a dword (seq 331:
/// `[10, 0xFFFFFFF1]`, morale by -15).
pub fn character_attribute_delta(attribute: u32, delta: i32) -> Vec<u8> {
    let mut body = Vec::with_capacity(8);
    body.extend_from_slice(&attribute.to_le_bytes());
    body.extend_from_slice(&delta.to_le_bytes());
    frame(CHARACTER_ATTRIBUTE_DELTA, &body)
}

/// `0x0180`: the countdown - a counted caption of one unit, the kind, the elapsed and the total
/// milliseconds (seq 348: `0x0575`, 5, 0, 10000). The struct layer shows the client's 122-unit buffer;
/// the wire carries the count and the one unit (aeratemark, `InstancePackets.rs:244-257`).
pub fn instance_countdown(text: u16, kind: u8, elapsed_ms: u32, total_ms: u32) -> Vec<u8> {
    let mut body = Vec::with_capacity(13);
    body.extend_from_slice(&1u16.to_le_bytes());
    body.extend_from_slice(&text.to_le_bytes());
    body.push(kind);
    body.extend_from_slice(&elapsed_ms.to_le_bytes());
    body.extend_from_slice(&total_ms.to_le_bytes());
    frame(INSTANCE_COUNTDOWN, &body)
}

/// `0x017E`: the countdown stops, the header alone (seq 380).
pub fn instance_countdown_stop() -> Vec<u8> {
    frame(INSTANCE_COUNTDOWN_STOP, &[])
}

/// `0x00BA`: the header alone (seq 381), the second message of the return.
pub fn mission_stream_start() -> Vec<u8> {
    frame(MISSION_STREAM_START, &[])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_messages_are_the_table_sizes() {
        assert_eq!(agent_player_die(25).len(), 6);
        assert_eq!(agent_update_flags(25, 4).len(), 7);
        assert_eq!(agent_death_0x00d0(25).len(), 6);
        assert_eq!(
            character_attribute_delta(ATTRIBUTE_MORALE, -15),
            vec![0xEE, 0x00, 10, 0, 0, 0, 0xF1, 0xFF, 0xFF, 0xFF]
        );
        assert_eq!(
            instance_countdown(COUNTDOWN_TEXT, COUNTDOWN_KIND, 0, 10_000),
            vec![
                0x80, 0x01, 1, 0, 0x75, 0x05, 5, 0, 0, 0, 0, 0x10, 0x27, 0, 0
            ]
        );
        assert_eq!(instance_countdown_stop(), vec![0x7E, 0x01]);
        assert_eq!(mission_stream_start(), vec![0xBA, 0x00]);
    }
}

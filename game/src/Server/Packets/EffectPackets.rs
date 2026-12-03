//! The effect message family: a lasting effect put on a body, renewed and taken off, and the property
//! messages that go with it - the marks a client draws, the status word, the regeneration rate, the
//! maximum Health and the speed an effect changes.
//!
//! Reference: the aura half of `src/server/game/Server/Packets/` (`SMSG_AURA_UPDATE` is built in
//! `Unit.cpp`); here a family of its own, as one file per family is this tree's rule (`AGENTS.md`).
//!
//! Every layout is the game table's row (`game/src/Server/Protocol/Tables.rs`) and every use is a retail
//! recording of 2026-12-02 (`docs/evidence/recordings-2026-12-02/isle-conditions-torches-death.md`). The
//! recordings are the struct layer, where a `u16` field is widened to four bytes; the wire writes the
//! table's field types. aeratemark's fork of this tree writes the same three effect messages field for
//! field (`research/Kryta-aeratemark/game/src/Server/Packets/SkillPackets.rs:362-386`).

/// `GAME_SMSG_EFFECT_APPLIED` (`0x0042`, 20 bytes; `Tables.rs:276`).
pub const EFFECT_APPLIED: u16 = 0x0042;
/// `GAME_SMSG_EFFECT_RENEWED` (`0x0043`, 18 bytes; `Tables.rs:277`).
pub const EFFECT_RENEWED: u16 = 0x0043;
/// `GAME_SMSG_EFFECT_REMOVED` (`0x0044`, 10 bytes; `Tables.rs:278`).
pub const EFFECT_REMOVED: u16 = 0x0044;
/// `GAME_SMSG_AGENT_UPDATE_SPEED_BASE` (`0x0027`, 10 bytes; `Tables.rs:249`).
pub const AGENT_UPDATE_SPEED_BASE: u16 = 0x0027;

/// `0x009F` kind 6: a mark the client draws on a body while an effect lasts - a condition's own
/// visual, or a class's (`[6, 25, 26]` with Disease, `recordings/client/feature/isle/students.jsonl`
/// seq 176; `[6, 25, 1]`, `[6, 25, 9]` with the first hex, `torches.jsonl` seq 77-78). Rurik names
/// the pair "condition and hex visual" (`docs/evidence/isle-of-the-nameless/rurik.md`, section 3).
pub const PROPERTY_MARK_ON: u32 = 6;
/// `0x009F` kind 7: the same mark taken off (`students.jsonl` seq 339, `torches.jsonl` seq 323-324).
pub const PROPERTY_MARK_OFF: u32 = 7;
/// `0x00A2` kind 44: the body's net Health regeneration, as pips times Health a pip moves a second
/// over maximum Health (`students.jsonl` seq 178: -4 pips over 460 = -0.0173913; `rurik.md`, "44 is
/// net health regeneration on 0x00A2, in quanta of 2/H").
pub const PROPERTY_HEALTH_REGENERATION: u32 = 44;
/// `0x009F` kind 32 `[agent, 0]`: sent when natural regeneration has brought Health to its top, in place
/// of a kind 44 of zero (`students.jsonl` seq 574, 1266, 2474). No source names it.
pub const PROPERTY_NATURAL_REGENERATION_DONE: u32 = 32;

/// A frame: the `u16` header and then the body.
fn frame(header: u16, body: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(2 + body.len());
    out.extend_from_slice(&header.to_le_bytes());
    out.extend_from_slice(body);
    out
}

/// `0x0042`: an effect on a body - the body, the skill (a word on the wire), the rank, the effect's id
/// and its duration in seconds as a float (`students.jsonl` seq 175: `[25, 483, 0, 127, 5.0]`). It
/// names no source: a student's or a torch's effect has no caster on the wire.
pub fn effect_applied(agent: u32, skill: u16, rank: u32, effect_id: u32, seconds: f32) -> Vec<u8> {
    let mut body = Vec::with_capacity(18);
    body.extend_from_slice(&agent.to_le_bytes());
    body.extend_from_slice(&skill.to_le_bytes());
    body.extend_from_slice(&rank.to_le_bytes());
    body.extend_from_slice(&effect_id.to_le_bytes());
    body.extend_from_slice(&seconds.to_le_bytes());
    frame(EFFECT_APPLIED, &body)
}

/// `0x0043`: the effect renewed - the body, the rank, the effect's id and its full duration again
/// (`students.jsonl` seq 191: `[25, 0, 127, 5.0]`).
pub fn effect_renewed(agent: u32, rank: u32, effect_id: u32, seconds: f32) -> Vec<u8> {
    let mut body = Vec::with_capacity(16);
    body.extend_from_slice(&agent.to_le_bytes());
    body.extend_from_slice(&rank.to_le_bytes());
    body.extend_from_slice(&effect_id.to_le_bytes());
    body.extend_from_slice(&seconds.to_le_bytes());
    frame(EFFECT_RENEWED, &body)
}

/// `0x0044`: the effect taken off - the body and the effect's id (`students.jsonl` seq 338: `[25, 127]`).
pub fn effect_removed(agent: u32, effect_id: u32) -> Vec<u8> {
    let mut body = Vec::with_capacity(8);
    body.extend_from_slice(&agent.to_le_bytes());
    body.extend_from_slice(&effect_id.to_le_bytes());
    frame(EFFECT_REMOVED, &body)
}

/// `0x0027`: a body's walking speed, units a second (`students.jsonl` seq 1387: Crippled sends
/// `[25, 144.0]`, and its end seq 1569 `[25, 288.0]`).
pub fn agent_update_speed_base(agent: u32, speed: f32) -> Vec<u8> {
    let mut body = Vec::with_capacity(8);
    body.extend_from_slice(&agent.to_le_bytes());
    body.extend_from_slice(&speed.to_le_bytes());
    frame(AGENT_UPDATE_SPEED_BASE, &body)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The wire is the table's row: the skill is a word, so `0x0042` is 20 bytes and `0x0043` 18.
    #[test]
    fn the_three_effect_messages_are_the_table_sizes() {
        assert_eq!(effect_applied(25, 483, 0, 127, 5.0).len(), 20);
        assert_eq!(effect_renewed(25, 0, 127, 5.0).len(), 18);
        assert_eq!(effect_removed(25, 127).len(), 10);
        assert_eq!(agent_update_speed_base(25, 144.0).len(), 10);
    }
}

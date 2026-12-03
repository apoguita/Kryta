//! The skill message family: the order a skill bar's owner is told as one of its skills is used - issued,
//! recharging, complete, recharged - the general notice's kinds a cast sends, and the attribute rank an
//! effect raises.
//!
//! Reference: the spell half of `src/server/game/Server/Packets/` (`SMSG_SPELL_START`, `SMSG_SPELL_GO`
//! and `SMSG_SPELL_COOLDOWN` are built in `Spells/Spell.cpp`); here a family of its own, as one file per
//! family is this tree's rule (`AGENTS.md`).
//!
//! Every layout is the game table's row (`game/src/Server/Protocol/Tables.rs`) and every use is a
//! retail recording of 2026-12-02 (`docs/evidence/recordings-2026-12-02/isle-attacks-and-skill.md`,
//! tests 23 and 31). The recordings are the struct layer, where a `u16` or `u8` field is widened to
//! four bytes; the wire writes the table's field types.

/// `GAME_SMSG_SKILL_ACTIVATED` / `GAME_SMSG_SKILL_CANCEL` (`0x00E3`, 12 bytes; `Tables.rs:437`): the
/// order is complete, the caster is free (`own-skill.jsonl` seq 81: `[25, 2058, 0]`).
pub const SKILL_ACTIVATED: u16 = 0x00E3;
/// `GAME_SMSG_SKILL_ACTIVATE` (`0x00E4`, 12 bytes; `Tables.rs:438`): the order is issued
/// (`own-skill.jsonl` seq 51: `[25, 2058, 0]`).
pub const SKILL_ACTIVATE: u16 = 0x00E4;
/// `GAME_SMSG_SKILL_RECHARGE` (`0x00E5`, 16 bytes; `Tables.rs:439`): the recharge starts, in whole
/// seconds (`own-skill.jsonl` seq 65: `[25, 2058, 0, 12]`).
pub const SKILL_RECHARGE: u16 = 0x00E5;
/// `GAME_SMSG_SKILL_RECHARGED` (`0x00E6`, 12 bytes; `Tables.rs:440`): the recharge is over
/// (`own-skill.jsonl` seq 161: `[25, 2058, 0]`, 12 000 ms after seq 65 by tick).
pub const SKILL_RECHARGED: u16 = 0x00E6;
/// `GAME_SMSG_AGENT_PROPERTY_UPDATE_INT_TARGET` (`0x00A0`, 18 bytes; `Tables.rs:370`): the general
/// notice with a second agent.
pub const AGENT_PROPERTY_UPDATE_INT_TARGET: u16 = 0x00A0;
/// `0x003B` (9 bytes; `Tables.rs:269`, unnamed): one attribute's rank - the agent, the attribute's id,
/// its base and its effective rank (`practice-target.jsonl` seq 105: `[25, 18, 4, 16]`).
pub const AGENT_UPDATE_ATTRIBUTE: u16 = 0x003B;

/// `0x00A2` kind 62: Energy spent, as a negative fraction of maximum Energy (`own-skill.jsonl` seq 52:
/// -10/63; `practice-target.jsonl` seq 100: -5/24).
pub const PROPERTY_ENERGY_SPENT: u32 = 62;
/// `0x00A0` / `0x009F` kind 60: a skill with an activation begins - caster, target, skill when it lands
/// on another body (`own-skill.jsonl` seq 53: `[60, 25, 29, 2058]`), caster and skill when it does not
/// (`28-skill-system.md`, "The general notice", Rurik's 758 of 758).
pub const PROPERTY_SKILL_BEGINS: u32 = 60;
/// `0x009F` kind 58: a skill with an activation finished - `[caster, 0]` (`own-skill.jsonl` seq 66).
pub const PROPERTY_SKILL_FINISHED: u32 = 58;
/// `0x009F` kind 48: an instant skill is used - `[caster, skill]` (`practice-target.jsonl` seq 102).
pub const PROPERTY_INSTANT_SKILL: u32 = 48;
/// `0x009F` kind 21: a visual on the body itself - `[caster, visual]`, the record's
/// `caster_body_animation_id` (`practice-target.jsonl` seq 103: 639, Seven Weapon Stance's +0x78).
pub const PROPERTY_VISUAL_ON_SELF: u32 = 21;
/// `0x00A0` kind 20: a visual on a recipient - `[recipient, caster, visual]`, the record's
/// `target_body_animation_id` (`own-skill.jsonl` seq 67: `[20, 29, 25, 1728]`, Putrid Bile's +0x7C).
pub const PROPERTY_VISUAL_ON_RECIPIENT: u32 = 20;
/// `0x009F` kind 8: 1 while the body acts (casts), 0 when it ends (`own-skill.jsonl` seq 54, 72-73,
/// 82). What the kind means is not settled (`isle-attacks-and-skill.md`, question 9); its values and
/// their places are the recording's.
pub const PROPERTY_ACTING: u32 = 8;

/// A frame: the `u16` header and then the body.
fn frame(header: u16, body: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(2 + body.len());
    out.extend_from_slice(&header.to_le_bytes());
    out.extend_from_slice(body);
    out
}

/// The three-field shape `0x00E3`, `0x00E4` and `0x00E6` share: agent, skill as a word, copy.
fn bar_message(header: u16, agent: u32, skill: u16, copy: u32) -> Vec<u8> {
    let mut body = Vec::with_capacity(10);
    body.extend_from_slice(&agent.to_le_bytes());
    body.extend_from_slice(&skill.to_le_bytes());
    body.extend_from_slice(&copy.to_le_bytes());
    frame(header, &body)
}

/// `0x00E4`: the order is issued.
pub fn skill_activate(agent: u32, skill: u16, copy: u32) -> Vec<u8> {
    bar_message(SKILL_ACTIVATE, agent, skill, copy)
}

/// `0x00E3`: the order is complete.
pub fn skill_activated(agent: u32, skill: u16, copy: u32) -> Vec<u8> {
    bar_message(SKILL_ACTIVATED, agent, skill, copy)
}

/// `0x00E6`: the recharge is over.
pub fn skill_recharged(agent: u32, skill: u16, copy: u32) -> Vec<u8> {
    bar_message(SKILL_RECHARGED, agent, skill, copy)
}

/// `0x00E5`: the recharge starts, `seconds` long.
pub fn skill_recharge(agent: u32, skill: u16, copy: u32, seconds: u32) -> Vec<u8> {
    let mut body = Vec::with_capacity(14);
    body.extend_from_slice(&agent.to_le_bytes());
    body.extend_from_slice(&skill.to_le_bytes());
    body.extend_from_slice(&copy.to_le_bytes());
    body.extend_from_slice(&seconds.to_le_bytes());
    frame(SKILL_RECHARGE, &body)
}

/// `0x00A0`: the general notice with a second agent - the kind, the first agent, the second, a number.
/// Which agent is first is the kind's (`28-skill-system.md`, disagreement #4).
pub fn agent_property_update_int_target(kind: u32, first: u32, second: u32, value: u32) -> Vec<u8> {
    let mut body = Vec::with_capacity(16);
    body.extend_from_slice(&kind.to_le_bytes());
    body.extend_from_slice(&first.to_le_bytes());
    body.extend_from_slice(&second.to_le_bytes());
    body.extend_from_slice(&value.to_le_bytes());
    frame(AGENT_PROPERTY_UPDATE_INT_TARGET, &body)
}

/// `0x003B`: one attribute's base and effective rank. The table writes the three as bytes; a rank
/// above 255 is not a rank and is written as 255.
pub fn agent_update_attribute(agent: u32, attribute: u32, base: u32, effective: u32) -> Vec<u8> {
    let byte = |value: u32| u8::try_from(value).unwrap_or(u8::MAX);
    let mut body = Vec::with_capacity(7);
    body.extend_from_slice(&agent.to_le_bytes());
    body.push(byte(attribute));
    body.push(byte(base));
    body.push(byte(effective));
    frame(AGENT_UPDATE_ATTRIBUTE, &body)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The wire is the table's row: the skill is a word and the attribute message three bytes.
    #[test]
    fn the_skill_messages_are_the_table_sizes() {
        assert_eq!(skill_activate(25, 2058, 0).len(), 12);
        assert_eq!(skill_activated(25, 2058, 0).len(), 12);
        assert_eq!(skill_recharged(25, 2058, 0).len(), 12);
        assert_eq!(skill_recharge(25, 2058, 0, 12).len(), 16);
        assert_eq!(agent_property_update_int_target(60, 25, 29, 2058).len(), 18);
        assert_eq!(agent_update_attribute(25, 18, 4, 16).len(), 9);
    }
}

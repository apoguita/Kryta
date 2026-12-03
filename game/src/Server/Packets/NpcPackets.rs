//! The NPC message family: an NPC's definition, its model files, its own name and what it holds.
//!
//! Reference: `src/server/game/Server/Packets/NPCPackets.{h,cpp}`, one of the reference's 17 families.
//! The builders are ported from aeratemark's fork of this tree
//! (`research/Kryta-aeratemark/game/src/Server/Packets/AgentPackets.rs:526-608`, which ports
//! `ASURA/crates/asura-protocol/src/game/mod.rs:1626-1679`), and checked against retail's isle
//! (`recordings/client/feature/isle/arrive-and-tour.jsonl`; the recording wins where they differ).
//! The order these go out in for one body is the copy's (`game/src/Districts/Sight.rs`).

/// `GAME_SMSG_NPC_UPDATE_PROPERTIES` (`0x0056`): one NPC definition.
pub const NPC_UPDATE_PROPERTIES: u16 = 0x0056;
/// `GAME_SMSG_NPC_UPDATE_MODEL` (`0x0057`): a definition's model files.
pub const NPC_UPDATE_MODEL: u16 = 0x0057;
/// `GAME_SMSG_AGENT_UPDATE_NPC_NAME` (`0x009B`): one NPC agent's own name.
pub const AGENT_UPDATE_NPC_NAME: u16 = 0x009B;
/// `GAME_SMSG_NPC_UPDATE_WEAPONS` (`0x006D`): the items an NPC holds.
pub const NPC_UPDATE_WEAPONS: u16 = 0x006D;

/// The model word an NPC agent is drawn with: this base or'd with its definition's id
/// (`arrive-and-tour.jsonl` seq 1162: `0x2000008D` for definition 141; aeratemark's
/// `CHAR_CLASS_NPC_BASE`, `AgentPackets.rs:109-112`).
pub const CHAR_CLASS_NPC_BASE: u32 = 0x2000_0000;

/// One NPC definition, field for field as `0x0056` writes it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NpcProperties<'a> {
    /// The client's NPC table index.
    pub definition: u32,
    /// The model file.
    pub model_file: u32,
    /// The third dword: 0 in every retail definition of the isle.
    pub h000a: u32,
    /// The fourth dword: `0x64000000` for every definition but the spirits' (A.4).
    pub visual: u32,
    /// The fifth dword: 0 in every retail definition of the isle.
    pub h0012: u32,
    /// The flags word: 524 for the masters, students, guards and targets (A.4).
    pub flags: u32,
    /// The primary profession.
    pub profession: u8,
    /// The level.
    pub level: u8,
    /// The encoded name, at most 8 units.
    pub name: &'a [u16],
}

/// A frame: the `u16` header and then the body.
fn frame(header: u16, body: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(2 + body.len());
    out.extend_from_slice(&header.to_le_bytes());
    out.extend_from_slice(body);
    out
}

/// A counted list of UTF-16 units, cut to the field's capacity.
fn units(out: &mut Vec<u8>, values: &[u16], capacity: usize) {
    let used = &values[..values.len().min(capacity)];
    out.extend_from_slice(&(used.len() as u16).to_le_bytes());
    for value in used {
        out.extend_from_slice(&value.to_le_bytes());
    }
}

/// `0x0056`: six dwords, two bytes and the encoded name (`Tables.rs`), sent the first time a
/// connection meets the definition (`arrive-and-tour.jsonl` seq 1158; a second body of definition
/// 152 has none, seq 1190).
pub fn npc_update_properties(npc: &NpcProperties<'_>) -> Vec<u8> {
    let mut body = Vec::with_capacity(26 + 2 + npc.name.len().min(8) * 2);
    body.extend_from_slice(&npc.definition.to_le_bytes());
    body.extend_from_slice(&npc.model_file.to_le_bytes());
    body.extend_from_slice(&npc.h000a.to_le_bytes());
    body.extend_from_slice(&npc.visual.to_le_bytes());
    body.extend_from_slice(&npc.h0012.to_le_bytes());
    body.extend_from_slice(&npc.flags.to_le_bytes());
    body.push(npc.profession);
    body.push(npc.level);
    units(&mut body, npc.name, 8);
    frame(NPC_UPDATE_PROPERTIES, &body)
}

/// `0x0057`: the definition and an `Array32` of its model files, capacity 8, right after its
/// `0x0056` (seq 1159). A definition with none sends no `0x0057` (seq 6792, definition 2937).
pub fn npc_update_model(definition: u32, files: &[u32]) -> Vec<u8> {
    let used = &files[..files.len().min(8)];
    let mut body = Vec::with_capacity(4 + 2 + used.len() * 4);
    body.extend_from_slice(&definition.to_le_bytes());
    body.extend_from_slice(&(used.len() as u16).to_le_bytes());
    for file in used {
        body.extend_from_slice(&file.to_le_bytes());
    }
    frame(NPC_UPDATE_MODEL, &body)
}

/// `0x009B`: one NPC agent's own name, ahead of its effects and create (seq 1160). Sent only for an
/// agent whose name is not its definition's (A.4).
pub fn agent_update_npc_name(agent: u32, name: &[u16]) -> Vec<u8> {
    let mut body = Vec::with_capacity(4 + 2 + name.len().min(32) * 2);
    body.extend_from_slice(&agent.to_le_bytes());
    units(&mut body, name, 32);
    frame(AGENT_UPDATE_NPC_NAME, &body)
}

/// `0x006D`: the agent, its lead hand's item and its offhand's, 0 for none - for every NPC, armed
/// or not (seq 1171 `[28, 3, 4]`, seq 1163 `[27, 0, 0]`).
pub fn npc_update_weapons(agent: u32, lead: u32, offhand: u32) -> Vec<u8> {
    let mut body = Vec::with_capacity(12);
    body.extend_from_slice(&agent.to_le_bytes());
    body.extend_from_slice(&lead.to_le_bytes());
    body.extend_from_slice(&offhand.to_le_bytes());
    frame(NPC_UPDATE_WEAPONS, &body)
}

// ---- dialogue -------------------------------------------------------------------------------------
//
// The reference keeps its gossip messages in this family (`NPCPackets.h`, `GossipMessage`). The
// builders are aeratemark's (`research/Kryta-aeratemark/game/src/Server/Packets/DialogPackets.rs`,
// from ASURA's `dialog.rs`), checked against retail
// (`recordings/client/feature/isle/master-of-combat-dialogue.jsonl`): one string id per body, never
// split, and the skill field as the page states it.

/// `GAME_SMSG_DIALOG_BUTTON` (`0x007E`): one button under a page.
pub const DIALOG_BUTTON: u16 = 0x007E;
/// `GAME_SMSG_DIALOG_BODY` (`0x0080`): a page's body.
pub const DIALOG_BODY: u16 = 0x0080;
/// `GAME_SMSG_DIALOG_SENDER` (`0x0081`): the agent saying the page.
pub const DIALOG_SENDER: u16 = 0x0081;
/// `0x007A`: unnamed in every source (`Tables.rs`, its row); sent raw where retail sent it.
pub const DIALOG_NOTICE: u16 = 0x007A;
/// The integer property every page ends with on the NPC, value 0: `0x009F [12, npc, 0]`
/// (`master-of-combat-dialogue.jsonl` seq 43, 53, 81, 122, 137, 159, 184, 199, 226, 253; aeratemark's
/// `PROPERTY_TALKED_TO`, `research/Kryta-aeratemark/game/src/Server/Packets/VendorPackets.rs:109-112`).
pub const PROPERTY_TALKED_TO: u32 = 12;

/// `0x0080`: the body's units, counted (seq 37: four units, `0d54 981e f108 05aa`).
pub fn dialog_body(body: &[u16]) -> Vec<u8> {
    let mut out = Vec::with_capacity(2 + body.len() * 2);
    units(&mut out, body, 122);
    frame(DIALOG_BODY, &out)
}

/// `0x0081`: the agent saying the page (seq 38: `[28]`).
pub fn dialog_sender(agent: u32) -> Vec<u8> {
    frame(DIALOG_SENDER, &agent.to_le_bytes())
}

/// `0x007E`: the icon, the label, the id the client sends back and the skill field (seq 39: `[11,
/// 0d5a be33 84ed 0ada, 31, 0xFFFFFFFF]`).
pub fn dialog_button(icon: u8, label: &[u16], choice: u32, skill: u32) -> Vec<u8> {
    let mut body = vec![icon];
    units(&mut body, label, 128);
    body.extend_from_slice(&choice.to_le_bytes());
    body.extend_from_slice(&skill.to_le_bytes());
    frame(DIALOG_BUTTON, &body)
}

/// `0x007A`: a dword, three strings of at most 8 units and five dwords, raw (seq 134: `[22, 8102
/// 3a38 .., 8102 3a39 .., 8102 3a3a .., 15, 0, 0, 0, 18]`).
pub fn dialog_notice(dword: u32, strings: [&[u16]; 3], dwords: [u32; 5]) -> Vec<u8> {
    let mut body = dword.to_le_bytes().to_vec();
    for string in strings {
        units(&mut body, string, 8);
    }
    for value in dwords {
        body.extend_from_slice(&value.to_le_bytes());
    }
    frame(DIALOG_NOTICE, &body)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_definition_is_six_dwords_two_bytes_and_its_name() {
        // `arrive-and-tour.jsonl` seq 1164: definition 142, the Master of Combat's.
        let name = [0x0be6, 0xca5f, 0xf953, 0x122e];
        let built = npc_update_properties(&NpcProperties {
            definition: 142,
            model_file: 155_536,
            h000a: 0,
            visual: 0x6400_0000,
            h0012: 0,
            flags: 524,
            profession: 1,
            level: 20,
            name: &name,
        });
        assert_eq!(built.len(), 2 + 24 + 2 + 2 + 8);
        assert_eq!(&built[..6], &[0x56, 0, 142, 0, 0, 0]);
        assert_eq!(&built[26..28], &[1, 20], "profession and level");
        assert_eq!(&built[28..30], &4u16.to_le_bytes(), "the name's count");
    }

    #[test]
    fn the_model_files_are_a_counted_list() {
        assert_eq!(
            npc_update_model(142, &[155_687]),
            vec![0x57, 0, 142, 0, 0, 0, 1, 0, 0x27, 0x60, 0x02, 0]
        );
    }

    #[test]
    fn the_weapons_are_three_dwords() {
        assert_eq!(
            npc_update_weapons(28, 3, 4),
            vec![0x6D, 0, 28, 0, 0, 0, 3, 0, 0, 0, 4, 0, 0, 0]
        );
    }
}

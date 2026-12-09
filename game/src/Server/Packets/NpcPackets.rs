//! **TEMPORARY - a proof of work, not a design** (`docs/port/34-world-simulation.md`, "A temporary
//! demonstration"): the builders that create the isle's NPCs, copied from `fea20919`.
//!
//! The NPC message family: an NPC's definition, its model files, its own name and what it holds.
//!
//! Reference: `src/server/game/Server/Packets/NPCPackets.{h,cpp}`, one of the reference's 17 families.
//! The builders are ported from aeratemark's fork of this tree
//! (`research/Kryta-aeratemark/game/src/Server/Packets/AgentPackets.rs:526-608`, which ports
//! `ASURA/crates/asura-protocol/src/game/mod.rs:1626-1679`), and checked against retail's isle
//! (`recordings/client/feature/isle/arrive-and-tour.jsonl`; the recording wins where they differ).
//! The order these go out in for one body is the copy's (`game/src/Districts/Sight.rs`).

use super::agent_packets;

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

// ---- the map's own agents: the create's per-kind fields, gadgets and map objects ----------------
//
// Copied from `fea20919` (`AgentPackets.rs` there). The player's own create is left as it is: these
// write the two fields of `0x0020` that differ by kind over [`agent_packets::world_create_agent`]'s
// bytes.

/// `h000B` of an NPC's create: 9 for all 102 living NPCs of the isle's tour
/// (`recordings/client/feature/isle/arrive-and-tour.jsonl` seq 1162, 1168, 6432;
/// `docs/evidence/recordings-2026-12-02/isle-arrival-dialogue-gadgets.md` A.9).
pub const H000B_NPC: u8 = 9;
/// `h000B` of a gadget's create: 1 for all 15 gadgets of the tour (seq 1101, 1104, 1156, 1484).
pub const H000B_GADGET: u8 = 1;
/// `h000B` of a map object's and an item on the ground's create: 0 (seq 1088-1116, 1658, 1704).
pub const H000B_OBJECT: u8 = 0;
/// `h0027` of every living create: `0x41400000` (seq 1125, 1162).
pub const H0027_LIVING: u32 = 0x4140_0000;
/// `h0027` of a map object's and an item on the ground's create: `0x34000000` (seq 1088, 1658, 1704).
pub const H0027_OBJECT: u32 = 0x3400_0000;
/// `2` for a gadget (`isle-arrival-dialogue-gadgets.md` A.4, seq 1101).
pub const AGENT_TYPE_GADGET: u8 = 2;
/// `3` for a map object (seq 1088).
pub const AGENT_TYPE_MAP_OBJECT: u8 = 3;
/// `4` for an item on the ground (seq 1658).
pub const AGENT_TYPE_ITEM: u8 = 4;

/// Where `h000B` and `h0027` stand in a `0x0020` frame: after the header, the agent, the model and
/// the type; and after the position, plane, direction, `h001E`, speed and `h0023`.
const AT_H000B: usize = 2 + 4 + 4 + 1;
const AT_H0027: usize = AT_H000B + 1 + 8 + 2 + 8 + 1 + 4 + 4;

/// `0x0020` for one of the map's own agents: the player's builder, with the kind's `h000B` and
/// `h0027`.
pub fn world_create_map_agent(agent: &agent_packets::CreateAgent, h000b: u8, h0027: u32) -> Vec<u8> {
    let mut frame = agent_packets::world_create_agent(agent);
    frame[AT_H000B] = h000b;
    frame[AT_H0027..AT_H0027 + 4].copy_from_slice(&h0027.to_le_bytes());
    frame
}

/// `0x0107`: a gadget model declared, once per connection, before the first gadget drawn with it -
/// the model, two dwords, a byte and an encoded string (`Tables.rs`: `AgentId, Dword, Dword, Byte,
/// String16:32`; `arrive-and-tour.jsonl` seq 1100, 1486).
pub const GADGET_DECLARE: u16 = 0x0107;
/// `0x0108`: a gadget model declared by its model alone (seq 1500).
pub const GADGET_DECLARE_MODEL: u16 = 0x0108;
/// `GAME_SMSG_GADGET_SET_FLAGS` (`0x0115`): a gadget's flags, right after its `0x0020` (seq 1102).
pub const GADGET_SET_FLAGS: u16 = 0x0115;
/// `GAME_SMSG_MANIPULATE_MAP_OBJECT2` (`0x0111`): a map object's state, right after its `0x0020`
/// (seq 1089).
pub const MANIPULATE_MAP_OBJECT2: u16 = 0x0111;
/// `GAME_SMSG_MANIPULATE_MAP_OBJECT` (`0x010E`): a map object's state, after its `0x0111` (seq 1090).
pub const MANIPULATE_MAP_OBJECT: u16 = 0x010E;
/// `0x010F`: a map object's byte, after its `0x010E`, for some objects (seq 1109).
pub const MAP_OBJECT_0X010F: u16 = 0x010F;

/// `0x0107`: the model, two dwords, a byte and the encoded string, in the table's order.
pub fn gadget_declare(model: u32, dword1: u32, dword2: u32, byte: u8, name: &[u16]) -> Vec<u8> {
    let mut body = Vec::with_capacity(13 + 2 + name.len().min(32) * 2);
    body.extend_from_slice(&model.to_le_bytes());
    body.extend_from_slice(&dword1.to_le_bytes());
    body.extend_from_slice(&dword2.to_le_bytes());
    body.push(byte);
    units(&mut body, name, 32);
    frame(GADGET_DECLARE, &body)
}

/// `0x0108`: the model alone, six bytes.
pub fn gadget_declare_model(model: u32) -> Vec<u8> {
    frame(GADGET_DECLARE_MODEL, &model.to_le_bytes())
}

/// `0x0115`: the gadget's agent and its flags, two dwords.
pub fn gadget_set_flags(agent: u32, flags: u32) -> Vec<u8> {
    let mut body = Vec::with_capacity(8);
    body.extend_from_slice(&agent.to_le_bytes());
    body.extend_from_slice(&flags.to_le_bytes());
    frame(GADGET_SET_FLAGS, &body)
}

/// `0x0111`: the map object's id as a word, then two dwords (`Tables.rs`: `Word, Dword, Dword`).
pub fn manipulate_map_object2(object: u16, first: u32, second: u32) -> Vec<u8> {
    let mut body = Vec::with_capacity(10);
    body.extend_from_slice(&object.to_le_bytes());
    body.extend_from_slice(&first.to_le_bytes());
    body.extend_from_slice(&second.to_le_bytes());
    frame(MANIPULATE_MAP_OBJECT2, &body)
}

/// `0x010E`: the map object's id as a word, a byte and a dword (`Tables.rs`: `Word, Byte, Dword`).
pub fn manipulate_map_object(object: u16, state: u8, value: u32) -> Vec<u8> {
    let mut body = Vec::with_capacity(7);
    body.extend_from_slice(&object.to_le_bytes());
    body.push(state);
    body.extend_from_slice(&value.to_le_bytes());
    frame(MANIPULATE_MAP_OBJECT, &body)
}

/// `0x010F`: the map object's id as a word and a byte (`Tables.rs`: `Word, Byte`).
pub fn map_object_0x010f(object: u16, value: u8) -> Vec<u8> {
    let mut body = Vec::with_capacity(3);
    body.extend_from_slice(&object.to_le_bytes());
    body.push(value);
    frame(MAP_OBJECT_0X010F, &body)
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
    fn a_map_agents_create_differs_from_a_players_only_by_its_kind_bytes() {
        let agent = agent_packets::CreateAgent {
            agent_id: 15,
            model_id: 156_384,
            agent_type: AGENT_TYPE_GADGET,
            position: (1.0, 2.0),
            plane: 0,
            direction: (1.0, 0.0),
            speed_base: 0.0,
            player_team_token: 0,
        };
        let player = agent_packets::world_create_agent(&agent);
        let gadget = world_create_map_agent(&agent, H000B_GADGET, 0x1234_5678);
        assert_eq!(player[AT_H000B], 5, "the player's h000B is where this writes");
        assert_eq!(&player[AT_H0027..AT_H0027 + 4], &H0027_LIVING.to_le_bytes());
        assert_eq!(gadget[AT_H000B], H000B_GADGET);
        assert_eq!(&gadget[AT_H0027..AT_H0027 + 4], &0x1234_5678u32.to_le_bytes());
        let differing: Vec<usize> = (0..player.len()).filter(|at| player[*at] != gadget[*at]).collect();
        assert!(differing.iter().all(|at| *at == AT_H000B || (AT_H0027..AT_H0027 + 4).contains(at)));
    }

    #[test]
    fn the_weapons_are_three_dwords() {
        assert_eq!(
            npc_update_weapons(28, 3, 4),
            vec![0x6D, 0, 28, 0, 0, 0, 3, 0, 0, 0, 4, 0, 0, 0]
        );
    }
}

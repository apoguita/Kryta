//! What a client is told of a map's own agents: which of them it knows, and the messages that create
//! one on it. The reference's visibility - `Player::m_clientGUIDs`, the set of objects a client was
//! sent, and `Player::UpdateVisibilityOf`, which creates an object that came into sight and destroys
//! one that went out of it (`src/server/game/Entities/Player/Player.cpp`) - with this game's messages.
//!
//! Every message and its order is retail's isle (`recordings/client/feature/isle/arrive-and-tour.jsonl`,
//! read in `docs/evidence/recordings-2026-12-02/isle-arrival-dialogue-gadgets.md` A.3-A.5):
//!
//! ```text
//! living      [0x0056 [0x0057]] [0x009B] [0x009F 36] 0x00F0 0x0020 [0x0161 [0x015A]]... 0x006D [properties]
//! gadget      [0x0107 | 0x0108] 0x0020 0x0115
//! map object  0x0020 0x0111 0x010E [0x010F]
//! ground item [0x0161] 0x0020
//! ```
//!
//! A definition, a gadget model and an item are told once per connection: a re-created agent comes
//! without them (A.4: 200 NPC re-creates, none with `0x0056`, `0x0057` or `0x0161`; 71 gadget
//! re-creates, none with `0x0107` or `0x0108`; a ground item's `0x0161` only at its first create,
//! seq 1656 and 1702). The bracketed level and properties are aeratemark's (`research/Kryta-aeratemark/game/src/Server/Packets/NpcPackets.rs:134-236`,
//! `entry_with_status`) at retail's places (seq 1333-1339).

use std::collections::BTreeSet;

use crate::maps::population::{Entry, GadgetDeclaration, Kind, Population, Property};
use crate::server::packets::{agent_packets, item_packets, npc_packets};

/// What one connection was told of a copy's own agents.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Known {
    /// The agents created on it and not removed since.
    pub created: BTreeSet<u32>,
    /// The definitions it was sent (`0x0056`).
    pub definitions: BTreeSet<u32>,
    /// The gadget models it was sent (`0x0107` / `0x0108`).
    pub gadget_models: BTreeSet<u32>,
    /// The items it was sent (`0x0161`).
    pub items: BTreeSet<u32>,
}

/// One agent of the map's population, put in a copy.
#[derive(Debug, Clone, PartialEq)]
pub struct Spawned {
    /// The agent id the copy gave it.
    pub agent_id: u32,
    /// Its entry in the population.
    pub entry: usize,
    /// The ids its items are told by, in the entry's order.
    pub item_ids: Vec<u32>,
}

/// How many item ids each agent's slot holds (`research/Kryta-aeratemark/game/src/Agents/NpcContent.rs:37`,
/// `HELD_ITEMS`).
pub const HELD_ITEMS: usize = 4;

/// The first item id a held item may take: the client indexes its item table by the id, so it stays
/// small, above the ids a character's own items are given
/// (`research/Kryta-aeratemark/game/src/Server/Packets/NpcPackets.rs:41-50`, from ASURA's `burst.rs:31-40`).
const HELD_ITEM_BASE: u32 = 0x1000;

/// The item id one held item is told by: a slot of [`HELD_ITEMS`] ids per agent id, so two bodies never
/// share one and a body has the same ids for every viewer (aeratemark's `held_item_id`).
pub fn held_item_id(agent_id: u32, index: usize) -> u32 {
    HELD_ITEM_BASE + (agent_id & 0x7FF) * HELD_ITEMS as u32 + index as u32
}

/// The range at which an entry is created and removed, by its kind.
pub fn range_of(population: &Population, entry: &Entry) -> f32 {
    match entry.kind {
        Kind::Living { .. } => population.ranges.living,
        Kind::Gadget { .. } => population.ranges.gadget,
        Kind::MapObject { .. } => population.ranges.map_object,
        Kind::GroundItem { .. } => population.ranges.ground_item,
    }
}

/// Where one of a copy's agents stands now and which way it faces.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Standing {
    /// Where it stands.
    pub position: (f32, f32),
    /// Its plane.
    pub plane: u16,
    /// Its facing.
    pub direction: (f32, f32),
}

/// An item's `0x0161`, and its `0x015A` when it was made for a profession.
fn item_frames(item: &crate::maps::population::HeldItem, id: u32) -> Vec<Vec<u8>> {
    let mut frames = vec![item_packets::create_named_item(&item_packets::NamedItem {
        id,
        ..item.item.clone()
    })];
    if let Some(profession) = item.profession {
        frames.push(item_packets::item_set_profession(id, profession));
    }
    frames
}

/// The messages that create one of the copy's agents on a connection, and what the connection now
/// knows. `standing` is where it stands now.
pub fn create_frames(
    population: &Population,
    spawned: &Spawned,
    standing: Standing,
    known: &mut Known,
) -> Vec<Vec<u8>> {
    let entry = &population.agents[spawned.entry];
    let agent_id = spawned.agent_id;
    let mut frames = Vec::new();
    let create = agent_packets::CreateAgent {
        agent_id,
        position: standing.position,
        plane: standing.plane,
        direction: standing.direction,
        ..agent_packets::CreateAgent::LIVING
    };
    match &entry.kind {
        Kind::Living {
            definition,
            name,
            level,
            speed,
            team,
            items,
            weapons,
            properties,
        } => {
            if known.definitions.insert(*definition)
                && let Some(stated) = population.definition(*definition)
            {
                frames.push(npc_packets::npc_update_properties(&npc_packets::NpcProperties {
                    definition: stated.id,
                    model_file: stated.model_file,
                    h000a: stated.h000a,
                    visual: stated.visual,
                    h0012: stated.h0012,
                    flags: stated.flags,
                    profession: stated.profession,
                    level: stated.level,
                    name: &stated.name,
                }));
                if !stated.model_files.is_empty() {
                    frames.push(npc_packets::npc_update_model(stated.id, &stated.model_files));
                }
            }
            if let Some(name) = name {
                frames.push(npc_packets::agent_update_npc_name(agent_id, name));
            }
            if let Some(level) = level {
                frames.push(agent_packets::agent_property_update_int(
                    agent_packets::AGENT_PROPERTY_PUBLIC_LEVEL,
                    agent_id,
                    *level,
                ));
            }
            // Every map NPC of the isle starts with no effect bit (A.4: `0x00F0 [agent, 0]` in all 99
            // first creates of the map's own bodies).
            frames.push(agent_packets::agent_initial_effects(agent_id, 0));
            frames.push(agent_packets::world_create_agent(&agent_packets::CreateAgent {
                model_id: npc_packets::CHAR_CLASS_NPC_BASE | definition,
                speed_base: *speed,
                player_team_token: *team,
                h000b: agent_packets::H000B_NPC,
                ..create
            }));
            for (index, item) in items.iter().enumerate() {
                let id = spawned.item_ids[index];
                if known.items.insert(id) {
                    frames.extend(item_frames(item, id));
                }
            }
            let hand = |hand: Option<usize>| hand.map_or(0, |index| spawned.item_ids[index]);
            frames.push(npc_packets::npc_update_weapons(
                agent_id,
                hand(weapons[0]),
                hand(weapons[1]),
            ));
            for property in properties {
                frames.push(match *property {
                    Property::Int { id, value } => {
                        agent_packets::agent_property_update_int(id, agent_id, value)
                    }
                    Property::Float { id, value } => {
                        agent_packets::agent_property_update_float(id, agent_id, value)
                    }
                });
            }
        }
        Kind::Gadget {
            model,
            h0027,
            flags,
        } => {
            if known.gadget_models.insert(*model)
                && let Some(declared) = population.gadget_model(*model)
            {
                frames.push(match &declared.declaration {
                    GadgetDeclaration::Full {
                        dword1,
                        dword2,
                        byte,
                        name,
                    } => agent_packets::gadget_declare(*model, *dword1, *dword2, *byte, name),
                    GadgetDeclaration::ModelOnly => agent_packets::gadget_declare_model(*model),
                });
            }
            frames.push(agent_packets::world_create_agent(&agent_packets::CreateAgent {
                model_id: *model,
                agent_type: agent_packets::AGENT_TYPE_GADGET,
                h000b: agent_packets::H000B_GADGET,
                h0027: h0027.to_bits(),
                ..create
            }));
            frames.push(agent_packets::gadget_set_flags(agent_id, *flags));
        }
        Kind::MapObject {
            model,
            object,
            state_0x0111,
            state_0x010e,
            state_0x010f,
        } => {
            frames.push(agent_packets::world_create_agent(&agent_packets::CreateAgent {
                model_id: *model,
                agent_type: agent_packets::AGENT_TYPE_MAP_OBJECT,
                h000b: agent_packets::H000B_OBJECT,
                h0027: agent_packets::H0027_OBJECT,
                ..create
            }));
            frames.push(agent_packets::manipulate_map_object2(
                *object,
                state_0x0111.0,
                state_0x0111.1,
            ));
            frames.push(agent_packets::manipulate_map_object(
                *object,
                state_0x010e.0,
                state_0x010e.1,
            ));
            if let Some(value) = state_0x010f {
                frames.push(agent_packets::map_object_0x010f(*object, *value));
            }
        }
        Kind::GroundItem { item } => {
            let id = spawned.item_ids[0];
            if known.items.insert(id) {
                frames.extend(item_frames(item, id));
            }
            frames.push(agent_packets::world_create_agent(&agent_packets::CreateAgent {
                model_id: id,
                agent_type: agent_packets::AGENT_TYPE_ITEM,
                h000b: agent_packets::H000B_OBJECT,
                h0027: agent_packets::H0027_OBJECT,
                ..create
            }));
        }
    }
    known.created.insert(agent_id);
    frames
}

#[cfg(test)]
mod tests {
    //! The frames a copy sends for the isle, field by field against retail's own
    //! (`recordings/client/feature/isle/arrive-and-tour.jsonl`). The recording is the client's struct
    //! layer - every field widened to four bytes, strings inline, and the last dword of a `0x0161`'s
    //! modifiers cut off by the sniffer (`docs/port/02-wire.md`, "Three kinds of capture") - so both
    //! sides are read into field values by the packet table's own field lists and those are compared.
    //! Agent ids and item ids are this server's own: they must map one to one onto retail's.

    use std::collections::HashMap;
    use std::sync::Arc;
    use std::time::Instant;

    use shared::packets::types::FieldKind;
    use tokio::sync::mpsc::unbounded_channel;

    use super::super::{PeerView, Pushed, RunningCopy, Standing as PeerStanding};
    use crate::agents::Agent;
    use crate::maps::population::Population;
    use crate::server::protocol::tables;

    const RECORDING: &str =
        include_str!("../../../recordings/client/feature/isle/arrive-and-tour.jsonl");
    const ISLE: &str =
        include_str!("../../../config/flavors/Vanilla/World/maps/unplaced/280/agents.json");

    /// One field's value.
    #[derive(Debug, Clone, PartialEq)]
    enum Val {
        /// A scalar: a byte, word, dword or a float's bits.
        N(u64),
        /// A string's units.
        Units(Vec<u16>),
        /// A counted list of dwords.
        Dwords(Vec<u32>),
        /// A nested count and the dwords the layer holds of it.
        Nested(u32, Vec<u32>),
    }

    fn u16_at(bytes: &[u8], at: usize) -> u16 {
        u16::from_le_bytes([bytes[at], bytes[at + 1]])
    }

    fn u32_at(bytes: &[u8], at: usize) -> u32 {
        u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap())
    }

    /// A frame this server built, read by its table row.
    fn wire_values(frame: &[u8]) -> (u16, Vec<Val>) {
        let header = u16_at(frame, 0);
        let row = tables::lookup(header, false).expect("a server message");
        let mut at = 0;
        let mut values = Vec::new();
        let mut fields = row.fields.iter();
        while let Some(field) = fields.next() {
            match field.kind {
                FieldKind::MsgHeader => at += 2,
                FieldKind::MsgHeaderGame => at += 4,
                FieldKind::AgentId | FieldKind::Dword | FieldKind::Float => {
                    values.push(Val::N(u64::from(u32_at(frame, at))));
                    at += 4;
                }
                FieldKind::Vect2 => {
                    values.push(Val::N(u64::from(u32_at(frame, at))));
                    values.push(Val::N(u64::from(u32_at(frame, at + 4))));
                    at += 8;
                }
                FieldKind::Byte => {
                    values.push(Val::N(u64::from(frame[at])));
                    at += 1;
                }
                FieldKind::Word => {
                    values.push(Val::N(u64::from(u16_at(frame, at))));
                    at += 2;
                }
                FieldKind::String16 => {
                    let count = usize::from(u16_at(frame, at));
                    values.push(Val::Units((0..count).map(|unit| u16_at(frame, at + 2 + unit * 2)).collect()));
                    at += 2 + count * 2;
                }
                FieldKind::Array32 => {
                    let count = usize::from(u16_at(frame, at));
                    values.push(Val::Dwords((0..count).map(|unit| u32_at(frame, at + 2 + unit * 4)).collect()));
                    at += 2 + count * 4;
                }
                FieldKind::NestedStruct => {
                    let count = usize::from(frame[at]);
                    let dwords: Vec<u32> = (0..count).map(|unit| u32_at(frame, at + 1 + unit * 4)).collect();
                    values.push(Val::Nested(count as u32, dwords));
                    at += 1 + count * 4;
                    fields.next();
                }
                other => panic!("no reader for {other:?}"),
            }
        }
        assert_eq!(at, frame.len(), "the frame {header:#06x} is exactly its fields");
        (header, values)
    }

    /// A recorded struct, read by the same row.
    fn struct_values(header: u16, data: &[u8]) -> Vec<Val> {
        let row = tables::lookup(header, false).expect("a server message");
        let mut at = 0;
        let mut values = Vec::new();
        let mut fields = row.fields.iter();
        while let Some(field) = fields.next() {
            match field.kind {
                FieldKind::MsgHeader | FieldKind::MsgHeaderGame => at += 4,
                FieldKind::AgentId | FieldKind::Dword | FieldKind::Float => {
                    values.push(Val::N(u64::from(u32_at(data, at))));
                    at += 4;
                }
                FieldKind::Byte => {
                    values.push(Val::N(u64::from(u32_at(data, at) & 0xFF)));
                    at += 4;
                }
                FieldKind::Word => {
                    values.push(Val::N(u64::from(u32_at(data, at) & 0xFFFF)));
                    at += 4;
                }
                FieldKind::Vect2 => {
                    values.push(Val::N(u64::from(u32_at(data, at))));
                    values.push(Val::N(u64::from(u32_at(data, at + 4))));
                    at += 8;
                }
                FieldKind::String16 => {
                    let capacity = usize::from(field.length);
                    let units: Vec<u16> = (0..capacity)
                        .map(|unit| u16_at(data, at + unit * 2))
                        .take_while(|unit| *unit != 0)
                        .collect();
                    values.push(Val::Units(units));
                    at += capacity * 2;
                }
                FieldKind::Array32 => {
                    let count = u32_at(data, at) as usize;
                    values.push(Val::Dwords((0..count).map(|unit| u32_at(data, at + 4 + unit * 4)).collect()));
                    at += 4 + usize::from(field.length) * 4;
                }
                FieldKind::NestedStruct => {
                    // The sniffer's struct ends four bytes short: the count, when present, and every
                    // modifier but the last.
                    let count = if data.len() >= at + 4 { u32_at(data, at) } else { 0 };
                    let held = data.len().saturating_sub(at + 4) / 4;
                    values.push(Val::Nested(count, (0..held).map(|unit| u32_at(data, at + 4 + unit * 4)).collect()));
                    fields.next();
                    at = data.len();
                }
                other => panic!("no reader for {other:?}"),
            }
        }
        values
    }

    /// The positions of a message's fields that name an agent (`false`) or an item (`true`), which are
    /// this server's own. Retail numbers its agents and its items apart, so they are mapped apart.
    fn id_positions(header: u16, values: &[Val]) -> Vec<(usize, bool)> {
        match header {
            0x009B | 0x00F0 | 0x0115 | 0x0021 => vec![(0, false)],
            0x0161 | 0x015A => vec![(0, true)],
            0x006D => vec![(0, false), (1, true), (2, true)],
            0x009F | 0x00A2 => vec![(1, false)],
            0x0020 if values[2] == Val::N(4) => vec![(0, false), (1, true)],
            0x0020 => vec![(0, false)],
            _ => Vec::new(),
        }
    }

    /// Retail's ids against this server's, one to one.
    #[derive(Default)]
    struct Ids {
        ours: HashMap<u64, u64>,
        theirs: HashMap<u64, u64>,
    }

    impl Ids {
        fn same(&mut self, recorded: u64, built: u64, item: bool) -> bool {
            let space = if item { 1 << 40 } else { 0 };
            let (recorded, built) = (recorded | if recorded == 0 { 0 } else { space }, built | if built == 0 { 0 } else { space });
            if recorded == 0 || built == 0 {
                return recorded == built;
            }
            let forward = *self.ours.entry(recorded).or_insert(built);
            let back = *self.theirs.entry(built).or_insert(recorded);
            forward == built && back == recorded
        }
    }

    /// Compare one built frame with one recorded struct, field by field.
    fn compare(built: &[u8], seq: u64, recorded: &(u16, Vec<u8>), ids: &mut Ids) {
        let (header, ours) = wire_values(built);
        assert_eq!(header, recorded.0, "seq {seq}: the message");
        let theirs = struct_values(recorded.0, &recorded.1);
        assert_eq!(ours.len(), theirs.len(), "seq {seq}: the field count");
        let ids_at = id_positions(header, &theirs);
        for (index, (mine, retail)) in ours.iter().zip(theirs.iter()).enumerate() {
            match (mine, retail) {
                (Val::N(mine), Val::N(retail)) if ids_at.iter().any(|(at, _)| *at == index) => {
                    let item = ids_at.iter().any(|(at, item)| *at == index && *item);
                    assert!(ids.same(*retail, *mine, item), "seq {seq} {header:#06x} field {index}: id {mine} for retail's {retail}");
                }
                (Val::Nested(count, mine), Val::Nested(recorded_count, retail)) => {
                    // A list retail sent whole, or the recorded prefix where no source holds the last
                    // dword (the population file's `modifiers_complete`).
                    assert!(
                        count == recorded_count || count + 1 == *recorded_count,
                        "seq {seq}: the modifier count {count} against {recorded_count}"
                    );
                    assert_eq!(&mine[..retail.len().min(mine.len())], &retail[..retail.len().min(mine.len())], "seq {seq}: the modifiers");
                }
                _ => assert_eq!(mine, retail, "seq {seq} {header:#06x} field {index}"),
            }
        }
    }

    /// The recording's server messages, by seq.
    fn recorded() -> HashMap<u64, (u16, Vec<u8>)> {
        let mut out = HashMap::new();
        for line in RECORDING.lines().filter(|line| line.starts_with("{\"seq\"")) {
            let record: serde_json::Value = serde_json::from_str(line).expect("a record");
            if record["direction"] != "StoC" {
                continue;
            }
            let Some(hex) = record["data"].as_str() else {
                continue;
            };
            let bytes = (0..hex.len())
                .step_by(2)
                .map(|at| u8::from_str_radix(&hex[at..at + 2], 16).unwrap())
                .collect();
            out.insert(
                record["seq"].as_u64().unwrap(),
                (record["header"].as_u64().unwrap() as u16, bytes),
            );
        }
        out
    }

    /// The messages this area sends.
    const SENT: [u16; 15] = [
        0x0056, 0x0057, 0x009B, 0x00F0, 0x0020, 0x0161, 0x015A, 0x006D, 0x0107, 0x0108, 0x0115,
        0x0111, 0x010E, 0x010F, 0x009F,
    ];

    fn view(player_id: u32) -> PeerView {
        PeerView {
            player_id,
            agent_id: player_id,
            name: "visitor".to_string(),
            standing: PeerStanding {
                position: (-6036.0, -2519.0),
                plane: 0,
                direction: (0.0, 1.0),
            },
            equipped: [0; 9],
            displayed_rank: 0,
            map_id: 280,
            district: 1,
        }
    }

    /// A copy of the isle with its population, a player standing at retail's arrival point (seq 912),
    /// loaded.
    /// A copy, the loaded connection's outbox and the load's two parts.
    type Loaded = (RunningCopy, tokio::sync::mpsc::UnboundedReceiver<Pushed>, (Vec<Vec<u8>>, Vec<Vec<u8>>));

    fn isle() -> Loaded {
        let population = Arc::new(Population::from_json(ISLE, 280).expect("the isle's population"));
        let mut copy = RunningCopy::new(280, 1);
        let mut next = 500;
        copy.populate(population, || {
            next += 1;
            next
        }, None);
        copy.place(1, Agent::new(1, (-6036.0, -2519.0), 0, (0.0, 1.0), 288.0));
        let (sending, receiving) = unbounded_channel();
        copy.join(view(1), sending, Instant::now());
        let load = copy.load_content(1);
        (copy, receiving, load)
    }

    #[test]
    fn the_isle_s_load_is_retail_s_message_for_message() {
        let recorded = recorded();
        let (_, _, (before, after)) = isle();
        let mut ids = Ids::default();
        // Before the player: seq 1088-1116, the map objects and gadgets in range.
        let retail_before: Vec<u64> = (1088..=1116).collect();
        assert_eq!(before.len(), retail_before.len(), "the map objects and gadgets before the player");
        for (frame, seq) in before.iter().zip(&retail_before) {
            compare(frame, *seq, &recorded[seq], &mut ids);
        }
        // After 0x018E: seq 1155-1375, the gadget and the NPCs in range. Razah's 0x00A6 (seq 1335)
        // has no meaning in any source and is not sent.
        let retail_after: Vec<u64> = (1155..=1375)
            .filter(|seq| recorded.get(seq).is_some_and(|(header, _)| SENT.contains(header) || *header == 0x00A2))
            .collect();
        let skipped: Vec<u64> = (1155..=1375)
            .filter(|seq| recorded.get(seq).is_some_and(|(header, _)| *header == 0x00A6))
            .collect();
        assert_eq!(skipped, vec![1335]);
        assert_eq!(after.len(), retail_after.len(), "the NPCs after the load");
        for (frame, seq) in after.iter().zip(&retail_after) {
            compare(frame, *seq, &recorded[seq], &mut ids);
        }
    }

    #[test]
    fn a_walk_past_an_npc_creates_removes_and_re_creates_it_as_retail_does() {
        let recorded = recorded();
        let (mut copy, mut receiving, _) = isle();
        // A66, an "In the Area" target at (-8271, 2267), first created as the player walked (seq
        // 1465-1470), removed (seq 3185) and created again without its item (seq 3330-3334).
        let population = Population::from_json(ISLE, 280).unwrap();
        let index = population.agents.iter().position(|entry| entry.recorded_agent == 66).unwrap();
        let ours = copy.spawned().iter().find(|one| one.entry == index).unwrap().clone();
        let mine = |frames: &[Vec<u8>]| -> Vec<Vec<u8>> {
            frames
                .iter()
                .filter(|frame| {
                    let header = u16_at(frame, 0);
                    // Every frame's first field follows its two-byte header; a map object's `0x010F` is five bytes.
                    if frame.len() < 6 {
                        return false;
                    }
                    let first = u32_at(frame, 2);
                    match header {
                        0x0161 | 0x015A => ours.item_ids.contains(&first),
                        _ => first == ours.agent_id,
                    }
                })
                .cloned()
                .collect()
        };
        let mut walk_to = |copy: &mut RunningCopy, at: (f32, f32)| -> Vec<Vec<u8>> {
            copy.with_agent(1, |agent| agent.position = at);
            copy.update_sight();
            let mut frames = Vec::new();
            while let Ok(pushed) = receiving.try_recv() {
                if let Pushed::Frames(sent) = pushed {
                    frames.extend(sent);
                }
            }
            mine(&frames)
        };
        let mut ids = Ids::default();
        let created = walk_to(&mut copy, (-8271.0, 2267.0));
        let first = [1465u64, 1466, 1468, 1469, 1470];
        assert_eq!(created.len(), first.len(), "9B F0 20 161 6D");
        for (frame, seq) in created.iter().zip(&first) {
            compare(frame, *seq, &recorded[seq], &mut ids);
        }
        let removed = walk_to(&mut copy, (-1000.0, -6000.0));
        assert_eq!(removed.len(), 1, "a lone 0x0021");
        compare(&removed[0], 3185, &recorded[&3185], &mut ids);
        let again = walk_to(&mut copy, (-8271.0, 2267.0));
        let second = [3330u64, 3331, 3333, 3334];
        assert_eq!(again.len(), second.len(), "9B F0 20 6D: no item the second time");
        for (frame, seq) in again.iter().zip(&second) {
            compare(frame, *seq, &recorded[seq], &mut ids);
        }
    }

    #[test]
    fn each_living_agent_of_the_isle_has_a_unit_by_its_level_or_its_stated_numbers() {
        let rules = crate::agents::BodyRules::from_json(include_str!(
            "../../../config/flavors/Vanilla/World/body.json"
        ))
        .expect("the body numbers");
        let population = Arc::new(Population::from_json(ISLE, 280).expect("the isle's population"));
        let mut copy = RunningCopy::new(280, 1);
        let mut next = 0;
        copy.populate(population.clone(), || {
            next += 1;
            next
        }, Some(&rules));
        let mut living = 0;
        for one in copy.spawned() {
            let entry = &population.agents[one.entry];
            let crate::maps::population::Kind::Living { definition, level, .. } = &entry.kind else {
                assert!(copy.unit_of(one.agent_id).is_none());
                continue;
            };
            living += 1;
            let stated = population.definition(*definition).unwrap();
            let unit = copy.unit_of(one.agent_id).expect("a living agent has a unit");
            assert_eq!(unit.level(), level.unwrap_or(u32::from(stated.level)));
            if *definition == 144 {
                // The Master of Damage: "590 health, 30 energy" (`docs/evidence/isle-of-the-nameless/wiki.md`).
                assert_eq!((unit.max_health(), unit.max_energy()), (590, 30));
            }
        }
        assert_eq!(living, 99);
    }
}

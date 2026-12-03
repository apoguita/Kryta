//! A player's conversation with an NPC: the walk a talk starts with, the page it opens, and the page
//! each choice leads to. The reference's `PlayerMenu` / `GossipMenu`
//! (`src/server/game/Entities/Creature/GossipDef.{h,cpp}`, `PlayerMenu::SendGossipMenu`), with this
//! game's messages; what an NPC says is its map's `dialogues.json` (`game/src/Maps/Dialogues.rs`).
//!
//! Every message, value and order is retail's (`recordings/client/feature/isle/
//! master-of-combat-dialogue.jsonl`, read in `docs/evidence/recordings-2026-12-02/
//! isle-arrival-dialogue-gadgets.md` B.2-B.3):
//!
//! ```text
//! interact 0x8039 [npc, 0]  ->  [0x002B] 0x002A [me, npc's place, plane, plane, npc]   (seq 31-34)
//!                               then the page of choice 0
//! choice 0x803B [id]        ->  the page of that id                                     (seq 50-53)
//! a page                    ->  [0x007A]... 0x0080 body, 0x0081 [npc],
//!                               then one 0x007E per button and 0x009F [12, npc, 0], each a
//!                               spacing after the one before                            (seq 37-43)
//! ```
//!
//! A choice the open page does not offer - by a button or by a link in its body text - is refused
//! and not answered (`research/Kryta-aeratemark/game/src/Handlers/NpcHandler.rs:496-507`, from
//! ASURA's `vendor/mod.rs:723-900`); a closing choice (128, the leave button) answers nothing (the
//! owner, 2026-12-02: the client closes the window itself).
//!
//! **Ported thin.** The walk is announced and not waited for: retail opened the page 265 ms after
//! the `0x002A` (client ticks at seq 34 and 37) with the player already near, and ASURA's walk to an
//! agent (`ASURA/crates/asura-world/src/approach.rs`, ported in aeratemark's
//! `game/src/Movement/Approach.rs`) answers the talk on arrival; that walk is not in this tree, so the
//! page goes out at once. The NPC's `0x002E` after a first page (seq 45, 124, 186, 255: the Master of
//! Combat turning to -2.4538 rad) and the unprompted `0x007A` at seq 260 are not sent: no source says
//! what decides either.

use crate::agents::Agent;
use crate::maps::dialogues::{Dialogue, Page};
use crate::server::packets::{agent_packets, npc_packets};

/// The conversation a connection has open.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OpenDialogue {
    /// The map it was opened on.
    pub map_id: u32,
    /// The NPC agent speaking.
    pub npc: u32,
    /// Its definition, whose dialogue it is.
    pub definition: u32,
    /// The page shown.
    pub page: u32,
}

/// A page's frames: the ones sent at once, and the ones owed later, each with its time after them.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Paced {
    /// Sent at once: the notices, the body and the sender.
    pub now: Vec<Vec<u8>>,
    /// Owed: each button and the closing property, with its milliseconds after `now`.
    pub later: Vec<(u32, Vec<u8>)>,
}

/// What a choice does.
#[derive(Debug, Clone, PartialEq)]
pub enum Chosen {
    /// The page it leads to, and its frames.
    Page(u32, Paced),
    /// It closes the dialogue; nothing is sent.
    Closed,
    /// The open page does not offer it; nothing is sent.
    Refused,
}

/// The frames of one page said by `npc`, its steps after the body `spacing_ms` apart.
pub fn page_frames(npc: u32, page: &Page, spacing_ms: u32) -> Paced {
    let mut now: Vec<Vec<u8>> = page
        .notices
        .iter()
        .map(|notice| {
            npc_packets::dialog_notice(
                notice.dword,
                [&notice.strings[0], &notice.strings[1], &notice.strings[2]],
                notice.dwords,
            )
        })
        .collect();
    now.push(npc_packets::dialog_body(&page.body));
    now.push(npc_packets::dialog_sender(npc));
    let later: Vec<(u32, Vec<u8>)> = page
        .buttons
        .iter()
        .map(|button| {
            npc_packets::dialog_button(button.icon, &button.label, button.choice, button.skill)
        })
        .chain(std::iter::once(agent_packets::agent_property_update_int(
            npc_packets::PROPERTY_TALKED_TO,
            npc,
            0,
        )))
        .enumerate()
        .map(|(step, frame)| (spacing_ms.saturating_mul(step as u32 + 1), frame))
        .collect();
    Paced { now, later }
}

/// What `choice` does in the open dialogue, and the page it then shows.
pub fn choose(dialogue: &Dialogue, open: &OpenDialogue, choice: u32, spacing_ms: u32) -> Chosen {
    let offered = dialogue
        .page(open.page)
        .is_some_and(|page| page.offers(choice));
    if !offered {
        return Chosen::Refused;
    }
    if dialogue.closing.contains(&choice) {
        return Chosen::Closed;
    }
    match dialogue.page(choice) {
        Some(page) => Chosen::Page(choice, page_frames(open.npc, page, spacing_ms)),
        None => Chosen::Refused,
    }
}

/// The walk a talk starts with: the walker's movement type and speed when they change, then
/// `0x002A` naming the NPC where it stands (seq 33-34: `0x002B [25, 1.0, 1]`, `0x002A [25, (-5832,
/// 1761), 0, 0, 28]`). The speed's rule is the one every walk of this tree keeps
/// (`Districts/Running.rs`, `walk_to`; aeratemark's `Movement/Approach.rs:217-223`, from ASURA's
/// `approach.rs`): sent only when the type or the factor was not already 1 and 1.0. The client walks
/// itself; the copy learns where from its reports.
pub fn walk_frames(walker: &mut Agent, npc: u32, at: (f32, f32), plane: u16) -> Vec<Vec<u8>> {
    let mut frames = Vec::new();
    if walker.move_type != 1 || walker.move_speed != 1.0 {
        walker.move_type = 1;
        walker.move_speed = 1.0;
        frames.push(agent_packets::agent_update_speed(walker.agent_id, 1.0, 1).1);
    }
    frames.push(
        agent_packets::agent_update_destination(walker.agent_id, at, plane, walker.plane, npc).1,
    );
    frames
}

#[cfg(test)]
mod tests {
    //! The whole recorded conversation, built by this file and compared with retail's messages field
    //! by field: each side is read into values by the packet table's own field lists.

    use std::collections::HashMap;

    use shared::packets::types::FieldKind;

    use super::*;
    use crate::maps::dialogues::Dialogues;
    use crate::maps::population::Population;
    use crate::server::protocol::tables;

    const RECORDING: &str =
        include_str!("../../../recordings/client/feature/isle/master-of-combat-dialogue.jsonl");
    const ISLE: &str =
        include_str!("../../../config/flavors/Vanilla/World/maps/unplaced/280/agents.json");
    const DIALOGUES: &str =
        include_str!("../../../config/flavors/Vanilla/World/maps/unplaced/280/dialogues.json");

    /// The player and the Master of Combat, as retail numbered them (seq 31, 38).
    const PLAYER: u32 = 25;
    const MASTER: u32 = 28;

    #[derive(Debug, Clone, PartialEq)]
    enum Val {
        N(u64),
        Units(Vec<u16>),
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
        for field in row.fields {
            match field.kind {
                FieldKind::MsgHeader => at += 2,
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
                    assert!(
                        count <= usize::from(field.length),
                        "{header:#06x}: a string past its field"
                    );
                    values.push(Val::Units(
                        (0..count)
                            .map(|unit| u16_at(frame, at + 2 + unit * 2))
                            .collect(),
                    ));
                    at += 2 + count * 2;
                }
                other => panic!("no reader for {other:?}"),
            }
        }
        assert_eq!(
            at,
            frame.len(),
            "the frame {header:#06x} is exactly its fields"
        );
        (header, values)
    }

    /// A recorded struct, every field widened to four bytes and a string its whole capacity.
    fn struct_values(header: u16, data: &[u8]) -> Vec<Val> {
        let row = tables::lookup(header, false).expect("a server message");
        let mut at = 0;
        let mut values = Vec::new();
        for field in row.fields {
            match field.kind {
                FieldKind::MsgHeader => at += 4,
                FieldKind::AgentId | FieldKind::Dword | FieldKind::Float => {
                    values.push(Val::N(u64::from(u32_at(data, at))));
                    at += 4;
                }
                FieldKind::Vect2 => {
                    values.push(Val::N(u64::from(u32_at(data, at))));
                    values.push(Val::N(u64::from(u32_at(data, at + 4))));
                    at += 8;
                }
                FieldKind::Byte => {
                    values.push(Val::N(u64::from(u32_at(data, at) & 0xFF)));
                    at += 4;
                }
                FieldKind::Word => {
                    values.push(Val::N(u64::from(u32_at(data, at) & 0xFFFF)));
                    at += 4;
                }
                FieldKind::String16 => {
                    let capacity = usize::from(field.length);
                    values.push(Val::Units(
                        (0..capacity)
                            .map(|unit| u16_at(data, at + unit * 2))
                            .take_while(|unit| *unit != 0)
                            .collect(),
                    ));
                    at += capacity * 2;
                }
                other => panic!("no reader for {other:?}"),
            }
        }
        values
    }

    /// One record of the recording.
    struct Record {
        client: bool,
        header: u16,
        tick: u64,
        data: Vec<u8>,
    }

    fn recording() -> HashMap<u64, Record> {
        let mut out = HashMap::new();
        for line in RECORDING
            .lines()
            .filter(|line| line.starts_with("{\"seq\""))
        {
            let record: serde_json::Value = serde_json::from_str(line).expect("a record");
            let hex = record["data"].as_str().expect("its bytes");
            out.insert(
                record["seq"].as_u64().unwrap(),
                Record {
                    client: record["direction"] == "CToS",
                    header: record["header"].as_u64().unwrap() as u16,
                    tick: record["tick"].as_u64().unwrap(),
                    data: (0..hex.len())
                        .step_by(2)
                        .map(|at| u8::from_str_radix(&hex[at..at + 2], 16).unwrap())
                        .collect(),
                },
            );
        }
        out
    }

    fn compare(built: &[u8], seq: u64, recorded: &Record) {
        let (header, ours) = wire_values(built);
        assert!(!recorded.client, "seq {seq} is the server's");
        assert_eq!(header, recorded.header, "seq {seq}: the message");
        assert_eq!(
            ours,
            struct_values(recorded.header, &recorded.data),
            "seq {seq} {header:#06x}"
        );
    }

    /// A page's frames against retail's: the ones at once with `now`, the owed ones with `later`, and
    /// each owed step's spacing against the client's ticks (a 15.6 ms clock: 125 to 157 ms recorded).
    fn compare_page(paced: &Paced, now: &[u64], later: &[u64], recording: &HashMap<u64, Record>) {
        assert_eq!(
            paced.now.len(),
            now.len(),
            "the frames at once, seq {now:?}"
        );
        assert_eq!(
            paced.later.len(),
            later.len(),
            "the frames owed, seq {later:?}"
        );
        for (frame, seq) in paced.now.iter().zip(now) {
            compare(frame, *seq, &recording[seq]);
        }
        let mut previous = (0, recording[now.last().unwrap()].tick);
        for ((after, frame), seq) in paced.later.iter().zip(later) {
            compare(frame, *seq, &recording[seq]);
            let gap = recording[seq].tick - previous.1;
            assert!(
                (125..=157).contains(&gap) && after - previous.0 == 150,
                "seq {seq}: {gap} ms after the step before, owed {} ms after it",
                after - previous.0
            );
            previous = (*after, recording[seq].tick);
        }
    }

    /// The client's `0x803B` choices, by seq.
    fn choice(recording: &HashMap<u64, Record>, seq: u64) -> u32 {
        let record = &recording[&seq];
        assert!(
            record.client && record.header == 0x3B,
            "seq {seq} is a choice"
        );
        u32_at(&record.data, 4)
    }

    #[test]
    fn the_master_of_combat_s_conversation_is_retail_s_message_for_message() {
        let recording = recording();
        let population = Population::from_json(ISLE, 280).expect("the isle's population");
        let dialogues =
            Dialogues::from_json(DIALOGUES, 280, Some(&population)).expect("its dialogues");
        let master = population
            .agents
            .iter()
            .find(|entry| entry.recorded_agent == MASTER)
            .expect("the Master of Combat");
        let crate::maps::population::Kind::Living { definition, .. } = master.kind else {
            panic!("the Master of Combat is living");
        };
        let dialogue = dialogues.of(definition).expect("its dialogue");

        // The interact (seq 31): `[28, 0]`.
        let interact = &recording[&31];
        assert!(interact.client && interact.header == 0x39);
        assert_eq!(
            (u32_at(&interact.data, 4), u32_at(&interact.data, 8)),
            (MASTER, 0)
        );

        // The walk (seq 33-34), from a player standing after a walk of its own (type 9 is what a
        // stop leaves, `Agent::stand_still`), so its speed is told.
        let mut player = Agent::new(PLAYER, (-5900.0, 1700.0), 0, (1.0, 0.0), 288.0);
        player.stand_still();
        let walk = walk_frames(&mut player, MASTER, master.position, master.plane);
        assert_eq!(walk.len(), 2);
        compare(&walk[0], 33, &recording[&33]);
        compare(&walk[1], 34, &recording[&34]);
        assert!(
            walk_frames(&mut player, MASTER, master.position, master.plane).len() == 1,
            "the speed once"
        );

        // The first page (seq 37-43).
        let mut open = OpenDialogue {
            map_id: 280,
            npc: MASTER,
            definition,
            page: 0,
        };
        let first = page_frames(
            MASTER,
            dialogue.page(0).expect("the first page"),
            dialogues.spacing_ms,
        );
        compare_page(&first, &[37, 38], &[39, 40, 41, 42, 43], &recording);

        // Every choice the client made, and the page retail answered it with.
        let steps: [(u64, &[u64], &[u64]); 9] = [
            (50, &[51, 52], &[53]),
            (77, &[78, 79], &[80, 81]),
            (114, &[116, 117], &[118, 119, 120, 121, 122]),
            (133, &[134, 135, 136], &[137]),
            (153, &[156, 157], &[158, 159]),
            (177, &[178, 179], &[180, 181, 182, 183, 184]),
            (196, &[197, 198], &[199]),
            (222, &[223, 224], &[225, 226]),
            (243, &[247, 248], &[249, 250, 251, 252, 253]),
        ];
        for (seq, now, later) in steps {
            let id = choice(&recording, seq);
            match choose(dialogue, &open, id, dialogues.spacing_ms) {
                Chosen::Page(page, paced) => {
                    assert_eq!(page, id);
                    compare_page(&paced, now, later, &recording);
                    open.page = page;
                }
                other => panic!("seq {seq}: choice {id} answered {other:?}"),
            }
        }
        // The client sent nothing else to this NPC: every client message is one of the steps.
        let mut client: Vec<u64> = recording
            .iter()
            .filter(|(_, record)| record.client && matches!(record.header, 0x39 | 0x3B))
            .map(|(seq, _)| *seq)
            .collect();
        client.sort_unstable();
        assert_eq!(client, vec![31, 50, 77, 114, 133, 153, 177, 196, 222, 243]);
    }

    #[test]
    fn leaving_closes_and_a_choice_not_offered_is_refused() {
        let population = Population::from_json(ISLE, 280).expect("the isle's population");
        let dialogues =
            Dialogues::from_json(DIALOGUES, 280, Some(&population)).expect("its dialogues");
        let dialogue = dialogues.of(142).expect("the Master of Combat's");
        let first = OpenDialogue {
            map_id: 280,
            npc: MASTER,
            definition: 142,
            page: 0,
        };
        assert_eq!(choose(dialogue, &first, 128, 150), Chosen::Closed);
        // 32 is offered by the foes-and-allies page's body, not by the first page.
        assert_eq!(choose(dialogue, &first, 32, 150), Chosen::Refused);
        assert_eq!(choose(dialogue, &first, 7, 150), Chosen::Refused);
        let replied = OpenDialogue { page: 31, ..first };
        assert!(matches!(
            choose(dialogue, &replied, 32, 150),
            Chosen::Page(32, _)
        ));
    }
}

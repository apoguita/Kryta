//! The gadget message family: what a gadget's use, a carried bundle, a shot and a pulse send, beside
//! the gadget and map object messages of the agent family (`AgentPackets.rs`: `0x0115`, `0x010E`,
//! `0x010F`, which a create sends too).
//!
//! Reference: `src/server/game/Server/Packets/` keeps a gameobject's messages with the others of its
//! family (`GameObjectPackets` in later trees, `MiscPackets` here); one file per family, as this tree
//! does it. Every layout is `game/src/Server/Protocol/Tables.rs`'s row, and every use cites the
//! record it was measured in: `recordings/client/feature/isle/gadgets.jsonl` (test 30, read in
//! `docs/evidence/recordings-2026-12-02/isle-arrival-dialogue-gadgets.md` section C). No source names
//! the meaning of most of these fields; they are carried raw.

/// `GAME_SMSG_AGENT_UPDATE_DESTINATION` (`0x002A`): an agent sent walking at a point and an agent
/// there (seq 34 `[25, (-8725, 5075), 0, 0, 21]`, seq 778 `[25, (-9350, 3544), 65, 65, 19]`).
pub const AGENT_UPDATE_DESTINATION: u16 = 0x002A;
/// `0x003B`, unnamed in the packet table: an agent and three bytes (seq 146 `[25, 6, 0, 0]`, seq 209
/// `[25, 6, 0, 5]`).
pub const AGENT_0X003B: u16 = 0x003B;
/// `0x0047`, unnamed in the packet table: two dwords, a point and a word (seq 400 `[16.0, 0.25,
/// (-8257.44, 2379.55), 0]`).
pub const SHOT_0X0047: u16 = 0x0047;
/// `GAME_SMSG_AGENT_PROPERTY_PLAY_EFFECT` (`0x00A1`): an effect at a point (seq 342 `[(-8257.44,
/// 2379.55), 0, 0, 151, 0, 0]`).
pub const PLAY_EFFECT_AT: u16 = 0x00A1;
/// `0x00CF`, unnamed in the packet table: an agent and a dword (seq 1037 `[25, 6]`).
pub const AGENT_0X00CF: u16 = 0x00CF;
/// `0x0112`, unnamed in the packet table: a gadget and a byte (seq 814 `[19, 6]`, seq 1030 `[19, 2]`).
pub const GADGET_0X0112: u16 = 0x0112;
/// `0x0151`, unnamed in the packet table: a word and an item - the bundle held, or 0 when it is let go
/// of (seq 142 `[1, 203]`, seq 205 `[1, 0]`).
pub const BUNDLE_HELD: u16 = 0x0151;

/// The agent property a pulse's strike names its skill by (`0x009F [10, 25, 499]`, seq 1038).
pub const STRIKE_SKILL_PROPERTY: u32 = 10;
/// The float property a strike or a shot's hit carries its share of maximum Health in (`0x00A2 [17,
/// 25, -0.0592784]`, seq 1039; `[17, a, -1.4729]`, seq 384-399). Rurik reads 17 as the critical hit
/// (`docs/evidence/recordings-2026-12-02/rurik.md:102`); the values here are a Health debit.
pub const STRIKE_HEALTH_PROPERTY: u32 = 17;
/// The agent property a strike ends with (`0x009F [20, 25, 396]`, seq 1040).
pub const STRIKE_AFTER_PROPERTY: u32 = 20;

fn frame(header: u16, body: &[u8]) -> Vec<u8> {
    let mut frame = Vec::with_capacity(2 + body.len());
    frame.extend_from_slice(&header.to_le_bytes());
    frame.extend_from_slice(body);
    frame
}

/// `0x002A`: the agent, the point, two plane words and the agent at the point (`Tables.rs`: `Dword,
/// Vect2, Word, Word, Dword`).
pub fn agent_update_destination(
    agent: u32,
    point: (f32, f32),
    planes: (u16, u16),
    target: u32,
) -> Vec<u8> {
    let mut body = Vec::with_capacity(20);
    body.extend_from_slice(&agent.to_le_bytes());
    body.extend_from_slice(&point.0.to_le_bytes());
    body.extend_from_slice(&point.1.to_le_bytes());
    body.extend_from_slice(&planes.0.to_le_bytes());
    body.extend_from_slice(&planes.1.to_le_bytes());
    body.extend_from_slice(&target.to_le_bytes());
    frame(AGENT_UPDATE_DESTINATION, &body)
}

/// `0x003B`: the agent and three bytes (`AgentId, Byte, Byte, Byte`).
pub fn agent_0x003b(agent: u32, first: u8, second: u8, third: u8) -> Vec<u8> {
    let mut body = Vec::with_capacity(7);
    body.extend_from_slice(&agent.to_le_bytes());
    body.extend_from_slice(&[first, second, third]);
    frame(AGENT_0X003B, &body)
}

/// `0x0047`: two dwords (here floats, as recorded), a point and a word (`Dword, Dword, Vect2, Word`).
pub fn shot_0x0047(first: f32, second: f32, point: (f32, f32), word: u16) -> Vec<u8> {
    let mut body = Vec::with_capacity(18);
    body.extend_from_slice(&first.to_le_bytes());
    body.extend_from_slice(&second.to_le_bytes());
    body.extend_from_slice(&point.0.to_le_bytes());
    body.extend_from_slice(&point.1.to_le_bytes());
    body.extend_from_slice(&word.to_le_bytes());
    frame(SHOT_0X0047, &body)
}

/// `0x00A1`: a point, its plane, an agent, the effect and two bytes (`Vect2, Word, AgentId, Word,
/// Byte, Byte`).
pub fn play_effect_at(point: (f32, f32), plane: u16, agent: u32, effect: u16) -> Vec<u8> {
    let mut body = Vec::with_capacity(18);
    body.extend_from_slice(&point.0.to_le_bytes());
    body.extend_from_slice(&point.1.to_le_bytes());
    body.extend_from_slice(&plane.to_le_bytes());
    body.extend_from_slice(&agent.to_le_bytes());
    body.extend_from_slice(&effect.to_le_bytes());
    body.extend_from_slice(&[0, 0]);
    frame(PLAY_EFFECT_AT, &body)
}

/// `0x00CF`: the agent and a dword (`AgentId, Dword`).
pub fn agent_0x00cf(agent: u32, value: u32) -> Vec<u8> {
    let mut body = Vec::with_capacity(8);
    body.extend_from_slice(&agent.to_le_bytes());
    body.extend_from_slice(&value.to_le_bytes());
    frame(AGENT_0X00CF, &body)
}

/// `0x0112`: the gadget and a byte (`Dword, Byte`).
pub fn gadget_0x0112(gadget: u32, value: u8) -> Vec<u8> {
    let mut body = Vec::with_capacity(5);
    body.extend_from_slice(&gadget.to_le_bytes());
    body.push(value);
    frame(GADGET_0X0112, &body)
}

/// `0x0151`: a word and the item (`Word, Dword`).
pub fn bundle_held(word: u16, item: u32) -> Vec<u8> {
    let mut body = Vec::with_capacity(6);
    body.extend_from_slice(&word.to_le_bytes());
    body.extend_from_slice(&item.to_le_bytes());
    frame(BUNDLE_HELD, &body)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_frame_is_its_table_row_s_size() {
        use crate::server::protocol::tables;
        let size = |frame: &[u8]| {
            let header = u16::from_le_bytes([frame[0], frame[1]]);
            (
                tables::lookup(header, false)
                    .expect("a server message")
                    .size,
                frame.len(),
            )
        };
        for frame in [
            agent_update_destination(25, (-8725.0, 5075.0), (0, 0), 21),
            agent_0x003b(25, 6, 0, 5),
            shot_0x0047(16.0, 0.25, (-8257.44, 2379.55), 0),
            play_effect_at((-8257.44, 2379.55), 0, 0, 151),
            agent_0x00cf(25, 6),
            gadget_0x0112(19, 6),
            bundle_held(1, 203),
        ] {
            let (declared, built) = size(&frame);
            assert_eq!(
                declared,
                built,
                "{:#06x}",
                u16::from_le_bytes([frame[0], frame[1]])
            );
        }
    }
}

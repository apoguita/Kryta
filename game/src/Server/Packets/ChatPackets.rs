//! The chat message family: a line spoken, and who spoke it.
//!
//! Reference: `src/server/game/Server/Packets/ChatPackets.{h,cpp}` - one file pair per message family,
//! and this is the family that carries chat. Nothing of its *contents* crosses: these headers, these
//! layouts and these channel numbers are this client's. They come from the GameServer the working
//! implementation ports (`research/OpenTyria/code/OpenTyria/GmChat.c`, `GmChat.h:3-20`) and from the
//! measured wire in `research/Rurik/studies/chat/FINDINGS.md`, and `docs/decisions/0012-chat-text-is-sent.md`
//! records why the measurement is what this file carries.
//!
//! **A line is a pair, never a lone body.** One or more `0x005D` body fragments, then exactly one commit
//! tag: `0x0061 [sender player id, channel]` for a player's line, `0x005E [subject player id, channel]`
//! for a line the server composed. A bare `0x005D` renders nothing and is silently held by the client
//! (`Rurik/studies/isle/FINDINGS.md:393-398`), and every one of the 225 tags in that corpus sits directly
//! after a body (`studies/chat/FINDINGS.md:60-61`).
//!
//! **The body is a coded string.** For an All-chat line it is `0x0108` (the All-chat body wrapper), the
//! literal mark `0x0107`, the text, and the terminator `0x0001` - the framing on 3 of 3 observed
//! channel-3 bodies, and the eight units the one confirmed render carried: `5d00 0800 0108 0107 h e l l o
//! 0001` (`studies/chat/FINDINGS.md:263`). Two independent witnesses write those exact bytes: the
//! measurement, and the GameServer's own builder `GmText_BuildLiteral`
//! (`research/OpenTyria/code/OpenTyria/GmText.c:43-57`).

/// `GAME_SMSG_CHAT_MESSAGE_CORE` (`0x005D`): one fragment of a body, `2 + 2 + 2n`.
pub const CHAT_MESSAGE_CORE: u16 = 0x005D;
/// `GAME_SMSG_CHAT_MESSAGE_SERVER` (`0x005E`): 5 bytes - the server itself speaking, and who it is about.
pub const CHAT_MESSAGE_SERVER: u16 = 0x005E;
/// `GAME_SMSG_CHAT_MESSAGE_LOCAL` (`0x0061`): 5 bytes - which player spoke, on which channel.
pub const CHAT_MESSAGE_LOCAL: u16 = 0x0061;

/// The declared capacity of `0x005D`'s `String16`, in units: 122.
pub const CHAT_MESSAGE_CORE_UNITS: usize = 122;

/// Where a line is split, in units: **121**, one less than the capacity.
///
/// Measured, not derived: both multi-part lines in the corpus split their coded string at exactly
/// 121 = declared(122) - 1, the same exclusive-cap rule `0x00F3`'s `string16(8)` shows
/// (`studies/chat/FINDINGS.md:68-69`). A cap read off the field width would say 122, which is what the
/// GameServer does and what put the `/maps` answer past what one frame carries.
pub const CHAT_MESSAGE_FRAGMENT_UNITS: usize = 121;

/// The leading word of an All-chat body: string id 8, the wrapper the client unwraps
/// (`studies/chat/FINDINGS.md:238-244`).
pub const ALL_BODY_WRAPPER: u16 = 0x0108;
/// The literal-run opening mark: what follows is text, not an archive string id.
pub const LITERAL_MARK: u16 = 0x0107;
/// The coded string's terminator: `TERM_INTERMEDIATE` (`GmText.c:4`).
pub const LITERAL_END: u16 = 0x0001;
/// `TERM_FINAL` (`GmText.c:3`): the other end-of-run code, which a literal run never carries.
pub const TERM_FINAL: u16 = 0x0000;

/// Whether a player's text may be echoed: GWPS refuses a line that carries either terminator.
///
/// Reference: `GmText_ValidateUserMessage` (`research/OpenTyria/code/OpenTyria/GmText.c:32-41`) - a
/// `0x0000` or `0x0001` in what a player typed would end the literal run early and have the client read
/// the rest as codes, so the line is refused rather than sent (`GmChat.c:166-169`).
pub fn valid_user_message(units: &[u16]) -> bool {
    !units
        .iter()
        .any(|&unit| unit == TERM_FINAL || unit == LITERAL_END)
}

/// `Channel_All`, in the client's own enum (`GmChat.h:7`): the channel `!` speaks on.
pub const CHANNEL_ALL: u8 = 3;
/// `Channel_Emote` (`GmChat.h:10`): what a `/bow` reply is committed on.
pub const CHANNEL_EMOTE: u8 = 6;
/// `Channel_Warning` (`GmChat.h:11`): the middle-of-the-screen panel that draws the `TxtError` frame and
/// does not parse `<c>` tags.
pub const CHANNEL_WARNING: u8 = 7;
/// `Channel_Global` (`GmChat.h:14`): the channel GWPS answers a command on
/// (`GmChat.c:140`, `GameSrv_SendInvalidCommand`).
pub const CHANNEL_GLOBAL: u8 = 10;
/// `Channel_Group` (`GmChat.h:15`): the channel `#` speaks on.
pub const CHANNEL_GROUP: u8 = 11;
/// `Channel_Trade` (`GmChat.h:16`): the channel `$` speaks on.
pub const CHANNEL_TRADE: u8 = 12;
/// `Channel_Advisory` (`GmChat.h:17`): the channel retail's notices about a line and its throttle
/// refusal are committed on (`recordings/client/feature/chat/throttle.jsonl` seq 42 and 161,
/// `trade-explorable.jsonl` seq 50, `channels-outpost.jsonl` seq 1140: `0x005E [player, 13]`).
pub const CHANNEL_ADVISORY: u8 = 13;

/// The notice retail adds after a line spoken in an **outpost** that no other player hears: one
/// string id, `#1915`, no parameter (`channels-outpost.jsonl` seq 1139, after a Team line;
/// `throttle.jsonl` seq 41, 102, 131, 359, 519, after an All line with nobody else in the outpost).
/// Its wording is the archive's and is not known here.
pub const NOTICE_HEARD_BY_NOBODY_OUTPOST: [u16; 1] = [0x087B];
/// The notice retail adds after a line spoken in an **explorable** with nobody else in it: `#1916`, no
/// parameter (`trade-explorable.jsonl` seq 49 after a Trade line, seq 149 after an All line).
pub const NOTICE_HEARD_BY_NOBODY_EXPLORABLE: [u16; 1] = [0x087C];
/// The throttle's refusal, sent instead of the echo: string id `#1902` and a three-word key whose
/// first two words carry `WORD_BIT_MORE` (`throttle.jsonl` seq 160, 196, 221, 247 - the same four
/// words every time). What the key selects is not known; it is sent as recorded.
pub const THROTTLE_REFUSAL: [u16; 4] = [0x086E, 0xBC62, 0xA705, 0x385C];

/// `0x0106` (header 262, unnamed in every source; `Tables.rs` row `[Dword]`): retail's whole answer
/// to a slash command it does not know (`commands-and-emote.jsonl` seq 326 `/nonsense` -> seq 327).
pub const UNKNOWN_COMMAND_ANSWER: u16 = 0x0106;
/// The one value `0x0106` was recorded with: `0601000004000000` at `commands-and-emote.jsonl` seq 327.
pub const UNKNOWN_COMMAND_VALUE: u32 = 4;

/// The numeric-parameter mark an emote line carries before the emoting player's id: `0x010D`
/// (`GmText.c:28-30`, `GmText_IsParamNumeric`; `commands-and-emote.jsonl` seq 804 and 1482,
/// `Rurik/studies/chat/FINDINGS.md:264`).
pub const EMOTE_PLAYER_PARAMETER: u16 = 0x010D;

/// `0x009F` property 8, `AG_ATTR_FREEZE_PLAYER` (`research/Headquarter/code/client/agent.c:6`;
/// entice's `AgentProperty.FreezePlayer`, `gw-interface/GuildWarsInterface/Declarations/AgentProperty.cs`):
/// set to 1 while the emote plays (`commands-and-emote.jsonl` seq 807, 1485) and to 0 when it ends
/// (seq 1336, 1545).
pub const PROPERTY_FREEZE_PLAYER: u32 = 8;
/// `0x009F` property `0x16`, entice's `AgentProperty.Animation` (index 22 of `AgentProperty.cs`): a
/// one-shot animation - the `/bow` at `commands-and-emote.jsonl` seq 1484.
pub const PROPERTY_ANIMATION: u32 = 0x16;
/// `0x009F` property `0x1C`, entice's `AgentProperty.AnimationLooped` (index 28 of `AgentProperty.cs`): an
/// animation that repeats until it is ended - the `/dance` at `commands-and-emote.jsonl` seq 806.
pub const PROPERTY_ANIMATION_LOOPED: u32 = 0x1C;

/// A number as the coded string writes it: base-`0x7F00` digits, most significant first, each biased
/// by `WORD_VALUE_BASE` (`0x100`), every digit but the last carrying `WORD_BIT_MORE` (`0x8000`).
///
/// Ported from `research/Rurik/toolkit/clientscan/codedstr.py:48-65` (`encode_id`), whose constants are
/// `GmText.c:8-9`'s. Player 52 is `0x0134` (`commands-and-emote.jsonl` seq 804), player 1 `0x0101`
/// (`Rurik/studies/chat/FINDINGS.md:264`), string 1687 `0x0797` (seq 1482).
pub fn coded_number(value: u32) -> Vec<u16> {
    const BASE: u32 = 0x7F00;
    const BIAS: u16 = 0x0100;
    const MORE: u16 = 0x8000;
    let mut digits = Vec::new();
    let mut rest = value;
    loop {
        digits.push((rest % BASE) as u16);
        rest /= BASE;
        if rest == 0 {
            break;
        }
    }
    digits.reverse();
    let last = digits.len() - 1;
    digits
        .iter()
        .enumerate()
        .map(|(index, digit)| (digit + BIAS) | if index < last { MORE } else { 0 })
        .collect()
}

/// A line the server composes on `Channel_Advisory` about `player`: the body, then `0x005E [player, 13]`
/// (`throttle.jsonl` seq 41-42 and 160-161).
pub fn advisory_frames(body: &[u16], player: u16) -> Vec<Vec<u8>> {
    let mut frames: Vec<Vec<u8>> = fragments(body).into_iter().map(chat_message_core).collect();
    frames.push(chat_message_server(player, CHANNEL_ADVISORY));
    frames
}

/// An emote's chat line: the emote's string id, `0x010D`, the player's id as a coded number, then
/// `0x005E [player, 6]` (`commands-and-emote.jsonl` seq 804-805 for `/dance`, 1482-1483 for `/bow`).
pub fn emote_line_frames(text_id: u32, player: u16) -> Vec<Vec<u8>> {
    let mut body = coded_number(text_id);
    body.push(EMOTE_PLAYER_PARAMETER);
    body.extend(coded_number(u32::from(player)));
    let mut frames: Vec<Vec<u8>> = fragments(&body).into_iter().map(chat_message_core).collect();
    frames.push(chat_message_server(player, CHANNEL_EMOTE));
    frames
}

/// `0x0106 [value]`: header and one dword, six bytes on the wire (`Tables.rs` row 262).
pub fn unknown_command_answer(value: u32) -> Vec<u8> {
    frame(UNKNOWN_COMMAND_ANSWER, &value.to_le_bytes())
}

/// A frame: the `u16` header and then the body.
fn frame(header: u16, body: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(2 + body.len());
    out.extend_from_slice(&header.to_le_bytes());
    out.extend_from_slice(body);
    out
}

/// A `u16` count followed by that many UTF-16 code units, which is the wire's `String16`.
fn units_field(units: &[u16]) -> Vec<u8> {
    let mut out = Vec::with_capacity(2 + units.len() * 2);
    out.extend_from_slice(&(units.len() as u16).to_le_bytes());
    for unit in units {
        out.extend_from_slice(&unit.to_le_bytes());
    }
    out
}

/// The coded-string body of one All-chat line: wrapper, literal mark, the text, the terminator.
///
/// The text is the line **without** the sigil the player typed - the confirmed render's body carries
/// `hello`, not `!hello` (`studies/chat/FINDINGS.md:263`). Characters outside the Basic Multilingual
/// Plane arrive as two UTF-16 units, which the field carries as any other pair.
pub fn all_chat_body(text: &str) -> Vec<u16> {
    let mut body = Vec::with_capacity(text.encode_utf16().count() + 3);
    body.push(ALL_BODY_WRAPPER);
    body.push(LITERAL_MARK);
    body.extend(text.encode_utf16());
    body.push(LITERAL_END);
    body
}

/// The body split into fragments of at most [`CHAT_MESSAGE_FRAGMENT_UNITS`], in order.
///
/// Joining the fragments reproduces the body exactly, which is the property the corpus's own splits
/// have and what the test below asserts rather than trusting the slicing.
pub fn fragments(body: &[u16]) -> Vec<&[u16]> {
    body.chunks(CHAT_MESSAGE_FRAGMENT_UNITS).collect()
}

/// `0x005D`: one fragment of a coded body.
pub fn chat_message_core(units: &[u16]) -> Vec<u8> {
    debug_assert!(
        units.len() <= CHAT_MESSAGE_CORE_UNITS,
        "a fragment is at most the field's capacity"
    );
    frame(CHAT_MESSAGE_CORE, &units_field(units))
}

/// Every `0x005D` frame for one All-chat line, in order: the body, wrapped and split.
pub fn all_chat_frames(text: &str) -> Vec<Vec<u8>> {
    let body = all_chat_body(text);
    fragments(&body)
        .into_iter()
        .map(chat_message_core)
        .collect()
}

/// `0x0061`: who is speaking, and on which channel - `[sender player id, channel]`, five bytes.
///
/// `studies/chat/FINDINGS.md:42`, and the confirmed bytes `6100 0100 03` for player 1 on channel 3.
/// The id is the **per-instance player id** the sender is known by, which the client resolves through its
/// own player table (`:78-80`), not an agent id.
pub fn chat_message_local(player: u16, channel: u8) -> Vec<u8> {
    let mut body = Vec::with_capacity(3);
    body.extend_from_slice(&player.to_le_bytes());
    body.push(channel);
    frame(CHAT_MESSAGE_LOCAL, &body)
}

/// `0x005E`: the server itself speaking - `[subject player id, channel]`, five bytes.
///
/// `studies/chat/FINDINGS.md:39`, and the confirmed bytes `5e00 0100 06`. The word is **the player the
/// line is about** (125 of 133 sightings are the operator's own id, 7 are 0 for a district-wide
/// announcement, 1 is another player), and no name renders in this tag: `overrides.json:3073`, "sender is
/// the system".
pub fn chat_message_server(player: u16, channel: u8) -> Vec<u8> {
    let mut body = Vec::with_capacity(3);
    body.extend_from_slice(&player.to_le_bytes());
    body.push(channel);
    frame(CHAT_MESSAGE_SERVER, &body)
}

/// `GAME_SMSG_CHAT_MESSAGE_NPC` (`0x005F`; `Tables.rs:305`): an NPC speaking the `0x005D` before it.
pub const CHAT_MESSAGE_NPC: u16 = 0x005F;

/// `0x005F`: `[agent, channel, name]` - the NPC that speaks the line its `0x005D` carried, the channel
/// as a dword and the speaker's coded name as a `String16` (`recordings/client/feature/isle/
/// master-of-damage.jsonl` seq 104: `[92, 11, 0x8101 0x07C9 0xB3FA 0x9C14 0x5D72]`).
pub fn chat_message_npc(agent: u32, channel: u32, name: &[u16]) -> Vec<u8> {
    let mut body = Vec::with_capacity(8 + 2 + name.len() * 2);
    body.extend_from_slice(&agent.to_le_bytes());
    body.extend_from_slice(&channel.to_le_bytes());
    body.extend_from_slice(&units_field(name));
    frame(CHAT_MESSAGE_NPC, &body)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The confirmed render's own bytes, unit for unit: `5d00 0800 0108 0107 h e l l o 0001`
    /// (`Rurik/studies/chat/FINDINGS.md:263`).
    #[test]
    fn the_confirmed_all_chat_body_is_the_wrapper_a_mark_the_text_and_a_terminator() {
        let body = all_chat_body("hello");
        assert_eq!(
            body,
            vec![0x0108, 0x0107, 0x0068, 0x0065, 0x006C, 0x006C, 0x006F, 0x0001]
        );
        assert_eq!(body.len(), 8, "the eight units the render carried");

        let frame = chat_message_core(&body);
        assert_eq!(
            frame,
            vec![
                0x5D, 0x00, // header
                0x08, 0x00, // eight units
                0x08, 0x01, 0x07, 0x01, // wrapper, literal mark
                0x68, 0x00, 0x65, 0x00, 0x6C, 0x00, 0x6C, 0x00, 0x6F, 0x00, // hello
                0x01, 0x00, // terminator
            ]
        );
    }

    /// A body longer than one fragment is split, and the fragments rejoin to the body.
    #[test]
    fn a_long_body_is_fragmented_at_121_units_and_rejoins() {
        let text = "x".repeat(300);
        let body = all_chat_body(&text);
        let pieces = fragments(&body);
        assert!(pieces.len() > 1, "300 units do not fit one fragment");
        for piece in &pieces {
            assert!(piece.len() <= CHAT_MESSAGE_FRAGMENT_UNITS);
        }
        assert_eq!(pieces[0].len(), CHAT_MESSAGE_FRAGMENT_UNITS);
        assert_eq!(pieces.concat(), body);
        assert_eq!(all_chat_frames(&text).len(), pieces.len());
    }

    /// The declared capacity is 122 and the split is 121: a body of exactly 121 units is one frame, and
    /// one of 122 is two.
    #[test]
    fn the_split_is_one_less_than_the_field_capacity() {
        // 3 marks + text + ... : a body of exactly the fragment size.
        let text = "y".repeat(CHAT_MESSAGE_FRAGMENT_UNITS - 3);
        assert_eq!(all_chat_body(&text).len(), CHAT_MESSAGE_FRAGMENT_UNITS);
        assert_eq!(fragments(&all_chat_body(&text)).len(), 1);

        let text = "y".repeat(CHAT_MESSAGE_FRAGMENT_UNITS - 2);
        assert_eq!(all_chat_body(&text).len(), CHAT_MESSAGE_FRAGMENT_UNITS + 1);
        assert_eq!(fragments(&all_chat_body(&text)).len(), 2);
    }

    /// `6100 0100 03`: player 1, channel 3, five bytes - the confirmed pair for the `!hello` render
    /// (`Rurik/studies/chat/FINDINGS.md:263`).
    #[test]
    fn a_local_line_is_the_player_and_the_channel_in_five_bytes() {
        assert_eq!(
            chat_message_local(1, CHANNEL_ALL),
            vec![0x61, 0x00, 0x01, 0x00, 0x03]
        );
        assert_eq!(chat_message_local(1, CHANNEL_ALL).len(), 5);
        assert_eq!(
            chat_message_local(1, CHANNEL_GROUP),
            vec![0x61, 0x00, 0x01, 0x00, 0x0B]
        );
    }

    /// `5e00 0100 06`: player 1, channel 6, five bytes - the `/bow` reply
    /// (`Rurik/studies/chat/FINDINGS.md:264`).
    #[test]
    fn the_server_speaks_the_player_and_the_channel_in_five_bytes() {
        assert_eq!(
            chat_message_server(1, CHANNEL_EMOTE),
            vec![0x5E, 0x00, 0x01, 0x00, 0x06]
        );
        assert_eq!(chat_message_server(1, CHANNEL_EMOTE).len(), 5);
        assert_eq!(
            chat_message_server(1, CHANNEL_GLOBAL),
            vec![0x5E, 0x00, 0x01, 0x00, 0x0A]
        );
    }

    /// The channel numbers are the client's own (`GmChat.h:3-20`), corroborated by GWCA's enum and
    /// measured from line content before either was consulted (`studies/chat/FINDINGS.md:145-158`).
    #[test]
    fn the_channels_are_the_clients_own_numbers() {
        assert_eq!(CHANNEL_ALL, 3);
        assert_eq!(CHANNEL_EMOTE, 6);
        assert_eq!(CHANNEL_WARNING, 7);
        assert_eq!(CHANNEL_GLOBAL, 10);
        assert_eq!(CHANNEL_GROUP, 11);
        assert_eq!(CHANNEL_TRADE, 12);
    }
}

/// The 2026-12-02 retail chat recordings, read back to the wire so a built frame can be compared with
/// the recorded one field by field.
///
/// The files are the **struct** layer (`docs/port/02-wire.md`, "Three kinds of capture"): every field
/// is widened to four bytes, and `0x005D`'s body is a 122-unit buffer that ends at the first `0x0000`
/// (`docs/evidence/recordings-2026-12-02/chat.md`, "How the records are read"). These helpers undo
/// exactly that, by the field types of `Tables.rs`.
#[cfg(test)]
pub(crate) mod recorded {
    pub const CHANNELS_OUTPOST: &str =
        include_str!("../../../../recordings/client/feature/chat/channels-outpost.jsonl");
    pub const COMMANDS_AND_EMOTE: &str =
        include_str!("../../../../recordings/client/feature/chat/commands-and-emote.jsonl");
    pub const THROTTLE: &str =
        include_str!("../../../../recordings/client/feature/chat/throttle.jsonl");
    pub const TRADE_EXPLORABLE: &str =
        include_str!("../../../../recordings/client/feature/chat/trade-explorable.jsonl");

    /// The record with this `seq`.
    pub fn record(file: &str, seq: u64) -> serde_json::Value {
        file.lines()
            .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
            .find(|record| record["seq"].as_u64() == Some(seq))
            .unwrap_or_else(|| panic!("no record with seq {seq}"))
    }

    /// The record's struct bytes.
    pub fn data(file: &str, seq: u64) -> Vec<u8> {
        let record = record(file, seq);
        let hex = record["data"].as_str().expect("a record with data");
        (0..hex.len())
            .step_by(2)
            .map(|at| u8::from_str_radix(&hex[at..at + 2], 16).expect("hex"))
            .collect()
    }

    /// The record's client tick.
    pub fn tick(file: &str, seq: u64) -> u64 {
        record(file, seq)["tick"].as_u64().expect("a tick")
    }

    fn dword(bytes: &[u8], at: usize) -> u32 {
        u32::from_le_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]])
    }

    /// The header the record carries, as the wire's `u16`.
    pub fn header(file: &str, seq: u64) -> u16 {
        dword(&data(file, seq), 0) as u16
    }

    /// A recorded `0x005D` as the wire carries it: `u16` header, `u16` count, the units before the first
    /// `0x0000`.
    pub fn core_wire(file: &str, seq: u64) -> Vec<u8> {
        let bytes = data(file, seq);
        assert_eq!(dword(&bytes, 0), 0x005D, "seq {seq} is a 0x005D");
        let units: Vec<u16> = bytes[4..]
            .chunks(2)
            .map(|pair| u16::from_le_bytes([pair[0], pair[1]]))
            .take_while(|unit| *unit != 0)
            .collect();
        let mut wire = vec![0x5D, 0x00];
        wire.extend_from_slice(&(units.len() as u16).to_le_bytes());
        for unit in units {
            wire.extend_from_slice(&unit.to_le_bytes());
        }
        wire
    }

    /// A recorded `0x005E` or `0x0061` as the wire carries it: `u16` header, `u16` player, `u8` channel.
    pub fn tag_wire(file: &str, seq: u64) -> Vec<u8> {
        let bytes = data(file, seq);
        let mut wire = (dword(&bytes, 0) as u16).to_le_bytes().to_vec();
        wire.extend_from_slice(&(dword(&bytes, 4) as u16).to_le_bytes());
        wire.push(dword(&bytes, 8) as u8);
        wire
    }

    /// A recorded message whose fields are all dwords after the header (`0x009F`, `0x0106`).
    pub fn dwords_wire(file: &str, seq: u64) -> Vec<u8> {
        let bytes = data(file, seq);
        let mut wire = (dword(&bytes, 0) as u16).to_le_bytes().to_vec();
        wire.extend_from_slice(&bytes[4..]);
        wire
    }
}

/// The frames this file builds, against the 2026-12-02 retail recordings, record by record.
#[cfg(test)]
mod recorded_tests {
    use super::recorded::*;
    use super::*;

    /// The outpost notice after a Team line (`channels-outpost.jsonl` seq 1139-1140, player 36) and
    /// after an All line alone in an outpost (`throttle.jsonl` seq 41-42, player 1).
    #[test]
    fn the_outpost_notice_is_the_recorded_pair() {
        let frames = advisory_frames(&NOTICE_HEARD_BY_NOBODY_OUTPOST, 36);
        assert_eq!(frames[0], core_wire(CHANNELS_OUTPOST, 1139));
        assert_eq!(frames[1], tag_wire(CHANNELS_OUTPOST, 1140));
        assert_eq!(frames.len(), 2);
        let frames = advisory_frames(&NOTICE_HEARD_BY_NOBODY_OUTPOST, 1);
        assert_eq!(frames, vec![core_wire(THROTTLE, 41), tag_wire(THROTTLE, 42)]);
    }

    /// The explorable notice after a Trade and an All line (`trade-explorable.jsonl` seq 49-50, 149-150).
    #[test]
    fn the_explorable_notice_is_the_recorded_pair() {
        let frames = advisory_frames(&NOTICE_HEARD_BY_NOBODY_EXPLORABLE, 1);
        assert_eq!(frames, vec![core_wire(TRADE_EXPLORABLE, 49), tag_wire(TRADE_EXPLORABLE, 50)]);
        assert_eq!(frames, vec![core_wire(TRADE_EXPLORABLE, 149), tag_wire(TRADE_EXPLORABLE, 150)]);
    }

    /// The echo of a Trade line in an explorable: the same body framing and channel 12
    /// (`trade-explorable.jsonl` seq 47-48).
    #[test]
    fn a_trade_line_in_an_explorable_is_echoed_as_recorded() {
        let mut frames = all_chat_frames("hello");
        frames.push(chat_message_local(1, CHANNEL_TRADE));
        assert_eq!(frames, vec![core_wire(TRADE_EXPLORABLE, 47), tag_wire(TRADE_EXPLORABLE, 48)]);
    }

    /// The throttle's refusal, the same four times (`throttle.jsonl` seq 160-161, 196-197, 221-222,
    /// 247-248).
    #[test]
    fn the_throttle_refusal_is_the_recorded_pair() {
        let frames = advisory_frames(&THROTTLE_REFUSAL, 1);
        for (core, tag) in [(160, 161), (196, 197), (221, 222), (247, 248)] {
            assert_eq!(frames, vec![core_wire(THROTTLE, core), tag_wire(THROTTLE, tag)]);
        }
    }

    /// `/nonsense` is answered by `0x0106 [4]` alone (`commands-and-emote.jsonl` seq 327).
    #[test]
    fn an_unknown_command_is_answered_as_recorded() {
        assert_eq!(
            unknown_command_answer(UNKNOWN_COMMAND_VALUE),
            dwords_wire(COMMANDS_AND_EMOTE, 327)
        );
        assert_eq!(unknown_command_answer(UNKNOWN_COMMAND_VALUE).len(), 6);
    }

    /// The emote lines of `/dance` (`#1693`) and `/bow` (`#1687`) for player 52
    /// (`commands-and-emote.jsonl` seq 804-805, 1482-1483), and Rurik's `/bow` for player 1
    /// (`Rurik/studies/chat/FINDINGS.md:264`: `0797 010D 0101`).
    #[test]
    fn an_emote_line_is_the_recorded_pair() {
        assert_eq!(
            emote_line_frames(1693, 52),
            vec![core_wire(COMMANDS_AND_EMOTE, 804), tag_wire(COMMANDS_AND_EMOTE, 805)]
        );
        assert_eq!(
            emote_line_frames(1687, 52),
            vec![core_wire(COMMANDS_AND_EMOTE, 1482), tag_wire(COMMANDS_AND_EMOTE, 1483)]
        );
        assert_eq!(
            emote_line_frames(1687, 1)[0],
            vec![0x5D, 0x00, 0x03, 0x00, 0x97, 0x07, 0x0D, 0x01, 0x01, 0x01]
        );
    }

    /// A number past one digit carries `WORD_BIT_MORE` on all but its last word
    /// (`Rurik/toolkit/clientscan/codedstr.py:48-65`).
    #[test]
    fn a_coded_number_is_a_biased_base_7f00_varint() {
        assert_eq!(coded_number(0), vec![0x0100]);
        assert_eq!(coded_number(52), vec![0x0134]);
        assert_eq!(coded_number(1915), vec![0x087B]);
        assert_eq!(coded_number(0x7F00), vec![0x8101, 0x0100]);
    }
}

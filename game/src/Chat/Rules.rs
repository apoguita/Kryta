//! What a world decides about a spoken line besides its text: how many lines a player may say before
//! retail's throttle refuses one, which emotes a slash command performs, and which Advisory notice
//! follows a line. The numbers and the emote rows are the world pack's `chat.json`, read once at
//! start-up (`AGENTS.md` rule 7); the frames are `server/packets/chat_packets`.
//!
//! Every behaviour here is the retail recordings of 2026-12-02
//! (`docs/evidence/recordings-2026-12-02/chat.md`, `recordings/client/feature/chat/*.jsonl`).

use std::collections::VecDeque;
use std::time::{Duration, Instant};

use serde_json::{Map, Value};

use crate::server::packets::chat_packets;

/// The file a world pack states its chat rules in.
pub const CHAT_FILE: &str = "chat.json";

/// The throttle: at most `lines` accepted lines on the counted channels inside any `window`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Throttle {
    /// The channels whose lines are counted and refused (`0x0061`'s channel numbers).
    pub channels: Vec<u8>,
    /// How many lines a window accepts; the next one is refused.
    pub lines: usize,
    /// How long an accepted line counts.
    pub window: Duration,
}

/// One emote a slash command performs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Emote {
    /// What the player types after the `/`.
    pub command: String,
    /// The client's string id of the emote's chat line.
    pub text_id: u32,
    /// The animation value `0x009F` carries.
    pub animation: u32,
    /// Whether the animation repeats until the player moves (`0x009F` property `0x1C`) or plays once
    /// (property `0x16`).
    pub looped: bool,
    /// When the emote's hold on the player (property 8) ends by itself, when it does.
    pub ends_after: Option<Duration>,
}

/// A world's chat rules: the pack's `chat.json`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChatRules {
    /// The throttle.
    pub throttle: Throttle,
    /// The emotes, by command.
    pub emotes: Vec<Emote>,
}

fn object<'a>(value: &'a Value, at: &str, known: &[&str]) -> Result<&'a Map<String, Value>, String> {
    let map = value
        .as_object()
        .ok_or_else(|| format!("{at} is not an object"))?;
    for key in map.keys() {
        if !known.contains(&key.as_str()) {
            return Err(format!("{at} has a field it does not know: {key}"));
        }
    }
    for key in known {
        if !map.contains_key(*key) {
            return Err(format!("{at} lacks the field {key}"));
        }
    }
    Ok(map)
}

fn whole(map: &Map<String, Value>, at: &str, key: &str) -> Result<u32, String> {
    map[key]
        .as_u64()
        .and_then(|number| u32::try_from(number).ok())
        .ok_or_else(|| format!("{at}.{key} is not a whole number"))
}

impl ChatRules {
    /// Read a pack's chat rules from the text of `chat.json`; a missing field, one it does not know,
    /// or a value out of range is an error (`AGENTS.md` rule 7).
    pub fn from_json(text: &str) -> Result<Self, String> {
        let file: Value =
            serde_json::from_str(text).map_err(|error| format!("{CHAT_FILE}: {error}"))?;
        let top = object(&file, CHAT_FILE, &["note", "information", "throttle", "emotes"])?;
        let throttle = object(
            &top["throttle"],
            "throttle",
            &["channels", "lines", "window_ms"],
        )?;
        let mut channels = Vec::new();
        for (index, channel) in throttle["channels"]
            .as_array()
            .ok_or("throttle.channels is not a list")?
            .iter()
            .enumerate()
        {
            channels.push(match channel.as_str() {
                Some("all") => chat_packets::CHANNEL_ALL,
                Some("team") => chat_packets::CHANNEL_GROUP,
                Some("trade") => chat_packets::CHANNEL_TRADE,
                _ => {
                    return Err(format!(
                        "throttle.channels[{index}] is not one of \"all\", \"team\", \"trade\""
                    ));
                }
            });
        }
        let lines = whole(throttle, "throttle", "lines")?;
        if lines == 0 {
            return Err("throttle.lines must be above zero".to_owned());
        }
        let window_ms = whole(throttle, "throttle", "window_ms")?;

        let mut emotes: Vec<Emote> = Vec::new();
        for (index, row) in top["emotes"]
            .as_array()
            .ok_or("emotes is not a list")?
            .iter()
            .enumerate()
        {
            let at = format!("emotes[{index}]");
            let row = object(
                row,
                &at,
                &["command", "text_id", "animation", "looped", "ends_after_ms"],
            )?;
            let command = row["command"]
                .as_str()
                .filter(|command| !command.is_empty() && !command.contains(char::is_whitespace))
                .ok_or_else(|| format!("{at}.command is not one word"))?
                .to_lowercase();
            if emotes.iter().any(|emote| emote.command == command) {
                return Err(format!("{at}.command {command:?} is stated twice"));
            }
            let looped = row["looped"]
                .as_bool()
                .ok_or_else(|| format!("{at}.looped is not true or false"))?;
            let ends_after = match &row["ends_after_ms"] {
                Value::Null => None,
                _ => Some(Duration::from_millis(u64::from(whole(row, &at, "ends_after_ms")?))),
            };
            emotes.push(Emote {
                command,
                text_id: whole(row, &at, "text_id")?,
                animation: whole(row, &at, "animation")?,
                looped,
                ends_after,
            });
        }
        Ok(Self {
            throttle: Throttle {
                channels,
                lines: lines as usize,
                window: Duration::from_millis(u64::from(window_ms)),
            },
            emotes,
        })
    }

    /// The emote a typed command performs, by its name, case aside.
    pub fn emote(&self, command: &str) -> Option<&Emote> {
        let command = command.trim().to_lowercase();
        self.emotes.iter().find(|emote| emote.command == command)
    }
}

/// What one connection's speaker carries between lines: the lines the throttle still counts, and the
/// emote that holds the player, when one does.
#[derive(Debug, Default)]
pub struct Speaker {
    accepted: VecDeque<Instant>,
    emote: Option<Holding>,
}

/// An emote holding its player: the agent property 8 is 1 until it is ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Holding {
    /// The agent the emote set property 8 on.
    pub agent: u32,
    /// When it ends by itself, when it does.
    pub ends_at: Option<Instant>,
}

impl Speaker {
    /// Whether a line on `channel` arriving at `now` is spoken, counting it when it is.
    ///
    /// The rule this counts by: a line is refused when `lines` accepted lines already fall inside the
    /// window before it; a refused line is not counted. `throttle.jsonl` holds the decision for nine
    /// lines and this rule reproduces all nine (the test below); the window itself is bounded by that
    /// recording, not known (`chat.json`'s `information`).
    pub fn admit(&mut self, throttle: &Throttle, channel: u8, now: Instant) -> bool {
        if !throttle.channels.contains(&channel) {
            return true;
        }
        while let Some(first) = self.accepted.front() {
            if now.duration_since(*first) >= throttle.window {
                self.accepted.pop_front();
            } else {
                break;
            }
        }
        if self.accepted.len() >= throttle.lines {
            return false;
        }
        self.accepted.push_back(now);
        true
    }

    /// Record an emote that now holds the player.
    pub fn hold(&mut self, holding: Holding) {
        self.emote = Some(holding);
    }

    /// End the emote that holds the player, whatever ends it: the agent whose property 8 goes back to 0.
    pub fn release(&mut self) -> Option<u32> {
        self.emote.take().map(|holding| holding.agent)
    }

    /// End the emote whose own time is up at `now`: the agent whose property 8 goes back to 0.
    pub fn release_due(&mut self, now: Instant) -> Option<u32> {
        match self.emote {
            Some(Holding {
                ends_at: Some(at), ..
            }) if at <= now => self.release(),
            _ => None,
        }
    }
}

/// The Advisory notice that follows a line retail echoed, in the situations the recordings show it:
///
/// - in an **outpost**, a line no other player hears gets `#1915`: an All line with nobody else in the
///   outpost (`throttle.jsonl` seq 41-42) and a Team line, whose party is the speaker alone
///   (`channels-outpost.jsonl` seq 1139-1140, other players present); an All or Trade line with other
///   players present gets none (`channels-outpost.jsonl` seq 370-371, 716-717);
/// - in an **explorable** with nobody else in it, an All or a Trade line gets `#1916`
///   (`trade-explorable.jsonl` seq 49-50, 149-150).
///
/// Anything else - a Team line in an explorable, any line in an explorable with others in it, a map of
/// another kind - was not recorded, and gets nothing.
///
/// `alone` is whether no other player is in the copy. This tree has no parties (`game/src/Parties/` is
/// not ported), so every player's party is itself and a Team line reaches no party member.
pub fn notice_after(map_kind: Option<u8>, channel: u8, alone: bool) -> Option<&'static [u16]> {
    use crate::world::map_kind::{EXPLORABLE, OUTPOST};
    match map_kind {
        Some(OUTPOST) if channel == chat_packets::CHANNEL_GROUP || alone => {
            Some(&chat_packets::NOTICE_HEARD_BY_NOBODY_OUTPOST)
        }
        Some(EXPLORABLE)
            if alone
                && (channel == chat_packets::CHANNEL_ALL
                    || channel == chat_packets::CHANNEL_TRADE) =>
        {
            Some(&chat_packets::NOTICE_HEARD_BY_NOBODY_EXPLORABLE)
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::server::packets::chat_packets::recorded::{self, THROTTLE};
    use crate::world::map_kind;

    fn rules() -> ChatRules {
        ChatRules::from_json(include_str!("../../../config/flavors/Vanilla/World/chat.json"))
            .expect("the pack's chat.json reads")
    }

    /// The pack's file reads, and states what the recordings show: All lines counted, three accepted,
    /// and the two recorded emotes.
    #[test]
    fn the_pack_states_the_recorded_rules() {
        let rules = rules();
        assert_eq!(rules.throttle.channels, vec![chat_packets::CHANNEL_ALL]);
        assert_eq!(rules.throttle.lines, 3);
        let dance = rules.emote("dance").expect("/dance");
        assert_eq!((dance.text_id, dance.animation, dance.looped), (1693, 0x3193_9CBB, true));
        assert_eq!(dance.ends_after, None);
        let bow = rules.emote("Bow").expect("/bow");
        assert_eq!((bow.text_id, bow.animation, bow.looped), (1687, 0x3003_D184, false));
        assert_eq!(bow.ends_after, Some(Duration::from_millis(1000)));
        assert!(rules.emote("nonsense").is_none());
    }

    /// A field the reader does not know, or one it lacks, stops the load.
    #[test]
    fn a_broken_file_is_refused() {
        let good = include_str!("../../../config/flavors/Vanilla/World/chat.json");
        let mut value: Value = serde_json::from_str(good).expect("json");
        value["throttle"]["extra"] = Value::from(1);
        assert!(ChatRules::from_json(&value.to_string()).is_err());
        let mut value: Value = serde_json::from_str(good).expect("json");
        value["emotes"][0].as_object_mut().expect("row").remove("looped");
        assert!(ChatRules::from_json(&value.to_string()).is_err());
        let mut value: Value = serde_json::from_str(good).expect("json");
        value["throttle"]["channels"] = serde_json::json!(["whisper"]);
        assert!(ChatRules::from_json(&value.to_string()).is_err());
    }

    /// The nine All lines of `throttle.jsonl`, at their recorded client ticks: the first three are
    /// echoed, the 4th to 7th refused, the 8th and 9th echoed (chat.md, test 4).
    #[test]
    fn the_throttle_decides_the_nine_recorded_lines_as_retail_did() {
        let rules = rules();
        // (the line, the tag retail answered it with, whether it was echoed)
        let lines: [(u64, u64, bool); 9] = [
            (35, 40, true),
            (99, 101, true),
            (128, 130, true),
            (159, 161, false),
            (195, 197, false),
            (220, 222, false),
            (246, 248, false),
            (356, 358, true),
            (516, 518, true),
        ];
        let start = Instant::now();
        let first = recorded::tick(THROTTLE, 35);
        let mut speaker = Speaker::default();
        for (seq, tag, echoed) in lines {
            // What retail answered the line with: an echo (`0x0061`) or the refusal (`0x005E` alone).
            let answered = recorded::header(THROTTLE, tag);
            assert_eq!(answered == 0x0061, echoed, "seq {seq}: the recording's own answer");
            let now = start + Duration::from_millis(recorded::tick(THROTTLE, seq) - first);
            assert_eq!(
                speaker.admit(&rules.throttle, chat_packets::CHANNEL_ALL, now),
                echoed,
                "seq {seq}"
            );
        }
    }

    /// A channel the throttle does not count is never refused.
    #[test]
    fn an_uncounted_channel_is_never_refused() {
        let rules = rules();
        let mut speaker = Speaker::default();
        let now = Instant::now();
        for _ in 0..10 {
            assert!(speaker.admit(&rules.throttle, chat_packets::CHANNEL_TRADE, now));
        }
    }

    /// The notice in each recorded situation, and none where nothing was recorded.
    #[test]
    fn the_notice_follows_the_recorded_situations() {
        let outpost = Some(map_kind::OUTPOST);
        let explorable = Some(map_kind::EXPLORABLE);
        let (all, team, trade) = (
            chat_packets::CHANNEL_ALL,
            chat_packets::CHANNEL_GROUP,
            chat_packets::CHANNEL_TRADE,
        );
        // channels-outpost.jsonl: All and Trade with players present, nothing; Team, the notice.
        assert_eq!(notice_after(outpost, all, false), None);
        assert_eq!(notice_after(outpost, trade, false), None);
        assert_eq!(
            notice_after(outpost, team, false),
            Some(&chat_packets::NOTICE_HEARD_BY_NOBODY_OUTPOST[..])
        );
        // throttle.jsonl: All alone in an outpost.
        assert_eq!(
            notice_after(outpost, all, true),
            Some(&chat_packets::NOTICE_HEARD_BY_NOBODY_OUTPOST[..])
        );
        // trade-explorable.jsonl: Trade and All alone in an explorable.
        for channel in [trade, all] {
            assert_eq!(
                notice_after(explorable, channel, true),
                Some(&chat_packets::NOTICE_HEARD_BY_NOBODY_EXPLORABLE[..])
            );
        }
        // Not recorded: nothing.
        assert_eq!(notice_after(explorable, all, false), None);
        assert_eq!(notice_after(explorable, team, true), None);
        assert_eq!(notice_after(Some(map_kind::CREATION), all, true), None);
    }

    /// A bow ends by itself; a dance only when it is released.
    #[test]
    fn a_timed_emote_is_released_when_due() {
        let now = Instant::now();
        let mut speaker = Speaker::default();
        speaker.hold(Holding {
            agent: 0x35,
            ends_at: Some(now + Duration::from_millis(1000)),
        });
        assert_eq!(speaker.release_due(now), None);
        assert_eq!(speaker.release_due(now + Duration::from_millis(1000)), Some(0x35));
        assert_eq!(speaker.release(), None);
        speaker.hold(Holding {
            agent: 0x35,
            ends_at: None,
        });
        assert_eq!(speaker.release_due(now + Duration::from_secs(60)), None);
        assert_eq!(speaker.release(), Some(0x35));
    }
}

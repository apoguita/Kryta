//! A map's dialogues: what each of its NPC definitions says when a player talks to it - the pages,
//! the buttons under them and the choices each leads to. The reference keeps the same thing as its
//! gossip tables, read once by `ObjectMgr::LoadGossipMenu` / `LoadGossipMenuItems`
//! (`src/server/game/Globals/ObjectMgr.cpp`); here it is the map folder's `dialogues.json`, because
//! what a map's NPCs say is the map's configuration (`AGENTS.md` rule 7; the owner's "NPC data is map
//! configuration").
//!
//! This file only parses the text: the pack reads the file once at start-up (`maps::pack::Pack`)
//! after the folder's `agents.json`, and the world hands the parsed value to a connection that talks.
//! A missing or unknown field stops the load. What is sent, and when, is `game/src/Agents/GossipDef.rs`.
//!
//! The pages are retail's, string ids and all (`recordings/client/feature/isle/
//! master-of-combat-dialogue.jsonl`, read in `docs/evidence/recordings-2026-12-02/
//! isle-arrival-dialogue-gadgets.md` B): a body is one string id per page, never text split over
//! several `0x0080` (aeratemark's port sends text, `research/Kryta-aeratemark/game/src/Server/Packets/
//! DialogPackets.rs:43-58`; the recording wins).

use serde_json::{Map, Value};

use crate::maps::population::{Kind, Population};

/// The name of the file in a map's folder that holds its dialogues.
pub const DIALOGUES_FILE: &str = "dialogues.json";

/// The units one `0x0080` body may carry: its declared 122 minus the terminator
/// (`research/Kryta-aeratemark/game/src/Server/Packets/DialogPackets.rs:12-15`, `DIALOG_BODY_UNITS`).
pub const BODY_UNITS: usize = 121;
/// The units a button's label may carry: `0x007E`'s string field
/// (`research/Kryta-aeratemark/game/src/Server/Packets/DialogPackets.rs:16`, `DIALOG_LABEL_UNITS`).
pub const LABEL_UNITS: usize = 128;
/// The units each of `0x007A`'s three strings may carry: its declared 8
/// (`game/src/Server/Protocol/Tables.rs`, the `0x007A` row).
pub const NOTICE_UNITS: usize = 8;

/// One `0x007E` button.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Button {
    /// The icon.
    pub icon: u8,
    /// The label's units.
    pub label: Vec<u16>,
    /// The id the client sends back when it is chosen.
    pub choice: u32,
    /// The skill field.
    pub skill: u32,
}

/// One `0x007A`, raw: no source names its fields.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Notice {
    /// The first dword.
    pub dword: u32,
    /// The three strings' units.
    pub strings: [Vec<u16>; 3],
    /// The five dwords after them.
    pub dwords: [u32; 5],
}

/// One page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Page {
    /// The choice that opens it; 0 is the first page.
    pub choice: u32,
    /// The `0x007A` sent before its body.
    pub notices: Vec<Notice>,
    /// The body's units.
    pub body: Vec<u16>,
    /// The buttons, in order.
    pub buttons: Vec<Button>,
    /// The choices its body text offers with no button.
    pub links: Vec<u32>,
}

impl Page {
    /// Whether the page offers `choice`: one of its buttons carries it, or its body links to it.
    pub fn offers(&self, choice: u32) -> bool {
        self.links.contains(&choice) || self.buttons.iter().any(|button| button.choice == choice)
    }
}

/// One NPC definition's dialogue.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dialogue {
    /// The NPC definition it belongs to.
    pub definition: u32,
    /// The choices that close it with nothing sent.
    pub closing: Vec<u32>,
    /// The pages.
    pub pages: Vec<Page>,
}

impl Dialogue {
    /// The page a choice opens.
    pub fn page(&self, choice: u32) -> Option<&Page> {
        self.pages.iter().find(|page| page.choice == choice)
    }
}

/// A map's dialogues, as its file states them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dialogues {
    /// The map.
    pub map_id: u32,
    /// The time between two steps of a page after its body.
    pub spacing_ms: u32,
    /// The dialogues, one per definition.
    pub dialogues: Vec<Dialogue>,
}

impl Dialogues {
    /// The dialogue of a definition.
    pub fn of(&self, definition: u32) -> Option<&Dialogue> {
        self.dialogues
            .iter()
            .find(|dialogue| dialogue.definition == definition)
    }

    /// Read a map's dialogues from the text of its `dialogues.json`, against the map's population:
    /// a definition the population does not state is an error, as is a dialogue with no first page
    /// or a choice a page offers that has no page and is not closing.
    pub fn from_json(
        text: &str,
        map_id: u32,
        population: Option<&Population>,
    ) -> Result<Self, String> {
        let file: Value =
            serde_json::from_str(text).map_err(|error| format!("{DIALOGUES_FILE}: {error}"))?;
        let top = Fields::new(
            &file,
            DIALOGUES_FILE,
            &["note", "information", "map_id", "spacing_ms", "dialogues"],
        )?;
        let stated = top.u32("map_id")?;
        if stated != map_id {
            return Err(format!(
                "{DIALOGUES_FILE} states map_id {stated} in the folder of map {map_id}"
            ));
        }
        let mut dialogues: Vec<Dialogue> = Vec::new();
        for (index, row) in top.list("dialogues")?.iter().enumerate() {
            let at = format!("dialogues[{index}]");
            let row = Fields::new(row, &at, &["definition", "what", "closing", "pages"])?;
            row.text("what")?;
            let definition = row.u32("definition")?;
            let living = population.is_some_and(|population| {
                population.definition(definition).is_some()
                    && population.agents.iter().any(|entry| {
                        matches!(entry.kind, Kind::Living { definition: stated, .. } if stated == definition)
                    })
            });
            if !living {
                return Err(format!(
                    "{at}: definition {definition} is no living agent's in this map's agents.json"
                ));
            }
            if dialogues.iter().any(|known| known.definition == definition) {
                return Err(format!("{at}: definition {definition} is stated twice"));
            }
            let closing = row.dwords("closing")?;
            let mut pages: Vec<Page> = Vec::new();
            for (number, page) in row.list("pages")?.iter().enumerate() {
                let at = format!("{at}.pages[{number}]");
                let page = Fields::new(
                    page,
                    &at,
                    &["choice", "notices", "body", "buttons", "links", "recorded"],
                )?;
                page.text("recorded")?;
                let choice = page.u32("choice")?;
                if pages.iter().any(|known| known.choice == choice) || closing.contains(&choice) {
                    return Err(format!("{at}: choice {choice} is stated twice"));
                }
                let body = page.units("body", BODY_UNITS)?;
                let mut notices = Vec::new();
                for (count, notice) in page.list("notices")?.iter().enumerate() {
                    let at = format!("{at}.notices[{count}]");
                    let notice = Fields::new(notice, &at, &["dword", "strings", "dwords"])?;
                    let strings = notice.list("strings")?;
                    if strings.len() != 3 {
                        return Err(format!("{at}.strings is not three strings"));
                    }
                    let strings = [
                        units_of(&strings[0], &at, NOTICE_UNITS)?,
                        units_of(&strings[1], &at, NOTICE_UNITS)?,
                        units_of(&strings[2], &at, NOTICE_UNITS)?,
                    ];
                    let dwords: [u32; 5] = notice
                        .dwords("dwords")?
                        .try_into()
                        .map_err(|_| format!("{at}.dwords is not five dwords"))?;
                    notices.push(Notice {
                        dword: notice.u32("dword")?,
                        strings,
                        dwords,
                    });
                }
                let mut buttons = Vec::new();
                for (count, button) in page.list("buttons")?.iter().enumerate() {
                    let at = format!("{at}.buttons[{count}]");
                    let button = Fields::new(button, &at, &["icon", "label", "choice", "skill"])?;
                    buttons.push(Button {
                        icon: u8::try_from(button.u32("icon")?)
                            .map_err(|_| format!("{at}.icon is not a byte"))?,
                        label: button.units("label", LABEL_UNITS)?,
                        choice: button.u32("choice")?,
                        skill: button.u32("skill")?,
                    });
                }
                pages.push(Page {
                    choice,
                    notices,
                    body,
                    buttons,
                    links: page.dwords("links")?,
                });
            }
            if !pages.iter().any(|page| page.choice == 0) {
                return Err(format!("{at}: no page of choice 0, the page a talk opens"));
            }
            for page in &pages {
                let offered = page
                    .buttons
                    .iter()
                    .map(|button| button.choice)
                    .chain(page.links.iter().copied());
                for choice in offered {
                    if !closing.contains(&choice)
                        && !pages.iter().any(|known| known.choice == choice)
                    {
                        return Err(format!(
                            "{at}: page {} offers choice {choice}, which has no page and is not closing",
                            page.choice
                        ));
                    }
                }
            }
            dialogues.push(Dialogue {
                definition,
                closing,
                pages,
            });
        }
        Ok(Self {
            map_id,
            spacing_ms: top.u32("spacing_ms")?,
            dialogues,
        })
    }
}

/// A list of units no longer than `capacity`.
fn units_of(value: &Value, at: &str, capacity: usize) -> Result<Vec<u16>, String> {
    let list = value
        .as_array()
        .ok_or_else(|| format!("{at}: a string is not a list of units"))?;
    let units = list
        .iter()
        .map(|unit| {
            unit.as_u64()
                .and_then(|unit| u16::try_from(unit).ok())
                .filter(|unit| *unit != 0)
                .ok_or_else(|| format!("{at}: a string holds a value that is not a unit"))
        })
        .collect::<Result<Vec<u16>, String>>()?;
    if units.is_empty() || capacity < units.len() {
        return Err(format!(
            "{at}: a string holds {} units, not 1 to {capacity}",
            units.len()
        ));
    }
    Ok(units)
}

/// An object of the file with exactly the fields named: a field it lacks or one it does not know
/// stops the load (`AGENTS.md` rule 7), the check `Population.rs` reads `agents.json` with.
struct Fields<'a> {
    map: &'a Map<String, Value>,
    at: String,
}

impl<'a> Fields<'a> {
    fn new(value: &'a Value, at: &str, known: &[&str]) -> Result<Self, String> {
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
        Ok(Self {
            map,
            at: at.to_owned(),
        })
    }

    fn u32(&self, key: &str) -> Result<u32, String> {
        self.map[key]
            .as_u64()
            .and_then(|number| u32::try_from(number).ok())
            .ok_or_else(|| format!("{}.{key} is not a 32-bit whole number", self.at))
    }

    fn text(&self, key: &str) -> Result<String, String> {
        self.map[key]
            .as_str()
            .map(str::to_owned)
            .ok_or_else(|| format!("{}.{key} is not text", self.at))
    }

    fn list(&self, key: &str) -> Result<&'a Vec<Value>, String> {
        self.map[key]
            .as_array()
            .ok_or_else(|| format!("{}.{key} is not a list", self.at))
    }

    fn dwords(&self, key: &str) -> Result<Vec<u32>, String> {
        self.list(key)?
            .iter()
            .map(|value| {
                value
                    .as_u64()
                    .and_then(|number| u32::try_from(number).ok())
                    .ok_or_else(|| format!("{}.{key} holds a value that is not a dword", self.at))
            })
            .collect()
    }

    fn units(&self, key: &str, capacity: usize) -> Result<Vec<u16>, String> {
        units_of(&self.map[key], &format!("{}.{key}", self.at), capacity)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ISLE: &str =
        include_str!("../../../config/flavors/Vanilla/World/maps/unplaced/280/agents.json");
    const DIALOGUES: &str =
        include_str!("../../../config/flavors/Vanilla/World/maps/unplaced/280/dialogues.json");

    fn isle() -> Population {
        Population::from_json(ISLE, 280).expect("the isle's population")
    }

    #[test]
    fn the_isle_holds_the_master_of_combat_s_recorded_pages() {
        let population = isle();
        let dialogues =
            Dialogues::from_json(DIALOGUES, 280, Some(&population)).expect("the isle's dialogues");
        assert_eq!(dialogues.spacing_ms, 150);
        let combat = dialogues.of(142).expect("the Master of Combat");
        let choices: Vec<u32> = combat.pages.iter().map(|page| page.choice).collect();
        assert_eq!(choices, vec![0, 31, 32, 11, 12, 21, 22]);
        let first = combat.page(0).expect("the first page");
        assert_eq!(first.buttons.len(), 4);
        assert!(
            first
                .buttons
                .iter()
                .all(|button| button.skill == 0xFFFF_FFFF)
        );
        assert!(combat.page(31).expect("31").offers(32));
        assert!(!combat.page(31).expect("31").offers(11));
        assert_eq!(combat.closing, vec![128]);
    }

    #[test]
    fn an_unknown_or_missing_field_or_an_unknown_definition_stops_the_load() {
        let population = isle();
        let unknown = DIALOGUES.replacen("\"map_id\": 280,", "\"map_id\": 280, \"extra\": 1,", 1);
        assert!(
            Dialogues::from_json(&unknown, 280, Some(&population))
                .unwrap_err()
                .contains("does not know")
        );
        let missing = DIALOGUES.replacen("\"links\": [32],", "", 1);
        assert!(
            Dialogues::from_json(&missing, 280, Some(&population))
                .unwrap_err()
                .contains("lacks")
        );
        let stranger = DIALOGUES.replacen("\"definition\": 142,", "\"definition\": 9999,", 1);
        assert!(Dialogues::from_json(&stranger, 280, Some(&population)).is_err());
        assert!(
            Dialogues::from_json(DIALOGUES, 280, None).is_err(),
            "no population, no NPC to speak"
        );
        assert!(
            Dialogues::from_json(DIALOGUES, 281, Some(&population))
                .unwrap_err()
                .contains("map_id")
        );
        let dangling = DIALOGUES.replacen("\"links\": [32],", "\"links\": [33],", 1);
        assert!(
            Dialogues::from_json(&dangling, 280, Some(&population))
                .unwrap_err()
                .contains("no page")
        );
    }
}

//! The numbers a world's items run by: the pack's `items.json`.
//!
//! Read once at start-up by the world (`World::load_items`); a missing file, a missing field or one it
//! does not know stops the program (`AGENTS.md` rule 7). Each number's source is the file's own
//! `information` block and the comment on its field here.

use serde_json::Value;

/// The pack file the item numbers are read from, inside the world pack.
pub const ITEMS_FILE: &str = "items.json";

/// Every number a world's items run by.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ItemSettings {
    /// How far from the dropper, along each axis, a dropped item is put: GWPS's own
    /// `Vec2fAdd(position, (30, 30))`, which ASURA keeps as `DROP_OFFSET`
    /// (`research/ASURA_testfork/crates/asura-world/src/item.rs:443`).
    pub drop_offset: f32,
    /// How long after a pickup the action hold it takes is released: about one second on the retail
    /// server (`recordings/client/feature/items/ground-explorable.jsonl` seq 1084 -> 1097 and
    /// 1217 -> 1232; `pickup-full-inventory.jsonl` seq 131 -> 148), and Rurik's `PICKUP_HOLD_SECONDS`
    /// ("retail 6 of 6", `research/Rurik/toolkit/authsrv/authsrv.py`, `pickup_tick`).
    pub pickup_hold_ms: u32,
}

impl ItemSettings {
    /// Read a pack's item numbers from the text of `items.json`.
    pub fn from_json(text: &str) -> Result<Self, String> {
        let file: Value =
            serde_json::from_str(text).map_err(|error| format!("{ITEMS_FILE}: {error}"))?;
        let map = file
            .as_object()
            .ok_or_else(|| format!("{ITEMS_FILE} is not an object"))?;
        let known = ["note", "information", "drop_offset", "pickup_hold_ms"];
        for key in map.keys() {
            if !known.contains(&key.as_str()) {
                return Err(format!("{ITEMS_FILE} has a field it does not know: {key}"));
            }
        }
        for key in known {
            if !map.contains_key(key) {
                return Err(format!("{ITEMS_FILE} lacks the field {key}"));
            }
        }
        let drop_offset = map["drop_offset"]
            .as_f64()
            .filter(|number| number.is_finite())
            .map(|number| number as f32)
            .ok_or_else(|| format!("{ITEMS_FILE}.drop_offset is not a number"))?;
        let pickup_hold_ms = map["pickup_hold_ms"]
            .as_u64()
            .and_then(|number| u32::try_from(number).ok())
            .ok_or_else(|| format!("{ITEMS_FILE}.pickup_hold_ms is not a whole number"))?;
        Ok(Self {
            drop_offset,
            pickup_hold_ms,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The pack's own file reads, and a field it does not know, or one it lacks, stops the read.
    #[test]
    fn the_packs_item_numbers_read_and_a_wrong_file_does_not() {
        let text = std::fs::read_to_string("../config/flavors/Vanilla/World/items.json")
            .expect("the pack's items.json");
        let settings = ItemSettings::from_json(&text).expect("it reads");
        assert_eq!(settings.drop_offset, 30.0);
        assert_eq!(settings.pickup_hold_ms, 1000);
        assert!(ItemSettings::from_json(
            r#"{"note":"","information":{},"drop_offset":30,"pickup_hold_ms":1000,"extra":1}"#
        )
        .is_err());
        assert!(ItemSettings::from_json(r#"{"note":"","information":{},"drop_offset":30}"#).is_err());
    }
}

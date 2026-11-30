//! A creation screen confirmed: the character's row, its starting items and its first unlock.
//!
//! One of the rules of play the world offers (`docs/port/26-simulation-contract.md`): a handler reads
//! the message, asks, and writes the answer. The behaviours are their sources' and each cites its
//! own; nothing here changes what a client is sent. Every operation still runs on the caller's thread
//! and talks to the database as it goes.

use common::logging::LogLevel;

use crate::world::players::Note;
use crate::world::{MapEntry, World};

/// A character a creation screen confirmed (`World::create_character`).
#[derive(Debug, Clone, Copy)]
pub struct NewCharacter<'a> {
    /// The account it is made for.
    pub account: &'a [u8; 16],
    /// Its name.
    pub name: &'a str,
    /// The packed appearance word the confirm carried.
    pub appearance: u32,
    /// The profession chosen.
    pub profession: u8,
    /// The campaign chosen.
    pub campaign: u8,
    /// The colour chosen for each equipped slot, where one was.
    pub colors: &'a [Option<u8>],
}

/// A character the world made.
#[derive(Debug, Clone, PartialEq)]
pub struct Created {
    /// The id it was given.
    pub id: [u8; 16],
    /// The outpost it starts in, when this world hosts one.
    pub outpost: Option<MapEntry>,
    /// What happened, for the log.
    pub notes: Vec<Note>,
}

impl World {
    /// A creation screen is confirmed: the character's row, its starting items with the colours
    /// chosen, and its first unlock (`GameSrv_HandleCharCreationConfirm`;
    /// `ASURA/crates/asura-world/src/creation.rs`, `handle_confirm`).
    ///
    /// The character starts in the first outpost this world hosts, which is not where it was made:
    /// the confirm writes the starting map into the row and the login's list reads it back, so a row
    /// without one is a character the client can only be sent back into the creation instance for.
    /// R12: it starts with that one map unlocked.
    ///
    /// `Ok(None)` is a name that is taken; `None` is a world with no character database.
    pub fn create_character(&self, new: NewCharacter<'_>) -> Option<Result<Option<Created>, String>> {
        let characters = self.characters()?;
        let mut notes: Vec<Note> = Vec::new();
        let mut id = [0u8; 16];
        if getrandom::getrandom(&mut id).is_err() {
            notes.push((
                LogLevel::Warn,
                "no entropy for a character id; using zero.".to_string(),
            ));
        }
        let uuid = crate::characters::uuid_text(&id);
        let outpost = self.starting_outpost().cloned();
        let start_map = outpost.as_ref().map(|map| map.id as u16).unwrap_or(0);

        // A deleted character's name is held for the account that owned it (`docs/game-rules.md`,
        // R124): to anyone else it is a name that is taken, and it is answered as one.
        let account = crate::characters::uuid_text(new.account);
        match characters.name_held_from(new.name, &account, self.settings().deleted_name_hold_days) {
            Ok(false) => {}
            Ok(true) => return Some(Ok(None)),
            Err(error) => return Some(Err(error)),
        }
        match characters.insert_creation(
            &uuid,
            &account,
            new.name,
            new.appearance,
            new.profession,
            new.campaign,
            start_map,
        ) {
            // `ON CONFLICT (name) DO NOTHING` wrote nothing: the name is taken.
            Ok(false) => return Some(Ok(None)),
            Ok(true) => {}
            Err(error) => return Some(Err(error)),
        }
        notes.push((
            LogLevel::Debug,
            format!(
                "the character '{}' was created as {uuid} (profession {}, campaign {}).",
                new.name, new.profession, new.campaign
            ),
        ));

        // The character's starting items are its own rows now: what a load draws from. The set comes
        // from the creation record list, which is a setting; the rows are state.
        let inventory = self.creation().inventory(new.campaign, new.profession);
        match characters.write_starting_items(&uuid, &inventory, self.templates()) {
            Ok(written) => {
                notes.push((
                    LogLevel::Debug,
                    format!("the character's {written} starting item row(s) are written."),
                ));
                // The colours chosen on the creation screen are the items' own from here on: the
                // retail server's first load after a creation draws them with the colour
                // (`recordings/client/feature/character_creation/creation-armor-color-20261124.jsonl`
                // seq 1314-1330). Written after the rows, so a row still finds its template by the dye
                // the set gave it.
                for item in inventory.equipped_items() {
                    let Some(color) = item
                        .slot
                        .and_then(|slot| new.colors.get(usize::from(slot)).copied())
                        .flatten()
                    else {
                        continue;
                    };
                    if let Err(error) = characters.dye_item(&uuid, item.id, u16::from(color)) {
                        notes.push((
                            LogLevel::Error,
                            format!(
                                "item {} keeps its set's colour, not the one chosen: {error}",
                                item.id
                            ),
                        ));
                    }
                }
            }
            Err(error) => notes.push((
                LogLevel::Error,
                format!("the character was created but its items are not written: {error}"),
            )),
        }

        // R12: a character starts with one map unlocked, the world's first outpost.
        if let Some(outpost) = outpost.as_ref() {
            match characters.unlock_map(&uuid, outpost.id) {
                Ok(true) => notes.push((
                    LogLevel::Debug,
                    format!(
                        "map {} ('{}') is unlocked for the new character (R12).",
                        outpost.id, outpost.name
                    ),
                )),
                Ok(false) => {}
                Err(error) => notes.push((
                    LogLevel::Error,
                    format!(
                        "the character was created but its starting map is not unlocked: {error}"
                    ),
                )),
            }
        }
        Some(Ok(Some(Created { id, outpost, notes })))
    }
}

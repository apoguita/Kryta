//! What play does to a character's own record: the map a visit unlocks, the sheet and preferences a
//! load reads, the position a reconnect resumes at, the title it displays.
//!
//! One of the rules of play the world offers (`docs/port/26-simulation-contract.md`): a handler reads
//! the message, asks, and writes the answer. The behaviours are their sources' and each cites its
//! own; nothing here changes what a client is sent. Every operation still runs on the caller's thread
//! and talks to the database as it goes.

use std::sync::{Arc, Mutex};

use super::Position;
use crate::districts::RunningCopy;
use crate::world::{MapEntry, World};

/// What arriving in a map did (`World::arrive`).
#[derive(Debug, Clone, PartialEq)]
pub struct Arrived {
    /// Whether this arrival unlocked the map (R12), or why the arrival could not be recorded.
    pub newly: Result<bool, String>,
    /// The maps the character has reached, or why they could not be read.
    pub reached: Result<Vec<u32>, String>,
}

impl Arrived {
    /// The reached maps as the client addresses them: bit `n % 32` of word `n / 32`, laid over `zeros`.
    ///
    /// "A client told it is nowhere can offer nowhere": the map it is in is on the list whether or not
    /// the read worked (`ASURA/crates/asura-world/src/player.rs:463-471`).
    pub fn words(&self, map: &MapEntry, zeros: &[u32]) -> Vec<u32> {
        let mut words = zeros.to_vec();
        let mut set = |map_id: u32| {
            if let Some(slot) = words.get_mut((map_id / 32) as usize) {
                *slot |= 1 << (map_id % 32);
            }
        };
        if let Ok(maps) = self.reached.as_ref() {
            for map_id in maps {
                set(*map_id);
            }
        }
        if !map.is_creation() || self.newly == Ok(true) {
            set(map.id);
        }
        words
    }
}

impl World {
    /// A character's own row, as a load reads it - or the sheet a load falls back to when this world
    /// has no character database (`CharacterSheet::missing`, the noun's own fallback).
    ///
    /// Reference: `Player::LoadFromDB`. The statement and the fallback are
    /// `game/src/Characters/Sheet.rs`'s and `DatabaseCharacters::sheet`'s.
    pub fn sheet(&self, character: [u8; 16]) -> crate::characters::CharacterSheet {
        match self.characters() {
            Some(characters) => {
                characters.sheet(&crate::characters::uuid_text(&character), character)
            }
            None => crate::characters::CharacterSheet::missing(character),
        }
    }

    /// The preferences a character last uploaded (`0x8045`), which a load hands back in `0x00B5`:
    /// `None` when it uploaded none, when they are empty or longer than `limit`, on the creation
    /// instance, or when this world has no character database.
    pub fn preferences(
        &self,
        character: &[u8; 16],
        map: &MapEntry,
        limit: usize,
    ) -> Result<Option<Vec<u8>>, String> {
        if map.is_creation() {
            return Ok(None);
        }
        let Some(characters) = self.characters() else {
            return Ok(None);
        };
        Ok(characters
            .preferences(&crate::characters::uuid_text(character))?
            .filter(|bytes| !bytes.is_empty() && bytes.len() <= limit))
    }

    /// A character is standing in a map: the map is **reached**, so it is unlocked - the walk sets the
    /// bit and the bit never gates the walk (R12; `ASURA/crates/asura-world/src/player.rs:442-462`).
    ///
    /// The arrival is written before the list is read, so the list names the map the character is in
    /// even on its first arrival. The creation instance is not a place a character reaches and sets
    /// nothing. `None` when this world has no character database.
    pub fn arrive(&self, character: &[u8; 16], map: &MapEntry) -> Option<Arrived> {
        let characters = self.characters()?;
        let uuid = crate::characters::uuid_text(character);
        let newly = if map.is_creation() {
            Ok(false)
        } else {
            characters.unlock_map(&uuid, map.id)
        };
        let reached = characters.unlocked_maps(&uuid);
        Some(Arrived { newly, reached })
    }

    /// The position a character was saved at, or `None` when it has never been saved or this world
    /// has no character database.
    ///
    /// `ASURA/crates/asura-world/src/connection.rs:257-261`: read once, at the load, and handed to the
    /// entry rule. `pos_plane IS NULL` is what "never saved" means
    /// (`ASURA/crates/asura-store/src/state/character.rs:226-246`).
    pub fn saved_position(&self, character: &[u8; 16]) -> Result<Option<Position>, String> {
        match self.characters() {
            Some(characters) => characters.position(&crate::characters::uuid_text(character)),
            None => Ok(None),
        }
    }

    /// Save where a character stood, so a later load resumes there (R14).
    ///
    /// `ASURA/crates/asura-world/src/connection.rs:405-423`. Never from the creation instance: that map
    /// is a conversation rather than a place, and saving it would strand the character there on the
    /// next login.
    pub fn save_position(
        &self,
        character: &[u8; 16],
        map: &MapEntry,
        position: (f32, f32),
        plane: u16,
    ) -> Result<(), String> {
        if map.is_creation() {
            return Ok(());
        }
        let Some(characters) = self.characters() else {
            return Ok(());
        };
        characters
            .record_position(
                &crate::characters::uuid_text(character),
                &Position {
                    map_id: map.id,
                    x: position.0,
                    y: position.1,
                    plane: plane as i16,
                },
            )
            .map(|_| ())
    }

    /// A player displays a title, or hides the one it displays: the rank the others are shown, kept
    /// in the copy for players who join later and told to everyone else in it. `title` is `None` to
    /// hide. Answers the rank the client is told, or `None` when the title is not one a player may
    /// display.
    pub fn display_title(
        &self,
        copy: Option<&Arc<Mutex<RunningCopy>>>,
        player_id: u32,
        title: Option<u32>,
    ) -> Option<u32> {
        let rank = match title {
            None => 0,
            Some(title) => self.titles().selectable_rank(title)?,
        };
        if let Some(copy) = copy
            && let Ok(mut copy) = copy.lock()
        {
            copy.set_displayed_rank(player_id, rank);
            copy.broadcast(
                player_id,
                &[crate::server::packets::title_packets::rank_display(player_id as u16, rank)],
            );
        }
        Some(rank)
    }
}

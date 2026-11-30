//! What a character holds and wears: reading it for a load, moving, wearing and dropping an item,
//! and how a worn piece is displayed.
//!
//! One of the rules of play the world offers (`docs/port/26-simulation-contract.md`): a handler reads
//! the message, asks, and writes the answer. The behaviours are their sources' and each cites its
//! own; nothing here changes what a client is sent. Every operation still runs on the caller's thread
//! and talks to the database as it goes.

use common::logging::LogLevel;

use crate::characters::{DatabaseCharacters, MoveOutcome};
use crate::world::players::Note;
use crate::world::{MapEntry, World};

/// What an item operation did: the placements to tell the client, the worn list when it changed, and
/// what there is to say.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ItemsChanged {
    /// Each `(item, bag, slot)` the client is told, in order.
    pub placed: Vec<(u32, u16, u8)>,
    /// The nine ids the body is drawn wearing, when the worn set changed: what is hidden on this kind
    /// of map is already taken off it.
    pub worn: Option<[u32; 9]>,
    /// What happened, for the log.
    pub notes: Vec<Note>,
}

/// What a display-mode change did (`World::change_display_mode`).
#[derive(Debug, Clone, PartialEq)]
pub struct DisplayModeChanged {
    /// The byte before and after.
    pub old: u8,
    /// The byte after.
    pub new: u8,
    /// Each `(position, item or 0)` the body is redrawn with.
    pub slots: Vec<(u32, u32)>,
    /// Whether the byte was kept, in words.
    pub kept: String,
}

/// What a drop did (`World::drop_item`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dropped {
    /// The stack was lowered; this many are left in the bag.
    Left(u32),
    /// The character does not carry that many of the item.
    NotCarried,
    /// The map is an outpost, where nothing can be dropped (`docs/game-rules.md`, R114).
    RefusedInOutpost,
}

impl World {
    /// What a character holds: its own rows when it has them - what a confirm wrote - and the
    /// creation record set otherwise, which is what every character starts from. A read that fails is
    /// answered with the set and with why.
    pub fn inventory(
        &self,
        sheet: &crate::characters::CharacterSheet,
    ) -> (crate::creation::Inventory, Option<String>) {
        let mut failed = None;
        if let Some(characters) = self.characters() {
            match characters.items_of(&crate::characters::uuid_text(&sheet.uuid)) {
                Ok(held) if !held.is_empty() => {
                    return (
                        crate::creation::inventory_from_held(
                            crate::creation::bags(self.creation()),
                            &held,
                            self.templates(),
                            &self.store_log(),
                        ),
                        None,
                    );
                }
                Ok(_) => {}
                Err(error) => failed = Some(error),
            }
        }
        (self.creation().inventory(sheet.campaign, sheet.profession), failed)
    }

    /// The nine ids a character's body is drawn wearing on a map, from what it holds, and the display
    /// mode it last chose.
    ///
    /// The list is the client's wire order, which is not the equipped bag's own: a piece's cell in the
    /// bag and its position here are two numbers, and the table names both
    /// (`config/flavors/Vanilla/World/creation/worn_slots.json`). What the display mode hides on this
    /// kind of map is left off, because the list is the only way a hidden piece stays off the client's
    /// own body (`research/Rurik/toolkit/authsrv/visstatus.py`, `strip_visual`). A display mode that
    /// cannot be read is the default, every slot shown.
    pub fn drawn_wearing(
        &self,
        sheet: &crate::characters::CharacterSheet,
        inventory: &crate::creation::Inventory,
        map: &MapEntry,
    ) -> ([u32; 9], u8) {
        let mut equipped = [0u32; 9];
        if let Some(bag) = crate::creation::equipped_bag(self.creation()) {
            for item in inventory.items_in(bag.id) {
                if let Some(slot) = crate::creation::wire_slot(self.creation().worn(), item.item_type)
                    && let Some(held) = equipped.get_mut(slot as usize)
                {
                    *held = item.id;
                }
            }
        }
        let visibility = crate::characters::visibility::load_flags(
            self.characters().and_then(|characters| {
                characters
                    .visibility_flags(&crate::characters::uuid_text(&sheet.uuid))
                    .unwrap_or(None)
            }),
        );
        let equipped = crate::characters::visibility::strip_visual(
            equipped,
            visibility,
            map.kind == Some(crate::world::map_kind::EXPLORABLE),
        );
        (equipped, visibility)
    }

    /// The nine ids a character's body is drawn wearing on this map: what it wears, without what its
    /// display mode hides on this kind of map.
    ///
    /// `ASURA/crates/asura-world/src/item.rs:438-440`, `equipment_frame`; a character whose rows cannot
    /// be read is drawn wearing nothing, which is what the load does with the same failure. A piece the
    /// display mode hides stays off the body when the list is sent again
    /// (`research/Rurik/toolkit/authsrv/visstatus.py`, `filter_slot_writes`).
    fn worn_on(&self, characters: &DatabaseCharacters, uuid: &str, map: &MapEntry) -> [u32; 9] {
        let bags = crate::creation::bags(self.creation()).to_vec();
        let equipped = characters.equipped_item_ids(uuid, &bags).unwrap_or([0u32; 9]);
        let flags = crate::characters::visibility::load_flags(
            characters.visibility_flags(uuid).unwrap_or(None),
        );
        crate::characters::visibility::strip_visual(
            equipped,
            flags,
            map.kind == Some(crate::world::map_kind::EXPLORABLE),
        )
    }

    /// A character moves one of its items to a bag and slot (`GAME_CMSG_ITEM_MOVE`, `0x8072`).
    ///
    /// Ported from `ASURA/crates/asura-world/src/item.rs:255-312`, whole: the row moves when the
    /// placement is one the character may have, a refused move is answered with where the item
    /// **really is** - the client moved it in its own model before asking - and the worn list is told
    /// again when the equipped set changed, because that is the one thing the client cannot work out
    /// for itself. `None` when this world has no character database.
    pub fn move_item(
        &self,
        character: &[u8; 16],
        map: &MapEntry,
        item_id: u32,
        bag_id: u16,
        slot: u8,
    ) -> Option<ItemsChanged> {
        let characters = self.characters()?;
        let uuid = crate::characters::uuid_text(character);
        let bags = crate::creation::bags(self.creation()).to_vec();
        let before = characters.equipped_item_ids(&uuid, &bags).unwrap_or([0u32; 9]);
        let mut changed = ItemsChanged::default();
        match characters.move_item(&uuid, item_id, bag_id, slot, &bags) {
            Ok(MoveOutcome::At { bag_id, slot }) => {
                changed.notes.push((
                    LogLevel::Debug,
                    format!("item {item_id} moved to bag {bag_id} slot {slot}."),
                ));
                changed.placed.push((item_id, bag_id, slot));
            }
            Ok(MoveOutcome::Unchanged) => {}
            Ok(MoveOutcome::Refused { place, reason }) => {
                changed.notes.push((
                    LogLevel::Debug,
                    format!("item {item_id} to bag {bag_id} slot {slot} refused: {reason:?}."),
                ));
                // The client moved it in its own model before asking, so put it back.
                if let Some((bag, slot)) = place {
                    changed.placed.push((item_id, bag, slot));
                }
            }
            Err(error) => changed.notes.push((
                LogLevel::Warn,
                format!("the item move could not be written: {error}"),
            )),
        }
        if characters.equipped_item_ids(&uuid, &bags).unwrap_or(before) != before {
            changed.worn = Some(self.worn_on(&characters, &uuid, map));
        }
        Some(changed)
    }

    /// A character wears one of its items, evicting whatever the equipped slot held
    /// (`GAME_CMSG_EQUIP_ITEM`, `0x8030`).
    ///
    /// Ported from `ASURA/crates/asura-world/src/item.rs:314-436`, whole: the item must be the
    /// character's, its kind must be one that is worn, the equipped bag must exist, whatever is in that
    /// slot comes off to the first free carrying slot first (and with nowhere to put it, nothing is
    /// worn), and the worn list is told again when the set changed. `None` when this world has no
    /// character database.
    pub fn equip_item(&self, character: &[u8; 16], map: &MapEntry, item_id: u32) -> Option<ItemsChanged> {
        let characters = self.characters()?;
        let uuid = crate::characters::uuid_text(character);
        let mut changed = ItemsChanged::default();
        let held: Vec<crate::characters::HeldItem> = match characters.items_of(&uuid) {
            Ok(held) => held,
            Err(error) => {
                changed.notes.push((
                    LogLevel::Warn,
                    format!("the character's items cannot be read: {error}"),
                ));
                return Some(changed);
            }
        };
        // The noun answers where it would be worn, or why it cannot be.
        let place = crate::characters::equip_place(
            &held,
            self.templates(),
            crate::creation::equipped_bag(self.creation()),
            self.creation().worn(),
            item_id,
        );
        let (bag_id, slot) = match place {
            Ok(place) => place,
            Err(refusal) => {
                changed.notes.push(match refusal {
                    crate::characters::NotWorn::NotTheCharacters => (
                        LogLevel::Debug,
                        format!("item {item_id} is not the character's, so it cannot be worn."),
                    ),
                    crate::characters::NotWorn::NoTemplate => (
                        LogLevel::Warn,
                        format!("no item template describes item {item_id}; it cannot be worn."),
                    ),
                    crate::characters::NotWorn::KindNotWorn { item_type } => (
                        LogLevel::Debug,
                        format!("item {item_id} is kind {item_type}, which is not worn."),
                    ),
                    crate::characters::NotWorn::NoEquippedBag => (
                        LogLevel::Warn,
                        "the setting names no equipped bag, so nothing can be worn.".to_string(),
                    ),
                });
                return Some(changed);
            }
        };
        let bags = crate::creation::bags(self.creation()).to_vec();
        let before = characters.equipped_item_ids(&uuid, &bags).unwrap_or([0u32; 9]);

        // Whatever is worn in that slot has to come off first, and there has to be somewhere to put it.
        let occupant = held
            .iter()
            .find(|row| row.bag_id == bag_id && row.slot == slot && row.item_id != item_id)
            .cloned();
        if let Some(occupant) = occupant {
            let Some((to_bag, to_slot)) = characters
                .first_free_carrying_slot(&uuid, &bags)
                .unwrap_or_default()
            else {
                changed.notes.push((
                    LogLevel::Debug,
                    format!(
                        "no free carrying slot to take item {} off, so item {item_id} cannot be worn.",
                        occupant.item_id
                    ),
                ));
                return Some(changed);
            };
            match characters.move_item(&uuid, occupant.item_id, to_bag, to_slot, &bags) {
                Ok(MoveOutcome::At { bag_id, slot }) => {
                    changed.notes.push((
                        LogLevel::Debug,
                        format!("item {} taken off to bag {bag_id} slot {slot}.", occupant.item_id),
                    ));
                    changed.placed.push((occupant.item_id, bag_id, slot));
                }
                outcome => {
                    changed.notes.push((
                        LogLevel::Warn,
                        format!(
                            "could not take item {} off to make room for {item_id}: {outcome:?}",
                            occupant.item_id
                        ),
                    ));
                    // Nothing is told: the working implementation returns here with its frames unsent.
                    changed.placed.clear();
                    return Some(changed);
                }
            }
        }

        match characters.move_item(&uuid, item_id, bag_id, slot, &bags) {
            Ok(MoveOutcome::At { bag_id, slot }) => {
                changed.notes.push((
                    LogLevel::Debug,
                    format!("item {item_id} worn in equipped slot {slot} of bag {bag_id}."),
                ));
                changed.placed.push((item_id, bag_id, slot));
            }
            Ok(MoveOutcome::Unchanged) => {}
            Ok(MoveOutcome::Refused { place, reason }) => {
                changed.notes.push((
                    LogLevel::Debug,
                    format!("equipping item {item_id} refused: {reason:?}."),
                ));
                if let Some((bag, slot)) = place {
                    changed.placed.push((item_id, bag, slot));
                }
            }
            Err(error) => changed.notes.push((
                LogLevel::Warn,
                format!("the equip could not be written: {error}"),
            )),
        }

        if characters.equipped_item_ids(&uuid, &bags).unwrap_or(before) != before {
            changed.worn = Some(self.worn_on(&characters, &uuid, map));
        }
        Some(changed)
    }

    /// A character drops `count` of an item (`GAME_CMSG_DROP_ITEM`, `0x802C`): off the stack, and
    /// **nothing is told** (`ASURA/crates/asura-world/src/item.rs:187-246`, `handle_drop_item`).
    ///
    /// **An item cannot be dropped in an outpost** (`docs/game-rules.md`, R114): there the stack is
    /// left as it is, and nothing is told either. The refusal is decided before the database is
    /// asked anything.
    ///
    /// Answers what the drop did, and `None` when this world has no character database.
    pub fn drop_item(
        &self,
        character: &[u8; 16],
        map: &MapEntry,
        item_id: u32,
        count: u32,
    ) -> Option<Result<Dropped, String>> {
        if map.kind == Some(crate::world::map_kind::OUTPOST) {
            return Some(Ok(Dropped::RefusedInOutpost));
        }
        let characters = self.characters()?;
        Some(
            characters
                .take_from_stack(&crate::characters::uuid_text(character), item_id, count)
                .map(|left| left.map_or(Dropped::NotCarried, Dropped::Left)),
        )
    }

    /// A character chooses how one kind of worn piece is displayed (`0x8057`).
    ///
    /// Ported from Rurik's `handle_visibility_flags`
    /// (`research/Rurik/toolkit/authsrv/authsrv.py:36904-36951`): the byte takes
    /// `(flags & !mask) | value`, the body is redrawn for each kind whose shown state on this kind of
    /// map changed, and the byte is kept on the character's row so the next load states it. The
    /// request has been checked by the caller (`visibility::check_request`).
    pub fn change_display_mode(
        &self,
        character: &[u8; 16],
        map: &MapEntry,
        value: u32,
        mask: u32,
    ) -> DisplayModeChanged {
        use crate::characters::visibility;
        let uuid = crate::characters::uuid_text(character);
        let characters = self.characters();
        let old = visibility::load_flags(
            characters
                .as_ref()
                .and_then(|characters| characters.visibility_flags(&uuid).unwrap_or(None)),
        );
        let new = visibility::apply(old, value, mask);
        let bags = crate::creation::bags(self.creation()).to_vec();
        let worn = characters
            .as_ref()
            .and_then(|characters| characters.equipped_item_ids(&uuid, &bags).ok())
            .unwrap_or([0u32; 9]);
        let explorable = map.kind == Some(crate::world::map_kind::EXPLORABLE);
        let slots = visibility::slot_changes(old, new, worn, explorable);
        let kept = match characters.map(|characters| characters.record_visibility_flags(&uuid, new)) {
            Some(Ok(true)) => "stored".to_string(),
            Some(Ok(false)) => "NOT stored: no character row matched".to_string(),
            Some(Err(error)) => format!("NOT stored: {error}"),
            None => "NOT stored: no character database".to_string(),
        };
        DisplayModeChanged {
            old,
            new,
            slots,
            kept,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::map_kind;

    fn map(kind: u8) -> MapEntry {
        MapEntry {
            id: 148,
            kind: Some(kind),
            file_id: 1,
            name: String::new(),
            instance_value: None,
        }
    }

    /// R114: an item cannot be dropped in an outpost. The refusal does not depend on what the
    /// character carries, so it is answered by a world with no character database at all; in an
    /// explorable the same world has nothing to take the item from and answers `None`.
    #[test]
    fn a_drop_in_an_outpost_is_refused() {
        let world = World::new(1);
        assert_eq!(
            world.drop_item(&[0u8; 16], &map(map_kind::OUTPOST), 7, 1),
            Some(Ok(Dropped::RefusedInOutpost))
        );
        assert_eq!(world.drop_item(&[0u8; 16], &map(map_kind::EXPLORABLE), 7, 1), None);
    }
}

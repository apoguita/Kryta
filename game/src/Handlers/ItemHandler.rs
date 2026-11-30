//! The item family: `GAME_CMSG_ITEM_MOVE` (`0x8072`) and `GAME_CMSG_EQUIP_ITEM` (`0x8030`).
//!
//! Reference: `src/server/game/Handlers/ItemHandler.cpp`, whose `HandleItemOpcode`-family members read
//! the message and call player operations (`CanEquipItem`, `EquipItem`); `ItemHandler.cpp:155-265` is
//! the equip pair. The behaviours themselves are ASURA's, ported whole:
//! `ASURA/crates/asura-world/src/item.rs:255-312` (`handle_item_move`) and `:314-436`
//! (`handle_equip_item`).
//!
//! What is here is the translation only: the message's fields, and the answer written to the
//! connection that sent it. What the message does is the world's (`game/src/World/Players.rs`:
//! `move_item`, `equip_item`, `drop_item`), so anything else that moves a character's items goes
//! through the same rules. Each handler is an `impl WorldSession` method the session's dispatch calls
//! by header.

use common::logging::LogLevel;
use shared::cryptography::AuthCrypt;
use shared::network::socket::SessionIo;

use crate::server::packets::{item_packets, misc_packets};
use crate::items::Dropped;
use crate::world::players::ItemsChanged;
use crate::server::world_session::{CharacterSheet, Connection, WorldSession};

impl WorldSession {
    /// `GAME_CMSG_ITEM_MOVE` (`0x8072`): a drag in the inventory.
    ///
    /// Ported from `ASURA/crates/asura-world/src/item.rs:255-312`, whole: the row moves when the
    /// client's placement is one it may have, a refused move is answered with where the item **really
    /// is** - the client moved it in its own model before asking - and the agent's worn items are sent
    /// again when the equipped set changed, because that is the one thing the client cannot work out
    /// for itself.
    pub(crate) async fn answer_item_move(
        &self,
        state: &mut Connection,
        io: &mut SessionIo,
        peer: &str,
        message: &[u8],
        crypt: &mut AuthCrypt,
        sheet: &CharacterSheet,
        map: &crate::world::MapEntry,
    ) {
        let Some((item_id, bag_id, slot)) = item_move(message) else {
            self.say(
                LogLevel::Warn,
                format!(
                    "Gameplay connection from {peer}: an item move of {} bytes cannot be read.",
                    message.len()
                ),
            );
            return;
        };
        let Some(changed) = self.world.move_item(&sheet.uuid, map, item_id, bag_id, slot) else {
            self.say(
                LogLevel::Warn,
                format!(
                    "Gameplay connection from {peer}: an item move was asked for, and this world has no character database."
                ),
            );
            return;
        };
        self.answer_items_changed(state, io, peer, crypt, changed).await;
    }

    /// Say what an item operation said, and tell the client the placements and the worn list.
    async fn answer_items_changed(
        &self,
        state: &mut Connection,
        io: &mut SessionIo,
        peer: &str,
        crypt: &mut AuthCrypt,
        changed: ItemsChanged,
    ) {
        for (level, note) in changed.notes {
            self.say(level, format!("Gameplay connection from {peer}: {note}"));
        }
        let mut frames: Vec<Vec<u8>> = changed
            .placed
            .into_iter()
            .map(|(item_id, bag_id, slot)| {
                item_packets::item_move_to_location(item_packets::ITEM_STREAM, item_id, bag_id, slot)
            })
            .collect();
        if let Some(worn) = changed.worn {
            frames.push(misc_packets::update_agent_visual_equipment(state.player_id(), worn));
        }
        if !frames.is_empty() {
            self.send(io, peer, crypt, &frames, "the item's new place").await;
        }
    }

    /// `GAME_CMSG_EQUIP_ITEM` (`0x8030`): wear an item, evicting whatever the equipped slot held.
    ///
    /// Ported from `ASURA/crates/asura-world/src/item.rs:314-436`, whole: the item must be the
    /// character's, its kind must be one that is worn, the equipped bag must exist, whatever is in that
    /// slot comes off to the first free carrying slot first (and with nowhere to put it, nothing is
    /// worn), and the agent's worn items are sent again when the set changed.
    pub(crate) async fn answer_equip_item(
        &self,
        state: &mut Connection,
        io: &mut SessionIo,
        peer: &str,
        message: &[u8],
        crypt: &mut AuthCrypt,
        sheet: &CharacterSheet,
        map: &crate::world::MapEntry,
    ) {
        let Some(item_id) = message
            .get(2..6)
            .map(|bytes| u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
        else {
            self.say(
                LogLevel::Warn,
                format!(
                    "Gameplay connection from {peer}: an equip of {} bytes cannot be read.",
                    message.len()
                ),
            );
            return;
        };
        let Some(changed) = self.world.equip_item(&sheet.uuid, map, item_id) else {
            self.say(
                LogLevel::Warn,
                format!(
                    "Gameplay connection from {peer}: an equip was asked for, and this world has no character database."
                ),
            );
            return;
        };
        self.answer_items_changed(state, io, peer, crypt, changed).await;
    }
}

impl WorldSession {
    /// `GAME_CMSG_DROP_ITEM` (`0x802C`): `count` of an item, off the stack and onto the ground.
    ///
    /// `ASURA/crates/asura-world/src/item.rs:187-246`, `handle_drop_item`: the stack is the state and
    /// **nothing goes on the wire**. Both messages a drop could send crashed a live client -
    /// `ITEM_REMOVE` with the stack re-created cloned the item, and the ground agent (`0x0020`,
    /// `AgentType_Item`) crashed with that message as the log's last line - and neither appears in any
    /// capture, so silence is the answer. In an outpost nothing is dropped at all
    /// (`docs/game-rules.md`, R114), and that is answered with silence too.
    pub(crate) fn answer_drop_item(
        &self,
        peer: &str,
        message: &[u8],
        sheet: &CharacterSheet,
        map: &crate::world::MapEntry,
    ) {
        let item_id = message
            .get(2..6)
            .map(|bytes| u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]));
        let count = message.get(6).copied();
        let (Some(item_id), Some(count)) = (item_id, count) else {
            self.say(
                LogLevel::Warn,
                format!(
                    "Gameplay connection from {peer}: a drop of {} bytes cannot be read.",
                    message.len()
                ),
            );
            return;
        };
        if item_id == 0 || count == 0 {
            self.say(
                LogLevel::Debug,
                format!(
                    "Gameplay connection from {peer}: a drop of {count} of item {item_id} names something that is not an item; ignored."
                ),
            );
            return;
        }
        let Some(dropped) = self.world.drop_item(&sheet.uuid, map, item_id, u32::from(count)) else {
            return;
        };
        match dropped {
            Ok(Dropped::RefusedInOutpost) => self.say(
                LogLevel::Debug,
                format!(
                    "Gameplay connection from {peer}: a drop of item {item_id} is refused: {} is an outpost, where nothing can be dropped. The bag is unchanged and nothing is sent.",
                    map.label()
                ),
            ),
            Ok(Dropped::Left(remaining)) => self.say(
                LogLevel::Debug,
                format!(
                    "Gameplay connection from {peer}: {count} of item {item_id} dropped; {remaining} left in the bag, and nothing is sent."
                ),
            ),
            Ok(Dropped::NotCarried) => self.say(
                LogLevel::Debug,
                format!(
                    "Gameplay connection from {peer}: a drop names item {item_id}, which the character does not carry in that quantity; ignored."
                ),
            ),
            Err(error) => self.say(
                LogLevel::Warn,
                format!("Gameplay connection from {peer}: the drop could not be written: {error}"),
            ),
        }
    }

    /// `GAME_CMSG_UNEQUIP_ITEM` (`0x804F`): answered by saying what cannot be done, as ASURA does.
    ///
    /// `ASURA/crates/asura-world/src/item.rs:555`: the message carries no item id and no capture shows
    /// what it means, so there is nothing to act on; dragging the item out of the equipped bag is the
    /// path that works.
    pub(crate) fn answer_unequip_item(&self, peer: &str) {
        self.say(
            LogLevel::Debug,
            format!(
                "Gameplay connection from {peer}: an unequip (0x804F) is not ported: it carries no item id and no capture shows what it means; dragging the item out of the equipped bag is the path that works."
            ),
        );
    }
}

/// The item, the bag and the slot a drag names: the header, a dword and two bytes.
///
/// `0x8072`'s own row: `MsgHeader`, the item as a dword, the bag as a word and the slot as a byte.
fn item_move(message: &[u8]) -> Option<(u32, u16, u8)> {
    if message.len() < 9 {
        return None;
    }
    let item = message.get(2..6)?;
    let bag = message.get(6..8)?;
    let slot = message.get(8)?;
    Some((
        u32::from_le_bytes([item[0], item[1], item[2], item[3]]),
        u16::from_le_bytes([bag[0], bag[1]]),
        *slot,
    ))
}

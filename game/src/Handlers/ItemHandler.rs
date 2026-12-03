//! The item family: a drag (`0x8072`), a split (`0x8075`), a destroy (`0x8069`), an equip (`0x8030`),
//! an unequip (`0x804F`), a drop (`0x802C`) and a pickup (`0x803F`).
//!
//! Reference: `src/server/game/Handlers/ItemHandler.cpp`, whose `HandleItemOpcode`-family members read
//! the message and call player operations (`CanEquipItem`, `EquipItem`); `ItemHandler.cpp:155-265` is
//! the equip pair. What each message is answered with is the retail server's, read from the recordings
//! of 2026-12-02 (`docs/evidence/recordings-2026-12-02/items-and-movement.md`, tests 6-11), and each
//! answer cites its records.
//!
//! What is here is the translation only: the message's fields, and the answer written to the
//! connection that sent it. What the message does is the world's (`game/src/Items/Rules.rs`), so
//! anything else that moves a character's items goes through the same rules. Each handler is an
//! `impl WorldSession` method the session's dispatch calls by header.

use common::logging::LogLevel;
use shared::cryptography::AuthCrypt;
use shared::network::socket::SessionIo;

use crate::characters::HeldItem;
use crate::items::{Dropped, ItemTold, ItemsChanged, PickedUp};
use crate::server::packets::{agent_packets, chat_packets, item_packets, misc_packets};
use crate::server::world_session::{CharacterSheet, Connection, WorldSession};

impl WorldSession {
    /// `GAME_CMSG_ITEM_MOVE` (`0x8072`): a drag in the inventory - a move to an empty cell, a merge
    /// onto a stack of the same item, or an exchange with another item (`World::move_item`).
    #[allow(clippy::too_many_arguments)]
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
            self.no_database(peer, "an item move");
            return;
        };
        self.answer_items_changed(state, io, peer, crypt, map, changed).await;
    }

    /// `GAME_CMSG_ITEM_SPLIT_STACK` (`0x8075`): `{item: Dword, count: Dword, bag: Word, slot: Byte}`
    /// (`Tables.rs` row `0x8075`; `recordings/client/feature/items/move-split-merge.jsonl` seq 90: item
    /// 93, count 2, bag 44, slot 5). Answered with the stack's new quantity, the new stack's record and
    /// its placement (`World::split_item`).
    #[allow(clippy::too_many_arguments)]
    pub(crate) async fn answer_split_item(
        &self,
        state: &mut Connection,
        io: &mut SessionIo,
        peer: &str,
        message: &[u8],
        crypt: &mut AuthCrypt,
        sheet: &CharacterSheet,
        map: &crate::world::MapEntry,
    ) {
        let Some((item_id, count, bag_id, slot)) = item_split(message) else {
            self.say(
                LogLevel::Warn,
                format!(
                    "Gameplay connection from {peer}: a split of {} bytes cannot be read.",
                    message.len()
                ),
            );
            return;
        };
        let Some(changed) = self.world.split_item(&sheet.uuid, item_id, count, bag_id, slot) else {
            self.no_database(peer, "a split");
            return;
        };
        self.answer_items_changed(state, io, peer, crypt, map, changed).await;
    }

    /// `GAME_CMSG_ITEM_DESTROY` (`0x8069`): `{item: Dword}`. The client asks first and sends nothing
    /// when the player cancels; a confirmed destroy is answered with `0x014D` alone
    /// (`recordings/client/feature/items/drop-and-destroy-outpost.jsonl` seq 126-127).
    #[allow(clippy::too_many_arguments)]
    pub(crate) async fn answer_destroy_item(
        &self,
        state: &mut Connection,
        io: &mut SessionIo,
        peer: &str,
        message: &[u8],
        crypt: &mut AuthCrypt,
        sheet: &CharacterSheet,
        map: &crate::world::MapEntry,
    ) {
        let Some(item_id) = dword_at(message, 2) else {
            self.say(
                LogLevel::Warn,
                format!(
                    "Gameplay connection from {peer}: a destroy of {} bytes cannot be read.",
                    message.len()
                ),
            );
            return;
        };
        let Some(changed) = self.world.destroy_item(&sheet.uuid, item_id) else {
            self.no_database(peer, "a destroy");
            return;
        };
        self.answer_items_changed(state, io, peer, crypt, map, changed).await;
    }

    /// `GAME_CMSG_EQUIP_ITEM` (`0x8030`): wear an item, in exchange for whatever the equipped cell
    /// held (`World::equip_item`).
    ///
    /// The retail server also re-sends what the change alters on the body - attributes (`0x003B`),
    /// maximum Health (`0x009F` 42), energy regeneration (`0x00A2` 43) and, for a weapon, `0x00F1`
    /// (`recordings/client/feature/items/equip-swap.jsonl` seq 43-45, 83-87). This tree holds no
    /// item's effect on a body, so it cannot work out one of those values, and none is sent
    /// (`docs/port/20-open-issues.md`, issue 67).
    #[allow(clippy::too_many_arguments)]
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
        let Some(item_id) = dword_at(message, 2) else {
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
            self.no_database(peer, "an equip");
            return;
        };
        self.answer_items_changed(state, io, peer, crypt, map, changed).await;
    }

    /// `GAME_CMSG_UNEQUIP_ITEM` (`0x804F`): `{equipped slot: Byte, bag: Word, slot: Byte}` - the worn
    /// piece and the cell it goes to (`recordings/client/feature/items/equip-swap.jsonl` seq 131:
    /// `[4, 46, 3]`; aeratemark's fork reads the same three fields,
    /// `research/Kryta-aeratemark/game/src/Handlers/ItemHandler.rs:215`). Answered with `0x014B` and
    /// `0x006F` 0 (`World::unequip_item`); the body's stats are not re-sent, as for an equip.
    #[allow(clippy::too_many_arguments)]
    pub(crate) async fn answer_unequip_item(
        &self,
        state: &mut Connection,
        io: &mut SessionIo,
        peer: &str,
        message: &[u8],
        crypt: &mut AuthCrypt,
        sheet: &CharacterSheet,
        map: &crate::world::MapEntry,
    ) {
        let Some((equipped_slot, bag_id, slot)) = item_unequip(message) else {
            self.say(
                LogLevel::Warn,
                format!(
                    "Gameplay connection from {peer}: an unequip of {} bytes cannot be read.",
                    message.len()
                ),
            );
            return;
        };
        let Some(changed) = self
            .world
            .unequip_item(&sheet.uuid, map, equipped_slot, bag_id, slot)
        else {
            self.no_database(peer, "an unequip");
            return;
        };
        self.answer_items_changed(state, io, peer, crypt, map, changed).await;
    }

    /// Say what an item operation said, and tell the client what changed: [`told_frames`], and the
    /// whole worn list when a drag into or out of the equipped bag changed it (ASURA's answer to a
    /// drag, `ASURA/crates/asura-world/src/item.rs:255-312`).
    async fn answer_items_changed(
        &self,
        state: &mut Connection,
        io: &mut SessionIo,
        peer: &str,
        crypt: &mut AuthCrypt,
        map: &crate::world::MapEntry,
        changed: ItemsChanged,
    ) {
        for (level, note) in changed.notes {
            self.say(level, format!("Gameplay connection from {peer}: {note}"));
        }
        let explorable = map.kind == Some(crate::world::map_kind::EXPLORABLE);
        let mut frames = told_frames(&changed.told, state.player_id(), explorable);
        if let Some(worn) = changed.worn {
            frames.push(misc_packets::update_agent_visual_equipment(state.player_id(), worn));
        }
        if !frames.is_empty() {
            self.send(io, peer, crypt, &frames, "the items changed").await;
        }
    }

    fn no_database(&self, peer: &str, what: &str) {
        self.say(
            LogLevel::Warn,
            format!(
                "Gameplay connection from {peer}: {what} was asked for, and this world has no character database."
            ),
        );
    }
}

impl WorldSession {
    /// `GAME_CMSG_DROP_ITEM` (`0x802C`): `{item: Dword, count: Byte}` - the whole stack onto the ground.
    ///
    /// The retail answer (`recordings/client/feature/items/ground-explorable.jsonl` seq 59-64, 1175-1180;
    /// `pickup-full-inventory.jsonl` seq 71-76): the bag's record removed (`0x014D`), the ground item's
    /// agent (`0x0020`, type 4, the item's own id as its model), the drop line (`0x005D`) and its tag
    /// `0x005E [player, 10]`. The item lies in the running copy until it is picked up
    /// (`Districts/Ground.rs`); only the dropper is told of it. In an outpost nothing is dropped and
    /// nothing is sent (R114: the retail client sends no drop there, `drop-and-destroy-outpost.jsonl`).
    /// A drop of part of a stack is not recorded, so nothing is done with one.
    #[allow(clippy::too_many_arguments)]
    pub(crate) async fn answer_drop_item(
        &self,
        state: &mut Connection,
        io: &mut SessionIo,
        peer: &str,
        message: &[u8],
        crypt: &mut AuthCrypt,
        sheet: &CharacterSheet,
        map: &crate::world::MapEntry,
    ) {
        let item_id = dword_at(message, 2);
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
        let Some(settings) = self.world.item_settings() else {
            self.say(
                LogLevel::Warn,
                format!(
                    "Gameplay connection from {peer}: a drop was asked for, and this world read no items.json; nothing is dropped."
                ),
            );
            return;
        };
        let Some((agent_id, position, plane)) =
            self.with_agent(state, |agent| (agent.agent_id, agent.position, agent.plane))
        else {
            self.say(
                LogLevel::Debug,
                format!(
                    "Gameplay connection from {peer}: a drop was asked for before the character had a body; ignored."
                ),
            );
            return;
        };
        let Some(dropped) = self.world.drop_item(&sheet.uuid, map, item_id, u32::from(count)) else {
            self.no_database(peer, "a drop");
            return;
        };
        let item = match dropped {
            Ok(Dropped::Whole(item)) => item,
            Ok(Dropped::RefusedInOutpost) => {
                self.say(
                    LogLevel::Debug,
                    format!(
                        "Gameplay connection from {peer}: a drop of item {item_id} is refused: {} is an outpost, where nothing can be dropped. The bag is unchanged and nothing is sent.",
                        map.label()
                    ),
                );
                return;
            }
            Ok(Dropped::PartOfAStack { quantity }) => {
                self.say(
                    LogLevel::Debug,
                    format!(
                        "Gameplay connection from {peer}: a drop of {count} off a stack of {quantity} (item {item_id}) is not done: no recording shows what a part-stack drop is answered with. The bag is unchanged and nothing is sent."
                    ),
                );
                return;
            }
            Ok(Dropped::NotCarried) => {
                self.say(
                    LogLevel::Debug,
                    format!(
                        "Gameplay connection from {peer}: a drop names item {item_id}, which the character does not carry in that quantity; ignored."
                    ),
                );
                return;
            }
            Err(error) => {
                self.say(
                    LogLevel::Warn,
                    format!("Gameplay connection from {peer}: the drop could not be written: {error}"),
                );
                return;
            }
        };
        let ground_agent = self.world.allocate_player_id();
        let at = (
            position.0 + settings.drop_offset,
            position.1 + settings.drop_offset,
        );
        let frames = drop_frames(&item, ground_agent, at, plane, state.player_id());
        if let Some(copy) = state.copy()
            && let Ok(mut copy) = copy.lock()
        {
            copy.put_ground_item(crate::districts::GroundItem {
                agent_id: ground_agent,
                item: item.clone(),
                position: at,
                plane,
            });
        }
        self.say(
            LogLevel::Debug,
            format!(
                "Gameplay connection from {peer}: agent {agent_id} dropped item {item_id} ({} of it) at ({:.1}, {:.1}) as ground agent {ground_agent}.",
                item.quantity, at.0, at.1
            ),
        );
        self.send(io, peer, crypt, &frames, "the drop").await;
    }

    /// `GAME_CMSG_INTERACT_ITEM` (`0x803F`): `{agent: Dword, Byte}` - pick up the item an agent is.
    ///
    /// The retail answer to a pickup within reach (`recordings/client/feature/items/ground-explorable.jsonl`
    /// seq 1083-1097, 1215-1232): the hold (`0x009F [8, me, 1]`) and its target (`0x009F [39, me,
    /// ground agent]`), the pickup line and its tag, `0x0159 [item, me]`, the item back in the bags
    /// under its own id (`0x013E`), the ground agent removed (`0x0021`), and the hold released about a
    /// second later. With no free carrying slot (`pickup-full-inventory.jsonl` seq 130-148): the hold,
    /// `0x013C [9, ground agent]`, the line `08AA` on channel 7, the hold released - and the item stays.
    ///
    /// The walk to an item out of reach (Rurik's `handle_pickup`, a `0x002A` to the item's point,
    /// `research/Rurik/toolkit/authsrv/authsrv.py:24051`) is not done: every pickup is answered as one
    /// within reach. An agent that is no item on this copy's ground is ignored.
    pub(crate) async fn answer_pick_up(
        &self,
        state: &mut Connection,
        io: &mut SessionIo,
        peer: &str,
        message: &[u8],
        crypt: &mut AuthCrypt,
        sheet: &CharacterSheet,
    ) {
        let Some(ground_agent) = dword_at(message, 2) else {
            self.say(
                LogLevel::Warn,
                format!(
                    "Gameplay connection from {peer}: a pickup of {} bytes cannot be read.",
                    message.len()
                ),
            );
            return;
        };
        let Some(settings) = self.world.item_settings() else {
            self.say(
                LogLevel::Warn,
                format!(
                    "Gameplay connection from {peer}: a pickup was asked for, and this world read no items.json; nothing is picked up."
                ),
            );
            return;
        };
        let Some(agent_id) = self.with_agent(state, |agent| agent.agent_id) else {
            return;
        };
        // Taken off the ground before the database is asked, so two players cannot both have it.
        let ground = state
            .copy()
            .and_then(|copy| copy.lock().ok()?.take_ground_item(ground_agent));
        let Some(ground) = ground else {
            self.say(
                LogLevel::Debug,
                format!(
                    "Gameplay connection from {peer}: a pickup names agent {ground_agent}, which is no item on this map's ground; ignored."
                ),
            );
            return;
        };
        let picked = self.world.pick_up(&sheet.uuid, &ground.item);
        let placed = match picked {
            Some(Ok(PickedUp::Placed { bag, slot })) => Some((bag, slot)),
            Some(Ok(PickedUp::NoRoom)) => None,
            other => {
                let why = match other {
                    Some(Ok(PickedUp::IdTaken)) => format!(
                        "the character already holds an item under id {}",
                        ground.item.item_id
                    ),
                    Some(Err(error)) => format!("the row could not be written: {error}"),
                    _ => "this world has no character database".to_string(),
                };
                self.say(
                    LogLevel::Warn,
                    format!(
                        "Gameplay connection from {peer}: the pickup of ground agent {ground_agent} is not done ({why}); it stays on the ground and nothing is sent."
                    ),
                );
                self.put_back(state, ground);
                return;
            }
        };
        let player = state.player_id();
        let frames = match placed {
            Some((bag, slot)) => {
                self.say(
                    LogLevel::Debug,
                    format!(
                        "Gameplay connection from {peer}: ground agent {ground_agent} picked up as item {} into bag {bag} slot {slot}.",
                        ground.item.item_id
                    ),
                );
                pickup_frames(&ground.item, ground_agent, agent_id, player, (bag, slot))
            }
            None => {
                self.say(
                    LogLevel::Debug,
                    format!(
                        "Gameplay connection from {peer}: the pickup of ground agent {ground_agent} is refused: no carrying slot is free. It stays on the ground."
                    ),
                );
                self.put_back(state, ground);
                no_room_frames(ground_agent, agent_id, player)
            }
        };
        // The hold's release, owed to this connection by the copy's clock.
        if let Some(copy) = state.copy()
            && let Ok(mut copy) = copy.lock()
        {
            copy.owe(
                std::time::Instant::now()
                    + std::time::Duration::from_millis(u64::from(settings.pickup_hold_ms)),
                player,
                vec![agent_packets::agent_property_update_int(
                    item_packets::PICKUP_HOLD_PROPERTY,
                    agent_id,
                    0,
                )],
            );
        }
        self.send(io, peer, crypt, &frames, "the pickup").await;
    }

    /// Put a ground item back where it lay, when a pickup did not take it.
    fn put_back(&self, state: &mut Connection, ground: crate::districts::GroundItem) {
        if let Some(copy) = state.copy()
            && let Ok(mut copy) = copy.lock()
        {
            copy.put_ground_item(ground);
        }
    }
}

/// The frames one operation's [`ItemTold`] list amounts to, on this client, in order.
///
/// `0x013E` an item put at a place, `0x014B` a move, `0x014D` a removal, `0x0139` a quantity, `0x0152`
/// an exchange, `0x006F` a visual position, all on the item stream. A new record is `0x0162` in an
/// outpost and `0x0161` in an explorable: the retail server's split was answered with each in one
/// (`move-split-merge.jsonl` seq 94, an outpost; `pickup-full-inventory.jsonl` seq 103, an
/// explorable). That the map kind is what decides it is the reading that fits both, not a fact either
/// shows (`items-and-movement.md`, questions 1 and 10).
pub(crate) fn told_frames(told: &[ItemTold], agent: u32, explorable: bool) -> Vec<Vec<u8>> {
    let stream = item_packets::ITEM_STREAM;
    told.iter()
        .map(|told| match told {
            ItemTold::Added { item, bag, slot } => {
                item_packets::item_move_to_location(stream, *item, *bag, *slot)
            }
            ItemTold::Moved { item, bag, slot } => {
                item_packets::item_change_location(stream, *item, *bag, *slot)
            }
            ItemTold::Removed { item } => item_packets::item_remove(stream, *item),
            ItemTold::Quantity { item, quantity } => {
                item_packets::item_update_quantity(*item, *quantity)
            }
            ItemTold::Swapped { first, second } => {
                item_packets::item_swap_locations(stream, *first, *second)
            }
            ItemTold::Created { item } => {
                let named = named_item(item);
                if explorable {
                    item_packets::create_named_item(&named)
                } else {
                    item_packets::item_update(&named)
                }
            }
            ItemTold::WornSlot { position, item } => {
                misc_packets::update_agent_visual_equipment_slot(agent, u32::from(*position), *item)
            }
        })
        .collect()
}

/// The answer to a whole-stack drop, in the retail server's order (`ground-explorable.jsonl` seq
/// 60-64): `0x014D`, the ground agent, the drop line and its tag on channel 10.
pub(crate) fn drop_frames(
    item: &HeldItem,
    ground_agent: u32,
    at: (f32, f32),
    plane: u16,
    player: u32,
) -> Vec<Vec<u8>> {
    let mut frames = vec![
        item_packets::item_remove(item_packets::ITEM_STREAM, item.item_id),
        item_packets::ground_item_agent(ground_agent, item.item_id, at, plane),
    ];
    frames.extend(line(
        &item_packets::item_line(&item_packets::DROP_LINE, &item.name, item.quantity),
        player,
        chat_packets::CHANNEL_GLOBAL,
    ));
    frames
}

/// The answer to a pickup that has room, before the hold's release (`ground-explorable.jsonl` seq
/// 1084-1091).
pub(crate) fn pickup_frames(
    item: &HeldItem,
    ground_agent: u32,
    agent: u32,
    player: u32,
    (bag, slot): (u16, u8),
) -> Vec<Vec<u8>> {
    let mut frames = vec![
        agent_packets::agent_property_update_int(item_packets::PICKUP_HOLD_PROPERTY, agent, 1),
        agent_packets::agent_property_update_int(
            item_packets::PICKUP_TARGET_PROPERTY,
            agent,
            ground_agent,
        ),
    ];
    frames.extend(line(
        &item_packets::item_line(&item_packets::PICKUP_LINE, &item.name, item.quantity),
        player,
        chat_packets::CHANNEL_GLOBAL,
    ));
    frames.push(item_packets::item_picked_up(
        item.item_id,
        u16::try_from(agent).unwrap_or(0),
    ));
    frames.push(item_packets::item_move_to_location(
        item_packets::ITEM_STREAM,
        item.item_id,
        bag,
        slot,
    ));
    frames.push(agent_packets::world_remove_agent(ground_agent).1);
    frames
}

/// The answer to a pickup with no room, before the hold's release (`pickup-full-inventory.jsonl` seq
/// 131-134).
pub(crate) fn no_room_frames(ground_agent: u32, agent: u32, player: u32) -> Vec<Vec<u8>> {
    let mut frames = vec![
        agent_packets::agent_property_update_int(item_packets::PICKUP_HOLD_PROPERTY, agent, 1),
        item_packets::item_refused(item_packets::REFUSED_NO_ROOM, ground_agent),
    ];
    frames.extend(line(
        &item_packets::NO_ROOM_LINE,
        player,
        chat_packets::CHANNEL_WARNING,
    ));
    frames
}

/// A line the server composed: its body, then the `0x005E` tag naming the player it is about.
fn line(units: &[u16], player: u32, channel: u8) -> Vec<Vec<u8>> {
    vec![
        chat_packets::chat_message_core(units),
        chat_packets::chat_message_server(u16::try_from(player).unwrap_or(0), channel),
    ]
}

/// An item row as the item record carries it.
fn named_item(item: &HeldItem) -> item_packets::NamedItem {
    item_packets::NamedItem {
        id: item.item_id,
        file_id: item.file_id,
        item_type: item.item_type,
        dye_tint: item.dye_tint,
        dye_colors: item.dye_colors,
        materials: item.materials,
        unk1: item.unk1,
        flags: item.flags,
        value: item.value,
        model_id: item.model_id,
        quantity: item.quantity,
        name: item.name.clone(),
        modifiers: item.modifiers.clone(),
    }
}

/// A little-endian dword at `at`.
fn dword_at(message: &[u8], at: usize) -> Option<u32> {
    message
        .get(at..at + 4)
        .map(|bytes| u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
}

/// The item, the bag and the slot a drag names: the header, a dword and two bytes.
///
/// `0x8072`'s own row: `MsgHeader`, the item as a dword, the bag as a word and the slot as a byte.
fn item_move(message: &[u8]) -> Option<(u32, u16, u8)> {
    if message.len() < 9 {
        return None;
    }
    let item = dword_at(message, 2)?;
    let bag = message.get(6..8)?;
    let slot = message.get(8)?;
    Some((item, u16::from_le_bytes([bag[0], bag[1]]), *slot))
}

/// The item, the count, the bag and the slot a split names: `0x8075`'s row, `MsgHeader`, two dwords,
/// a word and a byte - 13 bytes.
fn item_split(message: &[u8]) -> Option<(u32, u32, u16, u8)> {
    let item = dword_at(message, 2)?;
    let count = dword_at(message, 6)?;
    let bag = message.get(10..12)?;
    let slot = message.get(12)?;
    Some((item, count, u16::from_le_bytes([bag[0], bag[1]]), *slot))
}

/// The equipped slot, the bag and the slot an unequip names: `0x804F`'s row, `MsgHeader`, a byte, a
/// word and a byte - 6 bytes.
fn item_unequip(message: &[u8]) -> Option<(u8, u16, u8)> {
    let equipped = message.get(2)?;
    let bag = message.get(3..5)?;
    let slot = message.get(5)?;
    Some((*equipped, u16::from_le_bytes([bag[0], bag[1]]), *slot))
}

#[cfg(test)]
mod tests {
    //! Each answer built for a recorded situation, compared field by field with what the retail server
    //! sent in it (`recordings/client/feature/items/`, struct layer: one dword per field). The item
    //! stream's key is the one field that differs by design: the retail server registered 21 in an
    //! outpost and 1 in an explorable, this tree sends [`item_packets::ITEM_STREAM`] everywhere
    //! (`docs/evidence/recordings-2026-12-02/items-and-movement.md`, "The item-family key"), so a
    //! comparison that meets it is told to skip it.

    use super::*;
    use crate::creation::{Bag, WornSlot};
    use crate::items::rules::{
        plan_destroy, plan_equip, plan_move, plan_split, plan_unequip, split_source,
    };
    use shared::packets::FieldKind;

    const MOVE_SPLIT_MERGE: &str =
        include_str!("../../../recordings/client/feature/items/move-split-merge.jsonl");
    const DROP_AND_DESTROY: &str =
        include_str!("../../../recordings/client/feature/items/drop-and-destroy-outpost.jsonl");
    const EQUIP_SWAP: &str = include_str!("../../../recordings/client/feature/items/equip-swap.jsonl");
    const EQUIP_SWAP_EXPLORABLE: &str =
        include_str!("../../../recordings/client/feature/items/equip-swap-explorable.jsonl");
    const GROUND: &str =
        include_str!("../../../recordings/client/feature/items/ground-explorable.jsonl");
    const FULL: &str =
        include_str!("../../../recordings/client/feature/items/pickup-full-inventory.jsonl");

    /// One record of a recording, as its struct's bytes.
    fn record(file: &str, seq: u64) -> Vec<u8> {
        for line in file.lines() {
            let value: serde_json::Value = serde_json::from_str(line).expect("a json line");
            if value["seq"].as_u64() == Some(seq) {
                let hex = value["data"].as_str().expect("data");
                return (0..hex.len())
                    .step_by(2)
                    .map(|at| u8::from_str_radix(&hex[at..at + 2], 16).expect("hex"))
                    .collect();
            }
        }
        panic!("no record {seq}");
    }

    /// A struct's dwords.
    fn dwords(bytes: &[u8]) -> Vec<u32> {
        bytes
            .as_chunks::<4>()
            .0
            .iter()
            .map(|word| u32::from_le_bytes(*word))
            .collect()
    }

    /// A wire frame's fixed fields, one dword each, in `Tables.rs`'s order for its header - the shape
    /// the struct layer records. Stops at the first counted field.
    fn widen(frame: &[u8]) -> Vec<u32> {
        let header = u16::from_le_bytes([frame[0], frame[1]]);
        let row = crate::server::protocol::tables::lookup(header, false).expect("a server row");
        let mut out = Vec::new();
        let mut at = 0usize;
        let dword = |at: usize| u32::from_le_bytes([frame[at], frame[at + 1], frame[at + 2], frame[at + 3]]);
        for field in row.fields {
            match field.kind {
                FieldKind::MsgHeader => {
                    out.push(u32::from(header));
                    at = 2;
                }
                FieldKind::MsgHeaderGame => {
                    out.push(u32::from(header));
                    at = 4;
                }
                FieldKind::Byte => {
                    out.push(u32::from(frame[at]));
                    at += 1;
                }
                FieldKind::Word => {
                    out.push(u32::from(u16::from_le_bytes([frame[at], frame[at + 1]])));
                    at += 2;
                }
                FieldKind::Dword | FieldKind::AgentId | FieldKind::Float => {
                    out.push(dword(at));
                    at += 4;
                }
                FieldKind::Vect2 => {
                    out.push(dword(at));
                    out.push(dword(at + 4));
                    at += 8;
                }
                _ => break,
            }
        }
        assert!(at <= frame.len(), "the frame holds its fixed fields");
        out
    }

    /// The frame's fixed fields against the record's, every field but the ones named in `skip`.
    fn same_fields(frame: &[u8], file: &str, seq: u64, skip: &[usize]) {
        let mine = widen(frame);
        assert!(mine.len() >= 2, "a header and at least one field");
        let theirs = dwords(&record(file, seq));
        assert!(theirs.len() >= mine.len(), "seq {seq} has the fields");
        for (index, (a, b)) in mine.iter().zip(theirs.iter()).enumerate() {
            if !skip.contains(&index) {
                assert_eq!(a, b, "seq {seq}, field {index}: built {a:#x}, recorded {b:#x}");
            }
        }
    }

    /// The units a `String16` field carries, from the built frame (count then units).
    fn built_units(frame: &[u8], at: usize) -> Vec<u16> {
        let count = usize::from(u16::from_le_bytes([frame[at], frame[at + 1]]));
        (0..count)
            .map(|index| u16::from_le_bytes([frame[at + 2 + index * 2], frame[at + 3 + index * 2]]))
            .collect()
    }

    /// The units a struct-layer string holds from byte `at` up to its terminator.
    fn recorded_units(bytes: &[u8], at: usize) -> Vec<u16> {
        bytes[at..]
            .as_chunks::<2>()
            .0
            .iter()
            .map(|unit| u16::from_le_bytes(*unit))
            .take_while(|unit| *unit != 0)
            .collect()
    }

    /// The 1-based field of the item key in every item message that carries one.
    const KEY: usize = 1;

    fn row(item_id: u32, bag_id: u16, slot: u8, quantity: u32) -> HeldItem {
        HeldItem {
            template_id: 0,
            file_id: 0x8000_4CD8,
            item_type: 11,
            dye_tint: 0,
            dye_colors: 0,
            materials: 0,
            unk1: 0,
            flags: 0x2008_0221,
            value: 5,
            model_id: 948,
            item_id,
            bag_id,
            slot,
            quantity,
            profession: 0,
            name: vec![0x22EB, 0xC6B0, 0xBD46, 0x2DAD],
            modifiers: vec![],
        }
    }

    fn bag(id: u16, model: u8, slots: u8) -> Bag {
        Bag {
            id,
            model,
            kind: if model == crate::characters::EQUIPPED_ITEMS_MODEL { 2 } else { 1 },
            slots,
            assoc_item: 0,
        }
    }

    /// The retail outpost's bags as the recordings number them: 43 and 44 carried, 46 carried, 47
    /// the equipped bag (`move-split-merge.jsonl` seq 23, 95; `equip-swap.jsonl` seq 132, 180).
    fn bags() -> Vec<Bag> {
        vec![
            bag(43, 0, 20),
            bag(44, 1, 10),
            bag(46, 2, 10),
            bag(47, crate::characters::EQUIPPED_ITEMS_MODEL, 9),
        ]
    }

    /// The worn table's rows this test needs, as `config/flavors/Vanilla/World/creation/worn_slots.json`
    /// states them: the weapon in cell 0 at position 0, the head in cell 4 at position 6.
    fn worn() -> Vec<WornSlot> {
        vec![
            WornSlot {
                bag_slot: 0,
                wire_slot: 0,
                name: "weapon".to_string(),
                kinds: vec![2],
            },
            WornSlot {
                bag_slot: 4,
                wire_slot: 6,
                name: "head".to_string(),
                kinds: vec![16],
            },
        ]
    }

    /// Test 6 step 1: a single item to an empty cell is `0x014B` (seq 22-23), not `0x013E`.
    #[test]
    fn a_move_to_an_empty_cell_is_answered_with_a_change_of_location() {
        let held = vec![HeldItem { flags: 0, ..row(89, 43, 2, 1) }];
        let plan = plan_move(&held, &bags(), 89, 43, 7);
        let frames = told_frames(&plan.told, 36, false);
        assert_eq!(frames.len(), 1);
        same_fields(&frames[0], MOVE_SPLIT_MERGE, 23, &[KEY]);
    }

    /// Test 6 step 2: a split of 2 off a stack of 250 into an empty cell is `0x0139`, the new
    /// record (`0x0162` in this outpost) and `0x013E` (seq 90-95).
    #[test]
    fn a_split_is_the_stacks_quantity_the_new_record_and_its_place() {
        let held = vec![row(93, 44, 1, 250)];
        let source = split_source(&held, &bags(), 93, 2, 44, 5).expect("a split that can be done");
        let plan = plan_split(source, 2, 44, 5, 415);
        let frames = told_frames(&plan.told, 36, false);
        assert_eq!(frames.len(), 3);
        same_fields(&frames[0], MOVE_SPLIT_MERGE, 93, &[]);
        same_fields(&frames[1], MOVE_SPLIT_MERGE, 94, &[]);
        // The name follows the 31 fixed bytes after the header.
        let name_at = 2 + 31;
        assert_eq!(
            built_units(&frames[1], name_at),
            recorded_units(&record(MOVE_SPLIT_MERGE, 94), 48),
            "the same coded name"
        );
        same_fields(&frames[2], MOVE_SPLIT_MERGE, 95, &[KEY]);
        // A split onto an occupied cell, of nothing, or of the whole stack, is not done.
        let crowded = vec![row(93, 44, 1, 250), row(7, 44, 5, 1)];
        assert!(split_source(&crowded, &bags(), 93, 2, 44, 5).is_err());
        assert!(split_source(&held, &bags(), 93, 0, 44, 5).is_err());
        assert!(split_source(&held, &bags(), 93, 250, 44, 5).is_err());
    }

    /// Test 10 step 2: the same split in an explorable carried `0x0161` (seq 101-104).
    #[test]
    fn a_split_in_an_explorable_is_told_with_the_named_record() {
        let held = vec![row(229, 2, 3, 231)];
        let mut bags = bags();
        bags.push(bag(2, 0, 20));
        let source = split_source(&held, &bags, 229, 1, 2, 0).expect("a split that can be done");
        let frames = told_frames(&plan_split(source, 1, 2, 0, 575).told, 25, true);
        same_fields(&frames[0], FULL, 102, &[]);
        same_fields(&frames[1], FULL, 103, &[]);
        same_fields(&frames[2], FULL, 104, &[KEY]);
    }

    /// Test 6 step 3: a stack dropped on a stack of the same item is removed, and the other holds the
    /// sum (seq 135-137).
    #[test]
    fn a_stack_onto_a_stack_of_the_same_item_joins_it() {
        let held = vec![row(93, 44, 1, 248), row(415, 44, 5, 2)];
        let plan = plan_move(&held, &bags(), 93, 44, 5);
        let frames = told_frames(&plan.told, 36, false);
        assert_eq!(frames.len(), 2);
        same_fields(&frames[0], MOVE_SPLIT_MERGE, 136, &[KEY]);
        same_fields(&frames[1], MOVE_SPLIT_MERGE, 137, &[]);
    }

    /// Test 6 step 4: an item onto another item is one exchange, the dragged item first (seq 194-195).
    #[test]
    fn an_item_onto_another_item_is_an_exchange() {
        let held = vec![
            HeldItem { flags: 0, ..row(95, 43, 9, 1) },
            HeldItem { flags: 0, file_id: 1, ..row(96, 43, 5, 1) },
        ];
        let plan = plan_move(&held, &bags(), 95, 43, 5);
        let frames = told_frames(&plan.told, 36, false);
        assert_eq!(frames.len(), 1);
        same_fields(&frames[0], MOVE_SPLIT_MERGE, 195, &[KEY]);
    }

    /// Test 7 step 3: a confirmed destroy is `0x014D` alone (seq 126-127).
    #[test]
    fn a_destroy_is_the_removal_alone() {
        let held = vec![row(93, 44, 1, 3)];
        let frames = told_frames(&plan_destroy(&held, 93).told, 36, false);
        assert_eq!(frames.len(), 1);
        same_fields(&frames[0], DROP_AND_DESTROY, 127, &[KEY]);
        assert!(plan_destroy(&held, 94).told.is_empty(), "not the character's: nothing");
    }

    /// Test 8: a weapon onto the worn one in an outpost is one exchange and no visual slot (seq
    /// 41-45); the head piece onto the worn one carries its visual position 6 (seq 80-82); taken off
    /// it is `0x014B` and position 6 cleared (seq 131-133); put back on into the empty cell it is
    /// `0x014B` and position 6 (seq 179-181).
    #[test]
    fn an_equip_in_an_outpost_is_an_exchange_and_the_armours_visual_slot() {
        let weapon = |id: u32, bag: u16, slot: u8| HeldItem {
            item_type: 2,
            flags: 0,
            ..row(id, bag, slot, 1)
        };
        let head = |id: u32, bag: u16, slot: u8| HeldItem {
            item_type: 16,
            flags: 0,
            ..row(id, bag, slot, 1)
        };
        let held = vec![weapon(114, 47, 0), weapon(112, 43, 3)];
        let plan = plan_equip(&held, 112, (47, 0), Some(0), false);
        let frames = told_frames(&plan.told, 36, false);
        assert_eq!(frames.len(), 1, "no 0x006F for a weapon in an outpost");
        same_fields(&frames[0], EQUIP_SWAP, 42, &[KEY]);

        let held = vec![head(118, 47, 4), head(154, 43, 6)];
        let frames = told_frames(&plan_equip(&held, 154, (47, 4), Some(6), false).told, 36, false);
        assert_eq!(frames.len(), 2);
        same_fields(&frames[0], EQUIP_SWAP, 81, &[KEY]);
        same_fields(&frames[1], EQUIP_SWAP, 82, &[]);

        let held = vec![head(154, 47, 4), head(118, 43, 6)];
        let plan = plan_unequip(&held, &bags(), &worn(), 4, (46, 3), false);
        let frames = told_frames(&plan.told, 36, false);
        assert_eq!(frames.len(), 2);
        same_fields(&frames[0], EQUIP_SWAP, 132, &[KEY]);
        same_fields(&frames[1], EQUIP_SWAP, 133, &[]);

        let held = vec![head(154, 46, 3), head(118, 43, 6)];
        let frames = told_frames(&plan_equip(&held, 154, (47, 4), Some(6), false).told, 36, false);
        assert_eq!(frames.len(), 2);
        same_fields(&frames[0], EQUIP_SWAP, 180, &[KEY]);
        same_fields(&frames[1], EQUIP_SWAP, 181, &[]);
    }

    /// Test 11: in an explorable the weapon's exchange carries its visual position 0 (seq 64-65).
    #[test]
    fn a_weapon_equip_in_an_explorable_carries_its_visual_slot() {
        let weapon = |id: u32, bag: u16, slot: u8| HeldItem {
            item_type: 2,
            flags: 0,
            ..row(id, bag, slot, 1)
        };
        let held = vec![weapon(245, 47, 0), weapon(248, 43, 3)];
        let frames = told_frames(&plan_equip(&held, 248, (47, 0), Some(0), true).told, 25, true);
        assert_eq!(frames.len(), 2);
        same_fields(&frames[0], EQUIP_SWAP_EXPLORABLE, 64, &[KEY]);
        same_fields(&frames[1], EQUIP_SWAP_EXPLORABLE, 65, &[]);
    }

    /// The `0x005D` body a frame carries against the record's, and its `0x005E` tag's player and
    /// channel against the record's two dwords.
    fn same_line(core: &[u8], tag: &[u8], file: &str, core_seq: u64, tag_seq: u64) {
        assert_eq!(
            built_units(core, 2),
            recorded_units(&record(file, core_seq), 4),
            "seq {core_seq}: the same coded line"
        );
        let recorded = dwords(&record(file, tag_seq));
        assert_eq!(u32::from(u16::from_le_bytes([tag[2], tag[3]])), recorded[1], "seq {tag_seq}: the player");
        assert_eq!(u32::from(tag[4]), recorded[2], "seq {tag_seq}: the channel");
    }

    /// The point a recorded ground agent lies at, as the struct holds it.
    fn recorded_point(file: &str, seq: u64) -> (f32, f32) {
        let fields = dwords(&record(file, seq));
        (f32::from_bits(fields[5]), f32::from_bits(fields[6]))
    }

    /// The item the drops and pickups of test 9 handled: item 224, one of it, whose name `0x0161`
    /// gives as `8101 194B B54B 9808 28CE` (`recordings/client/feature/isle/arrive-and-tour.jsonl`
    /// seq 221).
    fn dropped_single() -> HeldItem {
        HeldItem {
            name: vec![0x8101, 0x194B, 0xB54B, 0x9808, 0x28CE],
            ..row(224, 2, 0, 1)
        }
    }

    /// Test 9 step 1: a single item dropped is `0x014D`, the ground agent, the drop line and its tag
    /// (seq 60-64).
    #[test]
    fn a_drop_is_the_removal_the_ground_agent_and_the_line() {
        let frames = drop_frames(&dropped_single(), 66, recorded_point(GROUND, 62), 0, 1);
        assert_eq!(frames.len(), 4);
        same_fields(&frames[0], GROUND, 60, &[]);
        same_fields(&frames[1], GROUND, 62, &[]);
        assert_eq!(widen(&frames[1]), dwords(&record(GROUND, 62)), "every field of the agent");
        same_line(&frames[2], &frames[3], GROUND, 63, 64);
    }

    /// Test 9 step 4: a stack of four dropped whole names its four in the line (seq 1176-1180). The
    /// stack's name is `0x0161`'s for the same material
    /// (`recordings/client/feature/preferences/weapon-sets-travel-20261124.jsonl` seq 1036).
    #[test]
    fn a_stack_dropped_whole_names_its_quantity() {
        let stack = HeldItem {
            name: vec![0x22F0, 0x832C, 0xD6A3, 0x1382],
            ..row(220, 2, 7, 4)
        };
        let frames = drop_frames(&stack, 96, recorded_point(GROUND, 1178), 0, 1);
        same_fields(&frames[0], GROUND, 1176, &[]);
        assert_eq!(widen(&frames[1]), dwords(&record(GROUND, 1178)));
        same_line(&frames[2], &frames[3], GROUND, 1179, 1180);
    }

    /// Test 9 step 3: a pickup with room is the hold, its target, the line, `0x0159`, the item back
    /// under its own id, the ground agent removed (seq 1084-1091), and the hold released (seq 1097).
    #[test]
    fn a_pickup_is_the_hold_the_line_the_item_back_and_the_agent_removed() {
        let frames = pickup_frames(&dropped_single(), 66, 25, 1, (2, 0));
        assert_eq!(frames.len(), 7);
        same_fields(&frames[0], GROUND, 1084, &[]);
        same_fields(&frames[1], GROUND, 1085, &[]);
        same_line(&frames[2], &frames[3], GROUND, 1086, 1087);
        same_fields(&frames[4], GROUND, 1088, &[]);
        same_fields(&frames[5], GROUND, 1089, &[KEY]);
        same_fields(&frames[6], GROUND, 1091, &[]);
        let release =
            agent_packets::agent_property_update_int(item_packets::PICKUP_HOLD_PROPERTY, 25, 0);
        same_fields(&release, GROUND, 1097, &[]);
    }

    /// Test 10 step 3: with no room the pickup is the hold, `0x013C [9, agent]` and the line `08AA` on
    /// channel 7 (seq 131-134), and no hold target, no `0x0159` and no removal.
    #[test]
    fn a_pickup_with_no_room_is_refused_with_its_line() {
        let frames = no_room_frames(97, 25, 1);
        assert_eq!(frames.len(), 4);
        same_fields(&frames[0], FULL, 131, &[]);
        same_fields(&frames[1], FULL, 132, &[]);
        same_line(&frames[2], &frames[3], FULL, 133, 134);
        same_fields(
            &agent_packets::agent_property_update_int(item_packets::PICKUP_HOLD_PROPERTY, 25, 0),
            FULL,
            148,
            &[],
        );
    }

    /// The comparison bites: the move's answer is not the merge's.
    #[test]
    #[should_panic(expected = "seq 137")]
    fn a_frame_is_not_matched_to_a_record_it_differs_from() {
        let held = vec![HeldItem { flags: 0, ..row(89, 43, 2, 1) }];
        let frames = told_frames(&plan_move(&held, &bags(), 89, 43, 7).told, 36, false);
        same_fields(&frames[0], MOVE_SPLIT_MERGE, 137, &[KEY]);
    }

    /// The client's three new messages read as their rows say (`move-split-merge.jsonl` seq 90,
    /// `equip-swap.jsonl` seq 131), from their wire form.
    #[test]
    fn the_split_and_the_unequip_are_read_from_their_rows() {
        let mut split = vec![0x75, 0x80];
        split.extend_from_slice(&93u32.to_le_bytes());
        split.extend_from_slice(&2u32.to_le_bytes());
        split.extend_from_slice(&44u16.to_le_bytes());
        split.push(5);
        assert_eq!(item_split(&split), Some((93, 2, 44, 5)));
        assert_eq!(item_unequip(&[0x4F, 0x80, 4, 46, 0, 3]), Some((4, 46, 3)));
    }
}

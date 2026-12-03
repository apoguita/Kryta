//! What a character holds and wears: reading it for a load, moving, splitting, joining, wearing,
//! taking off, destroying, dropping and picking up an item, and how a worn piece is displayed.
//!
//! One of the rules of play the world offers (`docs/port/26-simulation-contract.md`): a handler reads
//! the message, asks, and writes the answer. The behaviours are their sources' and each cites its
//! own. Every operation still runs on the caller's thread and talks to the database as it goes.
//!
//! **What each operation answers is decided here, before anything is written**: a `plan_` function
//! takes the character's rows and states the writes and the [`ItemTold`] list, so the answer a recorded
//! situation gets can be checked against the recording with no database
//! (`docs/evidence/recordings-2026-12-02/items-and-movement.md`, tests 6-11). The world applies the
//! writes and hands the handler the list.

use common::logging::LogLevel;

use crate::characters::{DatabaseCharacters, HeldItem};
use crate::creation::{Bag, WornSlot};
use crate::world::players::Note;
use crate::world::{MapEntry, World};

/// One thing a client is told about its own items, in the order it is told.
#[derive(Debug, Clone, PartialEq)]
pub enum ItemTold {
    /// `0x013E`: an item is put at a place - an item that is new to the bag, or one put back where it
    /// really is after a refused move.
    Added {
        /// The item.
        item: u32,
        /// Its bag.
        bag: u16,
        /// Its slot.
        slot: u8,
    },
    /// `0x014B`: an item the client holds moves to an empty place.
    Moved {
        /// The item.
        item: u32,
        /// Its bag.
        bag: u16,
        /// Its slot.
        slot: u8,
    },
    /// `0x014D`: an item leaves the client's model.
    Removed {
        /// The item.
        item: u32,
    },
    /// `0x0139`: a stack's new quantity.
    Quantity {
        /// The stack.
        item: u32,
        /// What it now holds.
        quantity: u32,
    },
    /// `0x0152`: two items exchange their places.
    Swapped {
        /// The item named first.
        first: u32,
        /// The item named second.
        second: u32,
    },
    /// `0x0162` or `0x0161`: a new item's record, before it is put anywhere.
    Created {
        /// The whole item.
        item: HeldItem,
    },
    /// `0x006F`: one position of the body's visual list, and the item drawn there (0 for none).
    WornSlot {
        /// The position in the nine-dword visual list.
        position: u8,
        /// The item, or 0.
        item: u32,
    },
}

/// One write an operation makes to the character's rows.
#[derive(Debug, Clone, PartialEq)]
pub enum ItemWrite {
    /// The item is put at a bag slot.
    Place {
        /// The item.
        item: u32,
        /// Its bag.
        bag: u16,
        /// Its slot.
        slot: u8,
    },
    /// The stack holds `quantity`.
    Quantity {
        /// The stack.
        item: u32,
        /// What it now holds.
        quantity: u32,
    },
    /// The row is gone.
    Remove {
        /// The item.
        item: u32,
    },
    /// A new row.
    Insert {
        /// The whole item, where it sits.
        item: HeldItem,
    },
}

/// What an operation will do: the writes, what the client is told, and what there is to say.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ItemPlan {
    /// The writes, in order.
    pub writes: Vec<ItemWrite>,
    /// What the client is told, in order.
    pub told: Vec<ItemTold>,
    /// What happened, for the log.
    pub notes: Vec<Note>,
}

impl ItemPlan {
    fn refused(note: String) -> Self {
        Self {
            notes: vec![(LogLevel::Debug, note)],
            ..Self::default()
        }
    }
}

/// What an item operation did: what the client is told, the worn list when a drag changed it, and
/// what there is to say.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ItemsChanged {
    /// What the client is told, in order.
    pub told: Vec<ItemTold>,
    /// The nine ids the body is drawn wearing, when a drag into or out of the equipped bag changed the
    /// worn set: what is hidden on this kind of map is already taken off it.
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
#[derive(Debug, Clone, PartialEq)]
pub enum Dropped {
    /// The whole stack left the bag: the item, as it was, which now lies on the ground.
    Whole(HeldItem),
    /// Part of a stack was asked for. No recording shows what the retail server answers a part-stack
    /// drop with (`items-and-movement.md`, test 9 step 4 and question 7), so nothing is done.
    PartOfAStack {
        /// What the stack holds.
        quantity: u32,
    },
    /// The character does not carry that item, or not that many.
    NotCarried,
    /// The map is an outpost, where nothing can be dropped (`docs/game-rules.md`, R114).
    RefusedInOutpost,
}

/// What a pickup did (`World::pick_up`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PickedUp {
    /// The item is in the bags again, under its own id, at this place.
    Placed {
        /// Its bag.
        bag: u16,
        /// Its slot.
        slot: u8,
    },
    /// No carrying slot is free: the item stays on the ground.
    NoRoom,
    /// The character already holds an item under that id, so it cannot hold this one under it too.
    IdTaken,
}

/// `ItemType_Materials` and the like stack when the item's data flag `0x80000` is set: the client caps
/// a purchase at 250 under that flag and at 10 without it (`docs/game-rules.md` E202). The retail
/// material that merged carried it (`recordings/client/feature/items/move-split-merge.jsonl` seq 94,
/// flags `0x20080221`).
pub const STACKABLE_FLAG: u32 = 0x0008_0000;

/// The most one stack holds: a limit the client itself enforces (`docs/game-rules.md` E56, "250 per
/// stack"; E50, a drop's quantity "1..250, which is exactly the stack ceiling").
pub const STACK_LIMIT: u32 = 250;

/// Whether two rows are stacks of one item: both stack (`STACKABLE_FLAG`) and every field of the
/// definition is the same.
fn same_stackable_item(a: &HeldItem, b: &HeldItem) -> bool {
    a.flags & STACKABLE_FLAG != 0
        && a.file_id == b.file_id
        && a.item_type == b.item_type
        && a.dye_tint == b.dye_tint
        && a.dye_colors == b.dye_colors
        && a.materials == b.materials
        && a.unk1 == b.unk1
        && a.flags == b.flags
        && a.value == b.value
        && a.model_id == b.model_id
        && a.profession == b.profession
        && a.name == b.name
        && a.modifiers == b.modifiers
}

/// The bag a character wears things in, among `bags`.
fn equipped_bag_of(bags: &[Bag]) -> Option<&Bag> {
    bags.iter()
        .find(|bag| bag.model == crate::characters::EQUIPPED_ITEMS_MODEL)
}

/// Whether a worn piece at this visual position is redrawn with `0x006F` on its own client.
///
/// The retail server sent it for every armour change, in an outpost and an explorable
/// (`recordings/client/feature/items/equip-swap.jsonl` seq 82, 133, 181;
/// `equip-swap-explorable.jsonl` seq 110), and for the weapon (position 0) **only in the explorable**
/// (`equip-swap-explorable.jsonl` seq 65 against `equip-swap.jsonl` seq 41-45, which carry none). An
/// off-hand was in neither recording; it is drawn as the armour is.
pub fn redrawn_on_own_client(position: u8, explorable: bool) -> bool {
    position != 0 || explorable
}

/// A drag (`GAME_CMSG_ITEM_MOVE`, `0x8072`) of `item` onto `(bag, slot)`.
///
/// - To an empty cell: the item moves, told with `0x014B`
///   (`recordings/client/feature/items/move-split-merge.jsonl` seq 22-23).
/// - Onto a stack of the same item: the dragged stack is **removed** and the one dropped on holds the
///   sum - `0x014D` for the dragged, `0x0139` for the other (seq 135-137).
/// - Onto any other item: the two exchange places, told with one `0x0152` naming the dragged item
///   first (seq 194-195).
///
/// What no recording shows is refused the way ASURA refuses a move
/// (`ASURA/crates/asura-world/src/item.rs:255-312`): the item is put back where it really is with
/// `0x013E`. That is a bag that does not exist, a slot outside it, a merge past [`STACK_LIMIT`], and a
/// merge or exchange with an item in the equipped bag (an equip has its own message).
pub fn plan_move(held: &[HeldItem], bags: &[Bag], item_id: u32, bag_id: u16, slot: u8) -> ItemPlan {
    let Some(item) = held.iter().find(|row| row.item_id == item_id) else {
        return ItemPlan::refused(format!("item {item_id} is not the character's; nothing moves."));
    };
    let here = (item.bag_id, item.slot);
    if here == (bag_id, slot) {
        return ItemPlan::default();
    }
    let put_back = |reason: String| ItemPlan {
        told: vec![ItemTold::Added {
            item: item_id,
            bag: here.0,
            slot: here.1,
        }],
        notes: vec![(LogLevel::Debug, reason)],
        ..ItemPlan::default()
    };
    let Some(bag) = bags.iter().find(|bag| bag.id == bag_id) else {
        return put_back(format!("item {item_id} to bag {bag_id} refused: no such bag."));
    };
    if slot >= bag.slots {
        return put_back(format!(
            "item {item_id} to bag {bag_id} slot {slot} refused: the bag has {} slots.",
            bag.slots
        ));
    }
    let Some(occupant) = held
        .iter()
        .find(|row| row.bag_id == bag_id && row.slot == slot && row.item_id != item_id)
    else {
        return ItemPlan {
            writes: vec![ItemWrite::Place {
                item: item_id,
                bag: bag_id,
                slot,
            }],
            told: vec![ItemTold::Moved {
                item: item_id,
                bag: bag_id,
                slot,
            }],
            notes: vec![(
                LogLevel::Debug,
                format!("item {item_id} moved to bag {bag_id} slot {slot}."),
            )],
        };
    };
    let equipped = equipped_bag_of(bags).map(|bag| bag.id);
    if equipped == Some(bag_id) || equipped == Some(here.0) {
        return put_back(format!(
            "item {item_id} onto item {} refused: one of them is worn, and no recording shows a drag onto or out of a worn piece.",
            occupant.item_id
        ));
    }
    if same_stackable_item(item, occupant) {
        let sum = item.quantity.saturating_add(occupant.quantity);
        if sum > STACK_LIMIT {
            return put_back(format!(
                "stack {item_id} onto stack {} refused: {sum} is more than a stack holds ({STACK_LIMIT}), and no recording shows that merge.",
                occupant.item_id
            ));
        }
        return ItemPlan {
            writes: vec![
                ItemWrite::Remove { item: item_id },
                ItemWrite::Quantity {
                    item: occupant.item_id,
                    quantity: sum,
                },
            ],
            told: vec![
                ItemTold::Removed { item: item_id },
                ItemTold::Quantity {
                    item: occupant.item_id,
                    quantity: sum,
                },
            ],
            notes: vec![(
                LogLevel::Debug,
                format!(
                    "stack {item_id} joined stack {}, which now holds {sum}.",
                    occupant.item_id
                ),
            )],
        };
    }
    ItemPlan {
        writes: vec![
            ItemWrite::Place {
                item: item_id,
                bag: bag_id,
                slot,
            },
            ItemWrite::Place {
                item: occupant.item_id,
                bag: here.0,
                slot: here.1,
            },
        ],
        told: vec![ItemTold::Swapped {
            first: item_id,
            second: occupant.item_id,
        }],
        notes: vec![(
            LogLevel::Debug,
            format!(
                "item {item_id} and item {} exchanged places.",
                occupant.item_id
            ),
        )],
    }
}

/// Why a split (`GAME_CMSG_ITEM_SPLIT_STACK`, `0x8075`) cannot be done, or the stack it splits.
///
/// No recording shows a refused split, so a refusal sends nothing; the cases are the ones the message
/// itself can get wrong: an item that is not the character's, a count that leaves nothing on either
/// side, and a cell that does not exist or is not empty.
pub fn split_source<'a>(
    held: &'a [HeldItem],
    bags: &[Bag],
    item_id: u32,
    count: u32,
    bag_id: u16,
    slot: u8,
) -> Result<&'a HeldItem, String> {
    let Some(item) = held.iter().find(|row| row.item_id == item_id) else {
        return Err(format!("item {item_id} is not the character's"));
    };
    if count == 0 || count >= item.quantity {
        return Err(format!(
            "a split of {count} off a stack of {} leaves nothing on one side",
            item.quantity
        ));
    }
    let Some(bag) = bags.iter().find(|bag| bag.id == bag_id) else {
        return Err(format!("bag {bag_id} does not exist"));
    };
    if slot >= bag.slots || equipped_bag_of(bags).map(|bag| bag.id) == Some(bag_id) {
        return Err(format!("bag {bag_id} slot {slot} is not a carrying cell"));
    }
    if held.iter().any(|row| row.bag_id == bag_id && row.slot == slot) {
        return Err(format!("bag {bag_id} slot {slot} is not empty"));
    }
    Ok(item)
}

/// A split of `count` off a stack into an empty cell, the new stack taking `new_id`.
///
/// The retail answer (`recordings/client/feature/items/move-split-merge.jsonl` seq 90-95, and
/// `pickup-full-inventory.jsonl` seq 101-104): the stack's new quantity (`0x0139`), the new stack's
/// record - the same item, its own id, the split-off quantity - and its placement with `0x013E`.
pub fn plan_split(source: &HeldItem, count: u32, bag_id: u16, slot: u8, new_id: u32) -> ItemPlan {
    let remaining = source.quantity - count;
    let new = HeldItem {
        item_id: new_id,
        bag_id,
        slot,
        quantity: count,
        ..source.clone()
    };
    ItemPlan {
        writes: vec![
            ItemWrite::Quantity {
                item: source.item_id,
                quantity: remaining,
            },
            ItemWrite::Insert { item: new.clone() },
        ],
        told: vec![
            ItemTold::Quantity {
                item: source.item_id,
                quantity: remaining,
            },
            ItemTold::Created { item: new },
            ItemTold::Added {
                item: new_id,
                bag: bag_id,
                slot,
            },
        ],
        notes: vec![(
            LogLevel::Debug,
            format!(
                "{count} split off stack {} ({remaining} left) as item {new_id} in bag {bag_id} slot {slot}.",
                source.item_id
            ),
        )],
    }
}

/// A destroy the client has already confirmed (`GAME_CMSG_ITEM_DESTROY`, `0x8069`): the row is deleted
/// and the answer is `0x014D` alone (`recordings/client/feature/items/drop-and-destroy-outpost.jsonl`
/// seq 126-127; aeratemark's `answer_destroy_item`,
/// `research/Kryta-aeratemark/game/src/Handlers/ItemHandler.rs:316`). An item that is not the
/// character's is answered with nothing.
pub fn plan_destroy(held: &[HeldItem], item_id: u32) -> ItemPlan {
    if !held.iter().any(|row| row.item_id == item_id) {
        return ItemPlan::refused(format!(
            "a destroy names item {item_id}, which is not the character's; nothing is sent."
        ));
    }
    ItemPlan {
        writes: vec![ItemWrite::Remove { item: item_id }],
        told: vec![ItemTold::Removed { item: item_id }],
        notes: vec![(LogLevel::Debug, format!("item {item_id} destroyed."))],
    }
}

/// An equip (`GAME_CMSG_EQUIP_ITEM`, `0x8030`) of `item` into the equipped cell `(bag, slot)` its kind
/// is worn in, the piece at visual `position`.
///
/// - Onto a worn piece: the two exchange places - the old piece goes to the **cell the new one came
///   from** - told with one `0x0152` naming the worn piece first
///   (`recordings/client/feature/items/equip-swap.jsonl` seq 42 and 81; `equip-swap-explorable.jsonl`
///   seq 64 and 109).
/// - Into an empty cell: `0x014B` to it (`equip-swap.jsonl` seq 180).
///
/// Then `0x006F` for the piece's visual position, where [`redrawn_on_own_client`] says so
/// (`equip-swap.jsonl` seq 82, 181; `equip-swap-explorable.jsonl` seq 65, 110).
pub fn plan_equip(
    held: &[HeldItem],
    item_id: u32,
    (bag_id, slot): (u16, u8),
    position: Option<u8>,
    explorable: bool,
) -> ItemPlan {
    let Some(item) = held.iter().find(|row| row.item_id == item_id) else {
        return ItemPlan::refused(format!("item {item_id} is not the character's, so it cannot be worn."));
    };
    let here = (item.bag_id, item.slot);
    if here == (bag_id, slot) {
        return ItemPlan::default();
    }
    let mut plan = match held
        .iter()
        .find(|row| row.bag_id == bag_id && row.slot == slot && row.item_id != item_id)
    {
        Some(worn) => ItemPlan {
            writes: vec![
                ItemWrite::Place {
                    item: item_id,
                    bag: bag_id,
                    slot,
                },
                ItemWrite::Place {
                    item: worn.item_id,
                    bag: here.0,
                    slot: here.1,
                },
            ],
            told: vec![ItemTold::Swapped {
                first: worn.item_id,
                second: item_id,
            }],
            notes: vec![(
                LogLevel::Debug,
                format!(
                    "item {item_id} worn in equipped slot {slot}; item {} taken off to bag {} slot {}.",
                    worn.item_id, here.0, here.1
                ),
            )],
        },
        None => ItemPlan {
            writes: vec![ItemWrite::Place {
                item: item_id,
                bag: bag_id,
                slot,
            }],
            told: vec![ItemTold::Moved {
                item: item_id,
                bag: bag_id,
                slot,
            }],
            notes: vec![(
                LogLevel::Debug,
                format!("item {item_id} worn in the empty equipped slot {slot}."),
            )],
        },
    };
    if let Some(position) = position
        && redrawn_on_own_client(position, explorable)
    {
        plan.told.push(ItemTold::WornSlot {
            position,
            item: item_id,
        });
    }
    plan
}

/// An unequip (`GAME_CMSG_UNEQUIP_ITEM`, `0x804F`, `[equipped slot: Byte, bag: Word, slot: Byte]`) of
/// the piece worn in `equipped_slot` to the empty cell the client names.
///
/// The retail answer (`recordings/client/feature/items/equip-swap.jsonl` seq 131-133): `0x014B` to that
/// cell, then `0x006F` with 0 at the piece's visual position (where [`redrawn_on_own_client`] says
/// so). A cell that does not exist or is not empty is refused the way aeratemark's fork refuses it
/// (`research/Kryta-aeratemark/game/src/Handlers/ItemHandler.rs:278-299`): the piece is put back in
/// its equipped cell with `0x014B`. Nothing worn there is answered with nothing.
pub fn plan_unequip(
    held: &[HeldItem],
    bags: &[Bag],
    worn_slots: &[WornSlot],
    equipped_slot: u8,
    (bag_id, slot): (u16, u8),
    explorable: bool,
) -> ItemPlan {
    let Some(equipped) = equipped_bag_of(bags) else {
        return ItemPlan::refused("the content names no equipped bag; nothing is worn.".to_string());
    };
    let Some(worn) = held
        .iter()
        .find(|row| row.bag_id == equipped.id && row.slot == equipped_slot)
    else {
        return ItemPlan::refused(format!(
            "an unequip names equipped slot {equipped_slot}, where nothing is worn."
        ));
    };
    let free = bags
        .iter()
        .find(|bag| bag.id == bag_id)
        .is_some_and(|bag| slot < bag.slots && bag.id != equipped.id)
        && !held.iter().any(|row| row.bag_id == bag_id && row.slot == slot);
    if !free {
        return ItemPlan {
            told: vec![ItemTold::Moved {
                item: worn.item_id,
                bag: equipped.id,
                slot: equipped_slot,
            }],
            notes: vec![(
                LogLevel::Debug,
                format!(
                    "item {} to bag {bag_id} slot {slot} refused: not an empty carrying cell; it stays worn.",
                    worn.item_id
                ),
            )],
            ..ItemPlan::default()
        };
    }
    let mut plan = ItemPlan {
        writes: vec![ItemWrite::Place {
            item: worn.item_id,
            bag: bag_id,
            slot,
        }],
        told: vec![ItemTold::Moved {
            item: worn.item_id,
            bag: bag_id,
            slot,
        }],
        notes: vec![(
            LogLevel::Debug,
            format!(
                "item {} taken off equipped slot {equipped_slot} to bag {bag_id} slot {slot}.",
                worn.item_id
            ),
        )],
    };
    if let Some(position) = crate::creation::wire_slot(worn_slots, worn.item_type)
        && redrawn_on_own_client(position, explorable)
    {
        plan.told.push(ItemTold::WornSlot { position, item: 0 });
    }
    plan
}

/// A drop of `count` of `item` (`GAME_CMSG_DROP_ITEM`, `0x802C`), decided on the rows.
///
/// Only **the whole stack** leaves: both recorded drops carried the stack's own quantity and were
/// answered by removing the record (`recordings/client/feature/items/ground-explorable.jsonl` seq 59-60,
/// a single item; seq 1175-1176, a stack of four whose line names four). What a drop of part of a
/// stack is answered with is not recorded (`items-and-movement.md`, question 7), so it is not done.
/// Only a carried item can be dropped (ASURA's `find_in_carrying_bags`,
/// `research/ASURA_testfork/crates/asura-world/src/item.rs:198`).
pub fn plan_drop(held: &[HeldItem], bags: &[Bag], item_id: u32, count: u32) -> Dropped {
    let equipped = equipped_bag_of(bags).map(|bag| bag.id);
    let Some(item) = held
        .iter()
        .find(|row| row.item_id == item_id && Some(row.bag_id) != equipped)
    else {
        return Dropped::NotCarried;
    };
    if count == 0 || count > item.quantity {
        return Dropped::NotCarried;
    }
    if count < item.quantity {
        return Dropped::PartOfAStack {
            quantity: item.quantity,
        };
    }
    Dropped::Whole(item.clone())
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

    /// Apply a plan's writes, in order, and answer what the client is told. A write that fails stops
    /// the rest and is said; what was told up to then is not sent, because the rows did not follow it.
    fn apply(&self, characters: &DatabaseCharacters, uuid: &str, plan: ItemPlan) -> ItemsChanged {
        let mut changed = ItemsChanged {
            notes: plan.notes,
            ..ItemsChanged::default()
        };
        for write in &plan.writes {
            let done = match write {
                ItemWrite::Place { item, bag, slot } => characters.place_item(uuid, *item, *bag, *slot),
                ItemWrite::Quantity { item, quantity } => {
                    characters.set_quantity(uuid, *item, *quantity)
                }
                ItemWrite::Remove { item } => characters.remove_item(uuid, *item),
                ItemWrite::Insert { item } => characters.insert_item(uuid, item),
            };
            match done {
                Ok(true) => {}
                Ok(false) => {
                    changed.notes.push((
                        LogLevel::Warn,
                        format!("{write:?} found no row of the character's; nothing is told."),
                    ));
                    return changed;
                }
                Err(error) => {
                    changed.notes.push((
                        LogLevel::Warn,
                        format!("{write:?} could not be written: {error}; nothing is told."),
                    ));
                    return changed;
                }
            }
        }
        changed.told = plan.told;
        changed
    }

    /// The character's rows, or the reason they cannot be read as a note.
    fn held_rows(
        characters: &DatabaseCharacters,
        uuid: &str,
    ) -> Result<Vec<HeldItem>, ItemsChanged> {
        characters.items_of(uuid).map_err(|error| ItemsChanged {
            notes: vec![(
                LogLevel::Warn,
                format!("the character's items cannot be read: {error}"),
            )],
            ..ItemsChanged::default()
        })
    }

    /// A character moves one of its items to a bag and slot (`GAME_CMSG_ITEM_MOVE`, `0x8072`): what
    /// [`plan_move`] decides. The worn list is told again when the drag changed the equipped set, as
    /// ASURA tells it (`ASURA/crates/asura-world/src/item.rs:255-312`). `None` when this world has no
    /// character database.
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
        let held = match Self::held_rows(&characters, &uuid) {
            Ok(held) => held,
            Err(changed) => return Some(changed),
        };
        let before = characters.equipped_item_ids(&uuid, &bags).unwrap_or([0u32; 9]);
        let mut changed = self.apply(
            &characters,
            &uuid,
            plan_move(&held, &bags, item_id, bag_id, slot),
        );
        if characters.equipped_item_ids(&uuid, &bags).unwrap_or(before) != before {
            changed.worn = Some(self.worn_on(&characters, &uuid, map));
        }
        Some(changed)
    }

    /// A character splits `count` off a stack into an empty cell (`GAME_CMSG_ITEM_SPLIT_STACK`,
    /// `0x8075`): [`split_source`] and [`plan_split`], the new stack's id drawn only once the split
    /// is one that can be done. `None` when this world has no character database.
    pub fn split_item(
        &self,
        character: &[u8; 16],
        item_id: u32,
        count: u32,
        bag_id: u16,
        slot: u8,
    ) -> Option<ItemsChanged> {
        let characters = self.characters()?;
        let uuid = crate::characters::uuid_text(character);
        let bags = crate::creation::bags(self.creation()).to_vec();
        let held = match Self::held_rows(&characters, &uuid) {
            Ok(held) => held,
            Err(changed) => return Some(changed),
        };
        let source = match split_source(&held, &bags, item_id, count, bag_id, slot) {
            Ok(source) => source,
            Err(reason) => {
                return Some(ItemsChanged {
                    notes: vec![(
                        LogLevel::Debug,
                        format!("a split of {count} off item {item_id} to bag {bag_id} slot {slot} refused: {reason}; nothing is sent."),
                    )],
                    ..ItemsChanged::default()
                });
            }
        };
        let new_id = match characters.allocate_item_id() {
            Ok(id) => id,
            Err(error) => {
                return Some(ItemsChanged {
                    notes: vec![(
                        LogLevel::Warn,
                        format!("the split's new item id could not be drawn: {error}"),
                    )],
                    ..ItemsChanged::default()
                });
            }
        };
        Some(self.apply(
            &characters,
            &uuid,
            plan_split(source, count, bag_id, slot, new_id),
        ))
    }

    /// A character destroys one of its items (`GAME_CMSG_ITEM_DESTROY`, `0x8069`): [`plan_destroy`].
    /// `None` when this world has no character database.
    pub fn destroy_item(&self, character: &[u8; 16], item_id: u32) -> Option<ItemsChanged> {
        let characters = self.characters()?;
        let uuid = crate::characters::uuid_text(character);
        let held = match Self::held_rows(&characters, &uuid) {
            Ok(held) => held,
            Err(changed) => return Some(changed),
        };
        Some(self.apply(&characters, &uuid, plan_destroy(&held, item_id)))
    }

    /// A character wears one of its items (`GAME_CMSG_EQUIP_ITEM`, `0x8030`).
    ///
    /// Where it is worn is the noun's decision (`Characters/Equipping.rs`, `equip_place`, ASURA's first
    /// refusals, `ASURA/crates/asura-world/src/item.rs:314-436`); what is written and told is
    /// [`plan_equip`]'s, the retail server's. `None` when this world has no character database.
    pub fn equip_item(&self, character: &[u8; 16], map: &MapEntry, item_id: u32) -> Option<ItemsChanged> {
        let characters = self.characters()?;
        let uuid = crate::characters::uuid_text(character);
        let held = match Self::held_rows(&characters, &uuid) {
            Ok(held) => held,
            Err(changed) => return Some(changed),
        };
        // The noun answers where it would be worn, or why it cannot be.
        let place = crate::characters::equip_place(
            &held,
            self.templates(),
            crate::creation::equipped_bag(self.creation()),
            self.creation().worn(),
            item_id,
        );
        let place = match place {
            Ok(place) => place,
            Err(refusal) => {
                let note = match refusal {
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
                };
                return Some(ItemsChanged {
                    notes: vec![note],
                    ..ItemsChanged::default()
                });
            }
        };
        let position = held
            .iter()
            .find(|row| row.item_id == item_id)
            .and_then(|row| crate::creation::wire_slot(self.creation().worn(), row.item_type));
        let explorable = map.kind == Some(crate::world::map_kind::EXPLORABLE);
        Some(self.apply(
            &characters,
            &uuid,
            plan_equip(&held, item_id, place, position, explorable),
        ))
    }

    /// A character takes off the piece worn in `equipped_slot`, to the cell it names
    /// (`GAME_CMSG_UNEQUIP_ITEM`, `0x804F`): [`plan_unequip`]. `None` when this world has no character
    /// database.
    pub fn unequip_item(
        &self,
        character: &[u8; 16],
        map: &MapEntry,
        equipped_slot: u8,
        bag_id: u16,
        slot: u8,
    ) -> Option<ItemsChanged> {
        let characters = self.characters()?;
        let uuid = crate::characters::uuid_text(character);
        let bags = crate::creation::bags(self.creation()).to_vec();
        let held = match Self::held_rows(&characters, &uuid) {
            Ok(held) => held,
            Err(changed) => return Some(changed),
        };
        let explorable = map.kind == Some(crate::world::map_kind::EXPLORABLE);
        Some(self.apply(
            &characters,
            &uuid,
            plan_unequip(
                &held,
                &bags,
                self.creation().worn(),
                equipped_slot,
                (bag_id, slot),
                explorable,
            ),
        ))
    }

    /// A character drops `count` of an item (`GAME_CMSG_DROP_ITEM`, `0x802C`): [`plan_drop`], and the
    /// row deleted when the whole stack leaves. What lies on the ground is the caller's to keep (the
    /// running copy's, `Districts/Ground.rs`).
    ///
    /// **An item cannot be dropped in an outpost** (`docs/game-rules.md`, R114): the retail client never
    /// sends a drop there (`recordings/client/feature/items/drop-and-destroy-outpost.jsonl`, step 1) and
    /// one that arrives is refused before the database is asked anything.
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
        let uuid = crate::characters::uuid_text(character);
        let bags = crate::creation::bags(self.creation()).to_vec();
        let held = match characters.items_of(&uuid) {
            Ok(held) => held,
            Err(error) => return Some(Err(error)),
        };
        let dropped = plan_drop(&held, &bags, item_id, count);
        if let Dropped::Whole(item) = &dropped {
            match characters.remove_item(&uuid, item.item_id) {
                Ok(true) => {}
                Ok(false) => return Some(Ok(Dropped::NotCarried)),
                Err(error) => return Some(Err(error)),
            }
        }
        Some(Ok(dropped))
    }

    /// A character picks up an item lying on the ground: back into the first free carrying slot,
    /// **under its own id** (`recordings/client/feature/items/ground-explorable.jsonl` seq 1088-1089:
    /// `0x0159 [224, ...]` then `0x013E [1, 224, 2, 0]`). The slot is ASURA's first free carrying slot
    /// (`DatabaseCharacters::first_free_carrying_slot`). With none free the item stays where it is
    /// (`pickup-full-inventory.jsonl` seq 130-148). `None` when this world has no character database.
    pub fn pick_up(&self, character: &[u8; 16], item: &HeldItem) -> Option<Result<PickedUp, String>> {
        let characters = self.characters()?;
        let uuid = crate::characters::uuid_text(character);
        let bags = crate::creation::bags(self.creation()).to_vec();
        let held = match characters.items_of(&uuid) {
            Ok(held) => held,
            Err(error) => return Some(Err(error)),
        };
        if held.iter().any(|row| row.item_id == item.item_id) {
            return Some(Ok(PickedUp::IdTaken));
        }
        let place = match characters.first_free_carrying_slot(&uuid, &bags) {
            Ok(Some(place)) => place,
            Ok(None) => return Some(Ok(PickedUp::NoRoom)),
            Err(error) => return Some(Err(error)),
        };
        let row = HeldItem {
            bag_id: place.0,
            slot: place.1,
            ..item.clone()
        };
        Some(match characters.insert_item(&uuid, &row) {
            Ok(_) => Ok(PickedUp::Placed {
                bag: place.0,
                slot: place.1,
            }),
            Err(error) => Err(error),
        })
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

//! `game/Items/` - what a character holds and wears.
//!
//! No reference directory: the reference keeps an item under `src/server/game/Entities/Item/` and a
//! player's inventory inside `Entities/Player/`. Here items are a noun of their own (owner,
//! 2026-11-29: "items belong in items, not to an agent").
//!
//! `Rules.rs` holds the operations the world offers about items. The statements they run are
//! `game/src/Characters/Repository.rs`'s and the definitions are `game/src/DataStores/`'s, as before.

#[path = "Rules.rs"]
pub mod rules;

#[path = "Settings.rs"]
pub mod settings;

pub use rules::{DisplayModeChanged, Dropped, ItemTold, ItemsChanged, PickedUp};
pub use settings::{ITEMS_FILE, ItemSettings};

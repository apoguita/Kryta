//! `game/Skills/` - the reference's `src/server/game/Spells/` (16 files).
//!
//! Renamed: the reference calls this directory `Spells/`.
//!
//! What is here now (`docs/port/28-skill-system.md`):
//!
//! - `Record.rs`: one skill as its JSON file states it - the client's record, what the skill does,
//!   and when a body uses it.
//! - `Catalog.rs`: every skill of a world, read once from the flavor's `World/skills/` tree.
//! - `Categories.rs`: the questions a pack categorises its skills by, and the answers each allows,
//!   from the pack's `categories.json`.
//! - `Factory.rs`: what can be worked out from a record alone - its amounts at a rank and the kind
//!   of cast it is. Casting, combat and what a client is sent are not here and are not designed.

#[path = "Catalog.rs"]
pub mod catalog;
#[path = "Categories.rs"]
pub mod categories;
#[path = "Factory.rs"]
pub mod factory;
#[path = "Record.rs"]
pub mod record;

pub use catalog::Catalog;
pub use categories::{Answer, Categories, Question};
pub use record::{
    Conditions, Coordination, Effect, Nature, Skill, SkillError, SkillType, TargetAllegiance, Text,
    Usage,
};

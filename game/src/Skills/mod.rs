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
//! - `Does.rs`: what a skill does, in the terms of the mechanics model.
//! - `Terms.rs`: the terms a pack's skills are written in, from the pack's `terms.json`.
//! - `Factory.rs`: what can be worked out from a record alone - its amounts at a rank and the kind
//!   of cast it is.
//! - `Spell.rs`: a player using one of its own skills - the checks, the cast's steps and the
//!   recharges, with the retail recordings' messages. Attack skills and combat are not here.

#[path = "Catalog.rs"]
pub mod catalog;
#[path = "Categories.rs"]
pub mod categories;
#[path = "Does.rs"]
pub mod does;
#[path = "Factory.rs"]
pub mod factory;
#[path = "Record.rs"]
pub mod record;
#[path = "Spell.rs"]
pub mod spell;
#[path = "Terms.rs"]
pub mod terms;

pub use catalog::Catalog;
pub use categories::{Answer, Categories, Question};
pub use does::{Change, Clause, Does, Lasting, Part, PartKind, Rule, Source, Term};
pub use record::{
    Conditions, Coordination, Effect, Nature, Skill, SkillError, SkillType, TargetAllegiance, Text,
    Usage,
};
pub use terms::{TermDefinition, Terms};

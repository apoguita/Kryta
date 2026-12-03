//! `game/Combat/` - the reference's `src/server/game/Combat/` (4 files).
//!
//! A player's attack on the map's NPCs, as the retail recordings of 2026-12-02 show it
//! (`docs/evidence/recordings-2026-12-02/isle-attacks-and-skill.md`): the numbers it runs by
//! (`Rules.rs`), the one function a swing's damage comes from (`Damage.rs`), and a running copy's
//! fights - the swings, the NPC's death, return and regeneration, and the Master of Damage's test
//! (`Fight.rs`). The copy holds one [`Fight`] and hands it its bodies (`game/Districts/Fighting.rs`).

#[path = "Damage.rs"]
pub mod damage;

#[path = "Fight.rs"]
pub mod fight;

#[path = "Rules.rs"]
pub mod rules;

pub use damage::{Missing, Swing, SwingAsk};
pub use fight::{Attacker, Audience, Delivery, Fight, NpcInfo, Refused};
pub use rules::{COMBAT_FILE, CombatRules, NPC_COMBAT_FILE, NpcCombat};

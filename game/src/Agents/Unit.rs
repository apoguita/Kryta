//! A body's health and energy: the part of AzerothCore's `Unit` that holds them.
//!
//! AzerothCore: `src/server/game/Entities/Unit/Unit.{h,cpp}`. A unit holds its current and maximum
//! health (`UNIT_FIELD_HEALTH`, `UNIT_FIELD_MAXHEALTH`) and, for each power, its current and maximum
//! (`UNIT_FIELD_POWER1..`, `UNIT_FIELD_MAXPOWER1..`), and nothing writes them except six functions:
//! `SetHealth`, `SetMaxHealth`, `ModifyHealth` (`Unit.cpp:11953`, `:12003`, `:10725`) and `SetPower`,
//! `SetMaxPower`, `ModifyPower` (`Unit.cpp:12041`, `:12092`, `:10783`). The same is true here: the
//! fields are private and those six are the only doors.
//!
//! Guild Wars has one power, energy. Where its rules differ from AzerothCore's, the Guild Wars rule
//! is the one kept, quoted from the wiki (`docs/evidence/mechanics-inventory/body-values.md`):
//!
//! - **Current follows a change of maximum.** "Any effects that increase or decrease maximum health
//!   temporarily also have an effect on that character's current health. For instance, if a character
//!   has 400 of 500 health, and switches to shield with an of Fortitude suffix, then that character
//!   will have 430 of 530 health." (entry 2). AzerothCore's `SetMaxHealth` only cuts current down to a
//!   lower maximum. Energy the same: "Anything that changes maximum energy will also have an effect on
//!   current energy" (entry 6).
//! - **Maximum health is never below 1, and a drop of it never brings current health below 1.** "a
//!   character cannot decrease their maximum health below 1, and decreases in maximum health will
//!   never reduce current health below 1." (entry 2). AzerothCore's `SetMaxHealth` has the first half
//!   (`if (!val) val = 1;`).
//! - **Energy can be below 0.** "it is possible for characters to have negative energy, although the
//!   UI will still indicate 0 energy. Energy will continue to regenerate at the same rate while it is
//!   below 0." (entry 6). And maximum energy too: overcast "can reduce your maximum energy below zero"
//!   (entry 9). AzerothCore's powers are unsigned.
//!
//! A body at 0 health is left at 0 by a change of its maximum: AzerothCore's `SetHealth` keeps a unit
//! that has just died at 0 (`Unit.cpp:11955-11956`), and a maximum that moves must not raise the dead.
//! Death itself is a later subject.
//!
//! **What a change marks.** AzerothCore's setters write an update field and mark it in the object's
//! update mask, and the map's next update sends what is marked (`Object::SetUInt32Value`,
//! `Object::BuildValuesUpdate`). Here the setters mark [`UnitChanges`] and the running copy's step
//! sends them (`Agents/mod.rs`, `Agent::values_update`). Regeneration does not mark current health or
//! energy: the client is told the rate and works the numbers out itself ("No message carries the
//! player's Health", `docs/evidence/recordings-2026-12-02/isle-conditions-torches-death.md`); a change
//! of the rate is what is marked.
//!
//! **Where the numbers come from.** [`Unit::init_stats_for_level`] is AzerothCore's
//! `Player::InitStatsForLevel`: maximum health from the level and maximum energy from the base, both
//! full, from the flavor's rules (`config/flavors/<flavor>/World/health-rules.json`,
//! `energy-rules.json`). What a body states on itself - armor, weapons, attributes - is added by those
//! subjects when they arrive. [`Unit::regenerate_all`] is `Player::RegenerateAll` (`Player.cpp:1801`):
//! the pips summed and capped, applied over the time passed, with natural health regeneration's clock.

use std::time::Duration;

use crate::globals::object_mgr::BodyRules;

/// What changed on a body since it was last told: AzerothCore's update mask over the unit fields.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct UnitChanges(u8);

impl UnitChanges {
    /// Current health was set (not by regeneration).
    pub const HEALTH: Self = Self(1);
    /// Maximum health.
    pub const MAX_HEALTH: Self = Self(2);
    /// Health regeneration in pips.
    pub const HEALTH_RATE: Self = Self(4);
    /// Current energy was set (not by regeneration).
    pub const ENERGY: Self = Self(8);
    /// Maximum energy.
    pub const MAX_ENERGY: Self = Self(16);
    /// Energy regeneration in pips.
    pub const ENERGY_RATE: Self = Self(32);

    /// Whether every bit of `other` is set.
    pub fn contains(self, other: Self) -> bool {
        self.0 & other.0 == other.0
    }

    /// Whether nothing changed.
    pub fn is_empty(self) -> bool {
        self.0 == 0
    }

    fn insert(&mut self, other: Self) {
        self.0 |= other.0;
    }
}

/// A body's health and energy.
#[derive(Debug, Clone, PartialEq)]
pub struct Unit {
    health: u32,
    max_health: u32,
    energy: i32,
    max_energy: i32,
    /// Health regeneration from every source but natural regeneration, in pips (none yet: effects are
    /// a later subject).
    health_regeneration: i32,
    /// Energy regeneration in pips: the rules' base, and what a body states on itself later.
    energy_regeneration: i32,
    /// The net pips the client was last told, so a change of the sum is what is marked.
    told_health_pips: i32,
    told_energy_pips: i32,
    /// What regeneration has gained or lost below a whole point, carried to the next step.
    health_remainder: f32,
    energy_remainder: f32,
    /// How long since the body last lost health: natural regeneration's clock (wiki, "has not lost
    /// health for 5 seconds", `docs/evidence/mechanics-inventory/body-values.md` entry 4).
    since_health_lost: Duration,
    changes: UnitChanges,
}

impl Default for Unit {
    /// A body before the rules have set it: maximum health at its floor of 1, full, and no energy.
    fn default() -> Self {
        Self {
            health: 1,
            max_health: 1,
            energy: 0,
            max_energy: 0,
            health_regeneration: 0,
            energy_regeneration: 0,
            told_health_pips: 0,
            told_energy_pips: 0,
            health_remainder: 0.0,
            energy_remainder: 0.0,
            since_health_lost: Duration::ZERO,
            changes: UnitChanges::default(),
        }
    }
}

impl Unit {
    /// Current health.
    pub fn health(&self) -> u32 {
        self.health
    }

    /// Maximum health.
    pub fn max_health(&self) -> u32 {
        self.max_health
    }

    /// Current energy; may be below 0.
    pub fn energy(&self) -> i32 {
        self.energy
    }

    /// Maximum energy; may be below 0.
    pub fn max_energy(&self) -> i32 {
        self.max_energy
    }

    /// Health regeneration in pips as the client was last told it: every source, natural regeneration
    /// included, capped.
    pub fn health_regeneration_pips(&self) -> i32 {
        self.told_health_pips
    }

    /// Energy regeneration in pips as the client was last told it.
    pub fn energy_regeneration_pips(&self) -> i32 {
        self.told_energy_pips
    }

    /// What changed since the last call, and nothing marked after it (`Object::ClearUpdateMask`).
    pub fn take_changes(&mut self) -> UnitChanges {
        std::mem::take(&mut self.changes)
    }

    /// A body's numbers for its level, full: AzerothCore's `Player::InitStatsForLevel` (`Player.cpp`,
    /// `SetCreateHealth`, `SetCreateMana`, then `SetFullHealth` and the power filled). Maximum health is
    /// the rules' base for the level and maximum energy the rules' base; energy regeneration is the
    /// rules' base pips. A level the rules do not state keeps the body's maximum health as it is and
    /// answers false.
    pub fn init_stats_for_level(&mut self, level: u32, rules: &BodyRules) -> bool {
        let known = match rules.health.base_health(level) {
            Some(health) => {
                self.set_max_health(health);
                true
            }
            None => false,
        };
        self.set_health(self.max_health);
        let energy = i32::try_from(rules.energy.base_maximum_energy).unwrap_or(i32::MAX);
        self.set_max_energy(energy);
        self.set_energy(energy);
        self.energy_regeneration =
            i32::try_from(rules.energy.base_regeneration_pips).unwrap_or(i32::MAX);
        self.health_regeneration = 0;
        self.health_remainder = 0.0;
        self.energy_remainder = 0.0;
        self.since_health_lost = Duration::ZERO;
        self.told_health_pips = 0;
        // The rate is told whether or not the bar is full: retail sends it at a full load and never again
        // while energy is spent and refills (`recordings/client/feature/vitals/retail-map-change.jsonl`
        // seq 888, the skill at 1131, nothing after).
        self.told_energy_pips = self.energy_regeneration.clamp(
            -(rules.energy.regeneration.degeneration_cap_pips as i32),
            rules.energy.regeneration.regeneration_cap_pips as i32,
        );
        self.changes.insert(UnitChanges::ENERGY_RATE);
        known
    }

    /// One step of regeneration over `diff`: AzerothCore's `Player::RegenerateAll` running
    /// `RegenerateHealth` and `Regenerate(power)` (`Player.cpp:1801`, `:1884`, `:2031`), with the
    /// flavor's pips in place of WoW's spirit.
    ///
    /// Health: the other sources' pips, plus natural regeneration when they come to +0 or better and the
    /// body is below full - "If the balance of all such conditions is +0 or better, you will gain
    /// automatic regeneration" (entry 4) - capped after the sum ("the cap is applied after all
    /// calculations are made"). Energy: its pips, capped. Each is applied as an amount per second, and
    /// what falls below a whole point waits for the next step. A change of either sum is marked.
    pub fn regenerate_all(&mut self, diff: Duration, rules: &BodyRules) {
        self.since_health_lost = self.since_health_lost.saturating_add(diff);
        let seconds = diff.as_secs_f32();

        let health = &rules.health;
        let natural = if self.health_regeneration >= 0 && self.health > 0 && self.health < self.max_health {
            natural_pips(self.since_health_lost, &health.natural_regeneration)
        } else {
            0
        };
        let health_pips = (self.health_regeneration + natural).clamp(
            -(health.regeneration.degeneration_cap_pips as i32),
            health.regeneration.regeneration_cap_pips as i32,
        );
        if health_pips == 0 || (health_pips > 0 && self.health >= self.max_health) || self.health == 0 {
            self.health_remainder = 0.0;
        } else {
            let amount =
                self.health_remainder + health_pips as f32 * health.regeneration.per_pip_per_second * seconds;
            let whole = amount.trunc();
            self.health_remainder = amount - whole;
            let value = (i64::from(self.health) + whole as i64).clamp(0, i64::from(self.max_health));
            if value < i64::from(self.health) {
                self.since_health_lost = Duration::ZERO;
            }
            self.health = value as u32;
        }
        if health_pips != self.told_health_pips {
            self.told_health_pips = health_pips;
            self.changes.insert(UnitChanges::HEALTH_RATE);
        }

        let energy = &rules.energy.regeneration;
        let energy_pips = self.energy_regeneration.clamp(
            -(energy.degeneration_cap_pips as i32),
            energy.regeneration_cap_pips as i32,
        );
        if energy_pips == 0 || (energy_pips > 0 && self.energy >= self.max_energy) {
            self.energy_remainder = 0.0;
        } else {
            let amount = self.energy_remainder + energy_pips as f32 * energy.per_pip_per_second * seconds;
            let whole = amount.trunc();
            self.energy_remainder = amount - whole;
            if whole != 0.0 {
                self.apply_energy(whole as i32);
            }
        }
        if energy_pips != self.told_energy_pips {
            self.told_energy_pips = energy_pips;
            self.changes.insert(UnitChanges::ENERGY_RATE);
        }
    }

    /// Put current health at a value, never above the maximum. A value below the current one is health
    /// lost, which restarts natural regeneration's clock.
    ///
    /// `Unit::SetHealth` (`Unit.cpp:11953-11966`): "if (maxHealth < val) val = maxHealth;".
    pub fn set_health(&mut self, value: u32) {
        let value = value.min(self.max_health);
        if value < self.health {
            self.since_health_lost = Duration::ZERO;
        }
        if value != self.health {
            self.changes.insert(UnitChanges::HEALTH);
        }
        self.health = value;
    }

    /// Change maximum health. Never below 1; current health moves by the same amount, never below 1
    /// while the body is alive, and never above the new maximum.
    ///
    /// `Unit::SetMaxHealth` (`Unit.cpp:12003-12039`) for the floor of 1 and the cut to a lower maximum;
    /// the wiki for current following the maximum (module comment).
    pub fn set_max_health(&mut self, value: u32) {
        let value = value.max(1);
        let change = i64::from(value) - i64::from(self.max_health);
        if change != 0 {
            self.changes.insert(UnitChanges::MAX_HEALTH);
        }
        self.max_health = value;
        if self.health == 0 {
            return;
        }
        let moved = (i64::from(self.health) + change).max(1);
        self.health = u32::try_from(moved)
            .unwrap_or(u32::MAX)
            .min(self.max_health);
    }

    /// Add or take health, and answer what actually changed. At 0 or below the body is at 0; a gain
    /// stops at the maximum.
    ///
    /// `Unit::ModifyHealth` (`Unit.cpp:10725-10756`), line for line: no change for 0; at or below 0,
    /// set 0 and answer minus what it had; below the maximum, set it; otherwise set the maximum unless
    /// it is already there.
    pub fn modify_health(&mut self, change: i32) -> i32 {
        if change == 0 {
            return 0;
        }
        let current = i64::from(self.health);
        let value = i64::from(change) + current;
        if value <= 0 {
            self.set_health(0);
            return -(current as i32);
        }
        let max = i64::from(self.max_health);
        if value < max {
            self.set_health(value as u32);
            (value - current) as i32
        } else if current != max {
            self.set_health(self.max_health);
            (max - current) as i32
        } else {
            0
        }
    }

    /// Put current energy at a value, never above the maximum.
    ///
    /// `Unit::SetPower` (`Unit.cpp:12041`, the clamp at `:12046-12048`): "if (maxPower < val) val = maxPower;".
    pub fn set_energy(&mut self, value: i32) {
        let value = value.min(self.max_energy);
        if value != self.energy {
            self.changes.insert(UnitChanges::ENERGY);
        }
        self.energy = value;
    }

    /// Change maximum energy; current energy moves by the same amount and may go below 0.
    ///
    /// `Unit::SetMaxPower` (`Unit.cpp:12092`) for the cut to a lower maximum; the wiki for
    /// current following the maximum and for both being allowed below 0 (module comment). Overcast,
    /// which does not move current energy ("Overcast has no effect on your available energy unless
    /// your post-overcast maximum energy is less than your current energy", entry 9), is its own
    /// subject and does not come through here.
    pub fn set_max_energy(&mut self, value: i32) {
        let change = value.saturating_sub(self.max_energy);
        if change != 0 {
            self.changes.insert(UnitChanges::MAX_ENERGY);
        }
        self.max_energy = value;
        self.energy = self.energy.saturating_add(change).min(self.max_energy);
    }

    /// Add or take energy, and answer what actually changed. A gain stops at the maximum and is applied
    /// in full below 0 ("Energy will continue to regenerate at the same rate while it is below 0"); a
    /// loss stops at 0, or where the energy already was if it was below 0.
    ///
    /// `Unit::ModifyPower` (`Unit.cpp:10783-10809`): at or below 0 a loss sets 0; below the maximum the
    /// value is set; otherwise the maximum unless it is already there.
    pub fn modify_energy(&mut self, change: i32) -> i32 {
        let changed = self.apply_energy(change);
        if changed != 0 {
            self.changes.insert(UnitChanges::ENERGY);
        }
        changed
    }

    /// `modify_energy`'s rule, unmarked: what regeneration applies.
    fn apply_energy(&mut self, change: i32) -> i32 {
        if change == 0 {
            return 0;
        }
        let current = self.energy;
        let value = current.saturating_add(change);
        if change < 0 {
            let floor = current.min(0);
            self.energy = value.max(floor);
        } else if value < self.max_energy {
            self.energy = value;
        } else if current < self.max_energy {
            self.energy = self.max_energy;
        }
        self.energy - current
    }
}

/// Natural regeneration's pips after `since` without losing health: none before the start, then one
/// step and one more every `step_every_seconds`, up to the maximum (Health.html's table: 5, 7, ..., 17
/// seconds give +1 ... +7).
fn natural_pips(since: Duration, rules: &crate::globals::object_mgr::NaturalRegeneration) -> i32 {
    let seconds = since.as_secs_f32();
    if seconds < rules.starts_after_seconds || rules.step_every_seconds <= 0.0 {
        return 0;
    }
    let steps = 1 + ((seconds - rules.starts_after_seconds) / rules.step_every_seconds) as u32;
    (steps * rules.pips_per_step).min(rules.maximum_pips) as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    fn body(health: u32, max_health: u32) -> Unit {
        let mut unit = Unit::default();
        unit.set_max_health(max_health);
        unit.set_health(health);
        unit
    }

    #[test]
    fn health_never_goes_above_its_maximum() {
        let mut unit = body(400, 500);
        unit.set_health(900);
        assert_eq!(unit.health(), 500);
    }

    /// The wiki's own example: 400 of 500, a +30 shield, 430 of 530.
    #[test]
    fn current_health_follows_a_change_of_maximum() {
        let mut unit = body(400, 500);
        unit.set_max_health(530);
        assert_eq!((unit.health(), unit.max_health()), (430, 530));
        unit.set_max_health(500);
        assert_eq!((unit.health(), unit.max_health()), (400, 500));
    }

    #[test]
    fn maximum_health_is_never_below_one_and_a_drop_never_kills() {
        let mut unit = body(50, 500);
        unit.set_max_health(100);
        assert_eq!((unit.health(), unit.max_health()), (1, 100));
        unit.set_max_health(0);
        assert_eq!((unit.health(), unit.max_health()), (1, 1));
    }

    #[test]
    fn a_body_at_zero_stays_at_zero_when_its_maximum_moves() {
        let mut unit = body(100, 500);
        assert_eq!(unit.modify_health(-200), -100);
        assert_eq!(unit.health(), 0);
        unit.set_max_health(600);
        assert_eq!(unit.health(), 0);
    }

    #[test]
    fn modify_health_answers_what_changed() {
        let mut unit = body(400, 500);
        assert_eq!(unit.modify_health(0), 0);
        assert_eq!(unit.modify_health(50), 50);
        assert_eq!(unit.modify_health(80), 50);
        assert_eq!(unit.modify_health(10), 0);
        assert_eq!(unit.modify_health(-120), -120);
        assert_eq!(unit.health(), 380);
    }

    #[test]
    fn energy_follows_its_maximum_below_zero() {
        let mut unit = Unit::default();
        unit.set_max_energy(30);
        unit.set_energy(5);
        unit.set_max_energy(20);
        assert_eq!((unit.energy(), unit.max_energy()), (-5, 20));
    }

    #[test]
    fn energy_regenerates_below_zero_and_a_loss_stops_at_zero() {
        let mut unit = Unit::default();
        unit.set_max_energy(30);
        unit.set_energy(5);
        unit.set_max_energy(20);
        assert_eq!(unit.modify_energy(1), 1);
        assert_eq!(unit.energy(), -4);
        assert_eq!(unit.modify_energy(-10), 0);
        assert_eq!(unit.energy(), -4);
        assert_eq!(unit.modify_energy(30), 24);
        assert_eq!(unit.energy(), 20);
        assert_eq!(unit.modify_energy(-25), -20);
        assert_eq!(unit.energy(), 0);
    }

    fn rules() -> BodyRules {
        BodyRules::load("../config/flavors/Vanilla/World").expect("the Vanilla rules read")
    }

    /// Level 20 is 100 + 20 x 19 = 480 health in the wiki's table; energy is the base 20 with 2 pips.
    #[test]
    fn a_body_takes_its_level_s_numbers_full() {
        let rules = rules();
        let mut unit = Unit::default();
        assert!(unit.init_stats_for_level(20, &rules));
        assert_eq!((unit.health(), unit.max_health()), (480, 480));
        assert_eq!((unit.energy(), unit.max_energy()), (20, 20));
        assert_eq!(unit.energy_regeneration_pips(), 2);
        assert!(!unit.init_stats_for_level(99, &rules), "a level the rules do not state");
    }

    /// 2 pips at 1 energy per 3 seconds: 1 energy in 1.5 seconds, carried across steps.
    #[test]
    fn energy_regenerates_by_its_pips_over_the_time_passed() {
        let rules = rules();
        let mut unit = Unit::default();
        unit.init_stats_for_level(20, &rules);
        unit.set_energy(10);
        unit.take_changes();
        for _ in 0..15 {
            unit.regenerate_all(Duration::from_millis(100), &rules);
        }
        assert_eq!(unit.energy(), 11);
        unit.regenerate_all(Duration::from_secs(60), &rules);
        assert_eq!(unit.energy(), 20, "never above the maximum");
        assert_eq!(unit.energy_regeneration_pips(), 2, "the rate is told on a full bar too");
        assert!(unit.take_changes().is_empty(), "regeneration and an unchanged rate mark nothing");
    }

    /// The wiki's table: none before 5 seconds without losing health, +1 at 5, +2 at 7, ..., +7 at 17.
    #[test]
    fn natural_regeneration_starts_after_five_seconds_and_climbs_to_seven_pips() {
        let rules = rules();
        let mut unit = Unit::default();
        unit.init_stats_for_level(20, &rules);
        unit.set_health(100);
        unit.take_changes();
        unit.regenerate_all(Duration::from_millis(4900), &rules);
        assert_eq!((unit.health_regeneration_pips(), unit.health()), (0, 100));
        unit.regenerate_all(Duration::from_millis(100), &rules);
        assert_eq!(unit.health_regeneration_pips(), 1);
        assert!(unit.take_changes().contains(UnitChanges::HEALTH_RATE));
        unit.regenerate_all(Duration::from_secs(2), &rules);
        assert_eq!(unit.health_regeneration_pips(), 2);
        unit.regenerate_all(Duration::from_secs(20), &rules);
        assert_eq!(unit.health_regeneration_pips(), 7);
        assert!(unit.health() > 100);
        // A loss restarts the clock.
        unit.set_health(unit.health() - 10);
        unit.regenerate_all(Duration::from_millis(100), &rules);
        assert_eq!(unit.health_regeneration_pips(), 0);
    }

    #[test]
    fn natural_regeneration_stops_at_full_health() {
        let rules = rules();
        let mut unit = Unit::default();
        unit.init_stats_for_level(20, &rules);
        unit.set_health(470);
        for _ in 0..300 {
            unit.regenerate_all(Duration::from_millis(100), &rules);
        }
        assert_eq!(unit.health(), 480);
        assert_eq!(unit.health_regeneration_pips(), 0);
    }
}

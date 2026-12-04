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
//! What sets the numbers from the flavor's rules, regenerates them and tells the client is not here
//! yet (`docs/port/34-world-simulation.md`, the plan's steps 3 to 5).

/// A body's health and energy.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unit {
    health: u32,
    max_health: u32,
    energy: i32,
    max_energy: i32,
}

impl Default for Unit {
    /// A body before the rules have set it: maximum health at its floor of 1, full, and no energy.
    fn default() -> Self {
        Self {
            health: 1,
            max_health: 1,
            energy: 0,
            max_energy: 0,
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

    /// Put current health at a value, never above the maximum.
    ///
    /// `Unit::SetHealth` (`Unit.cpp:11953-11966`): "if (maxHealth < val) val = maxHealth;".
    pub fn set_health(&mut self, value: u32) {
        self.health = value.min(self.max_health);
    }

    /// Change maximum health. Never below 1; current health moves by the same amount, never below 1
    /// while the body is alive, and never above the new maximum.
    ///
    /// `Unit::SetMaxHealth` (`Unit.cpp:12003-12039`) for the floor of 1 and the cut to a lower maximum;
    /// the wiki for current following the maximum (module comment).
    pub fn set_max_health(&mut self, value: u32) {
        let value = value.max(1);
        let change = i64::from(value) - i64::from(self.max_health);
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
        self.energy = value.min(self.max_energy);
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
}

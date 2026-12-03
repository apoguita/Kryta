//! What a body holds: its Health and Energy, their maximums, the pips that move them, morale,
//! overcast, and whether it is alive. The Health-and-power part of the reference's `Unit`
//! (`Entities/Unit/Unit.{h,cpp}`) and its regeneration (`Player::RegenerateAll`,
//! `Entities/Player/Player.cpp:1801`), with the game's numbers.
//!
//! The arrangement is the reference's:
//!
//! - a body is created with its values (`Player::InitStatsForLevel`), and its maximums are worked out
//!   from what it was created with and its modifiers (`StatSystem.rs`);
//! - Health and Energy change through one door each, which clamps them and notices a death
//!   (`Unit::ModifyHealth`, `Unit.cpp:10725`; `Unit::ModifyPower`, `:10783`);
//! - regeneration is run by the copy's clock with the time that passed, and the part of a point a
//!   step does not reach is carried to the next (`Player::Regenerate`, `Player.cpp:1884`,
//!   `m_powerFraction`);
//! - a death and a resurrection are states the body is put in (`Unit::setDeathState`, `:11123`;
//!   `Player::ResurrectPlayer`, `Player.cpp:4574`).
//!
//! Where the game differs, the game's rule is taken (`docs/decisions/0020-the-mechanics-model.md`):
//! regeneration is a sum of pips capped at plus or minus 10 (departure 4); natural regeneration
//! grows with the time a body has been calm, not with a stat; morale is a percentage on base Health and
//! Energy (departure 11); a change of a maximum moves the current value with it, and overcast lowers
//! maximum Energy without touching the current value unless it is now above the maximum
//! (`docs/evidence/mechanics-inventory/body-values.md`, entries 2, 7 and 9).
//!
//! Every number is the world pack's `body.json` (`AGENTS.md` rule 7); this file holds none. The world
//! reads the file once at start-up (`World::load_body`) and this file only parses its text, because a
//! module that serves a connection reads no file (`worldserver/tests/content_is_held.rs`).
//!
//! **Nothing here is sent to a client.** What a client is told as these values change is
//! `game/Agents/Life.rs`, from the retail recordings of 2026-12-02: the regeneration rate, a lowered
//! maximum, the death and the return.

use serde_json::{Map, Value};

use super::stat_system::{FlatModifier, Modifiers, PctModifier, UnitMod};

/// The name of the file in a world pack that holds a body's numbers.
pub const BODY_FILE: &str = "body.json";

/// How big Health is and how its pips run.
#[derive(Debug, Clone, PartialEq)]
pub struct HealthRules {
    /// Maximum Health at level 0; each level adds [`HealthRules::per_level`].
    pub at_level_zero: i32,
    /// Maximum Health each level adds.
    pub per_level: i32,
    /// Health a pip moves each second.
    pub per_pip_per_second: f32,
    /// The most pips the sum of every source may reach, either way.
    pub pip_cap: i32,
    /// The lowest a maximum may be lowered to.
    pub lowest_maximum: i32,
}

/// How big Energy is and how its pips run.
#[derive(Debug, Clone, PartialEq)]
pub struct EnergyRules {
    /// Maximum Energy before any modifier.
    pub base: i32,
    /// The pips every body has before any modifier.
    pub base_pips: i32,
    /// Seconds a pip takes to give one point.
    pub seconds_per_point: f32,
    /// The most pips the sum of every source may reach, either way.
    pub pip_cap: i32,
}

/// The morale scale.
#[derive(Debug, Clone, PartialEq)]
pub struct MoraleRules {
    /// The lowest morale, a percentage.
    pub lowest: i32,
    /// The highest morale, a percentage.
    pub highest: i32,
    /// What one death costs, where a map's rules say a death costs any.
    pub death_penalty: i32,
    /// How long after a resurrection a death costs nothing.
    pub grace_ms: u32,
}

/// Every number a body runs by: the world pack's `body.json`.
#[derive(Debug, Clone, PartialEq)]
pub struct BodyRules {
    /// Health.
    pub health: HealthRules,
    /// Energy.
    pub energy: EnergyRules,
    /// Natural regeneration: how long a body has been calm, and the pips it then has, ascending.
    pub natural_regeneration: Vec<(u32, i32)>,
    /// Morale.
    pub morale: MoraleRules,
    /// How long overcast takes to give back one point of maximum Energy.
    pub overcast_recovers_one_every_ms: u32,
}

/// An object of the file with exactly the fields named: a field it lacks or one it does not know
/// stops the load (`AGENTS.md` rule 7, "stops if one is missing or broken").
pub(crate) struct Fields<'a> {
    map: &'a Map<String, Value>,
    at: String,
}

impl<'a> Fields<'a> {
    pub(crate) fn new(value: &'a Value, at: &str, known: &[&str]) -> Result<Self, String> {
        let map = value
            .as_object()
            .ok_or_else(|| format!("{at} is not an object"))?;
        for key in map.keys() {
            if !known.contains(&key.as_str()) {
                return Err(format!("{at} has a field it does not know: {key}"));
            }
        }
        for key in known {
            if !map.contains_key(*key) {
                return Err(format!("{at} lacks the field {key}"));
            }
        }
        Ok(Self {
            map,
            at: at.to_owned(),
        })
    }

    pub(crate) fn value(&self, key: &str) -> &'a Value {
        &self.map[key]
    }

    pub(crate) fn integer(&self, key: &str) -> Result<i32, String> {
        self.map[key]
            .as_i64()
            .and_then(|number| i32::try_from(number).ok())
            .ok_or_else(|| format!("{}.{key} is not a whole number", self.at))
    }

    pub(crate) fn positive(&self, key: &str) -> Result<u32, String> {
        self.map[key]
            .as_u64()
            .and_then(|number| u32::try_from(number).ok())
            .filter(|number| *number > 0)
            .ok_or_else(|| format!("{}.{key} is not a whole number above zero", self.at))
    }

    pub(crate) fn number(&self, key: &str) -> Result<f32, String> {
        self.map[key]
            .as_f64()
            .filter(|number| *number > 0.0)
            .map(|number| number as f32)
            .ok_or_else(|| format!("{}.{key} is not a number above zero", self.at))
    }

    /// Any finite number: a coordinate, a direction.
    pub(crate) fn float(&self, key: &str) -> Result<f32, String> {
        self.map[key]
            .as_f64()
            .filter(|number| number.is_finite())
            .map(|number| number as f32)
            .ok_or_else(|| format!("{}.{key} is not a number", self.at))
    }

    /// A whole number of zero or more, or `null`.
    pub(crate) fn optional_count(&self, key: &str) -> Result<Option<u32>, String> {
        let value = &self.map[key];
        if value.is_null() {
            return Ok(None);
        }
        value
            .as_u64()
            .and_then(|number| u32::try_from(number).ok())
            .map(Some)
            .ok_or_else(|| format!("{}.{key} is not a whole number of zero or more, nor null", self.at))
    }

    /// A whole number of zero or more.
    pub(crate) fn count(&self, key: &str) -> Result<u32, String> {
        self.optional_count(key)?
            .ok_or_else(|| format!("{}.{key} is not a whole number of zero or more", self.at))
    }
}

impl BodyRules {
    /// Read a pack's body numbers from the text of `body.json`.
    pub fn from_json(text: &str) -> Result<Self, String> {
        let file: Value =
            serde_json::from_str(text).map_err(|error| format!("{BODY_FILE}: {error}"))?;
        let top = Fields::new(
            &file,
            BODY_FILE,
            &[
                "note",
                "information",
                "health",
                "energy",
                "natural_regeneration",
                "morale",
                "overcast",
            ],
        )?;
        let health = Fields::new(
            top.value("health"),
            "health",
            &[
                "at_level_zero",
                "per_level",
                "per_pip_per_second",
                "pip_cap",
                "lowest_maximum",
            ],
        )?;
        let energy = Fields::new(
            top.value("energy"),
            "energy",
            &["base", "base_pips", "seconds_per_point", "pip_cap"],
        )?;
        let morale = Fields::new(
            top.value("morale"),
            "morale",
            &["lowest", "highest", "death_penalty", "grace_ms"],
        )?;
        let overcast = Fields::new(
            top.value("overcast"),
            "overcast",
            &["recovers_one_every_ms"],
        )?;

        let mut natural_regeneration = Vec::new();
        let rows = top
            .value("natural_regeneration")
            .as_array()
            .ok_or("natural_regeneration is not a list")?;
        for (index, row) in rows.iter().enumerate() {
            let row = Fields::new(
                row,
                &format!("natural_regeneration[{index}]"),
                &["calm_ms", "pips"],
            )?;
            natural_regeneration.push((row.positive("calm_ms")?, row.integer("pips")?));
        }
        if natural_regeneration
            .windows(2)
            .any(|pair| pair[0].0 >= pair[1].0)
        {
            return Err("natural_regeneration is not in ascending calm_ms".to_owned());
        }

        let rules = Self {
            health: HealthRules {
                at_level_zero: health.integer("at_level_zero")?,
                per_level: health.integer("per_level")?,
                per_pip_per_second: health.number("per_pip_per_second")?,
                pip_cap: health.positive("pip_cap")? as i32,
                lowest_maximum: health.positive("lowest_maximum")? as i32,
            },
            energy: EnergyRules {
                base: energy.integer("base")?,
                base_pips: energy.integer("base_pips")?,
                seconds_per_point: energy.number("seconds_per_point")?,
                pip_cap: energy.positive("pip_cap")? as i32,
            },
            natural_regeneration,
            morale: MoraleRules {
                lowest: morale.integer("lowest")?,
                highest: morale.integer("highest")?,
                death_penalty: morale.integer("death_penalty")?,
                grace_ms: morale.positive("grace_ms")?,
            },
            overcast_recovers_one_every_ms: overcast.positive("recovers_one_every_ms")?,
        };
        if !(rules.morale.lowest <= 0 && rules.morale.lowest > -100 && rules.morale.highest >= 0) {
            return Err("morale must run from above -100 to 0 or more, through 0".to_owned());
        }
        Ok(rules)
    }
}

/// One body's Health and Energy and what moves them.
#[derive(Debug, Clone, PartialEq)]
pub struct Unit {
    level: u32,
    modifiers: Modifiers,
    health: i32,
    max_health: i32,
    /// The part of a point of Health the last steps of regeneration reached (`m_powerFraction`).
    health_fraction: f32,
    /// Below zero is possible: a lowered maximum moves it down with itself (body-values entry 6).
    energy: i32,
    /// Below zero is possible under overcast (body-values entry 9).
    max_energy: i32,
    energy_fraction: f32,
    /// Points of maximum Energy overcast holds back, and how far the next point's recovery has got.
    overcast: i32,
    overcast_ms: u32,
    /// Morale, a percentage: the base percentage of Health and Energy.
    morale: i32,
    dead: bool,
    /// How long the body has been calm: since it last lost Health, attacked or was targeted by a foe's
    /// spell or signet. Natural regeneration reads it.
    calm_ms: u32,
    /// How long since its last resurrection, for the death penalty's grace; `None` if it never was.
    since_resurrection_ms: Option<u32>,
    /// The Health and Energy the body was created with when a source states them, in place of the
    /// level's and the base (`Creature::SelectLevel`, `Creature.cpp:1512-1548`: `SetCreateHealth`,
    /// `SetCreateMana`, and the same values as the `BASE_VALUE` of their modifiers).
    created_health: Option<i32>,
    created_energy: Option<i32>,
    /// The body's attribute ranks by the client's attribute id, as `(base, effective)`: what a skill's
    /// rank is read from and what a lasting effect raises (`0x003B`, `practice-target.jsonl` seq
    /// 105-111). An id not held is rank 0, which is what a load tells every attribute today
    /// (`Player::load_block`, `0x003A` of 42 zeros).
    attributes: std::collections::BTreeMap<u32, (u32, u32)>,
}

impl Unit {
    /// A body at a level, alive, at full Health and Energy, with no modifier
    /// (`Player::InitStatsForLevel`).
    pub fn create(rules: &BodyRules, level: u32) -> Self {
        let mut unit = Self {
            level,
            modifiers: Modifiers::default(),
            health: 0,
            max_health: 0,
            health_fraction: 0.0,
            energy: 0,
            max_energy: 0,
            energy_fraction: 0.0,
            overcast: 0,
            overcast_ms: 0,
            morale: 0,
            dead: false,
            calm_ms: 0,
            since_resurrection_ms: None,
            created_health: None,
            created_energy: None,
            attributes: std::collections::BTreeMap::new(),
        };
        unit.max_health = unit.worked_out_max_health(rules);
        unit.health = unit.max_health;
        unit.max_energy = unit.worked_out_max_energy(rules);
        unit.energy = unit.max_energy;
        unit
    }

    /// A creature at a level, alive and full: its Health and Energy those its source states, or the
    /// level's and the base where it states none (`Creature::SelectLevel`, `Creature.cpp:1512-1548`).
    pub fn create_creature(
        rules: &BodyRules,
        level: u32,
        health: Option<i32>,
        energy: Option<i32>,
    ) -> Self {
        let mut unit = Self::create(rules, level);
        unit.created_health = health;
        unit.created_energy = energy;
        unit.max_health = unit.worked_out_max_health(rules);
        unit.health = unit.max_health;
        unit.max_energy = unit.worked_out_max_energy(rules);
        unit.energy = unit.max_energy;
        unit
    }

    /// The level the body was created at.
    pub fn level(&self) -> u32 {
        self.level
    }

    /// Current Health.
    pub fn health(&self) -> i32 {
        self.health
    }

    /// Maximum Health.
    pub fn max_health(&self) -> i32 {
        self.max_health
    }

    /// Current Energy; below zero is possible.
    pub fn energy(&self) -> i32 {
        self.energy
    }

    /// Maximum Energy; below zero is possible under overcast.
    pub fn max_energy(&self) -> i32 {
        self.max_energy
    }

    /// Morale, a percentage.
    pub fn morale(&self) -> i32 {
        self.morale
    }

    /// Points of overcast.
    pub fn overcast(&self) -> i32 {
        self.overcast
    }

    /// Whether the body is dead.
    pub fn is_dead(&self) -> bool {
        self.dead
    }

    /// The modifiers, to read.
    pub fn modifiers(&self) -> &Modifiers {
        &self.modifiers
    }

    /// One attribute's rank as `(base, effective)`; `(0, 0)` for an attribute the body holds no rank in.
    pub fn attribute(&self, id: u32) -> (u32, u32) {
        self.attributes.get(&id).copied().unwrap_or((0, 0))
    }

    /// Give the body an attribute's rank, as a character's sheet states it.
    pub fn set_attribute(&mut self, id: u32, base: u32, effective: u32) {
        self.attributes.insert(id, (base, effective));
    }

    /// Raise (or lower, below zero) an attribute's effective rank: what a lasting effect does while it
    /// lasts, and undoes when it ends. Never below zero.
    pub fn raise_attribute(&mut self, id: u32, by: i32) {
        let (base, effective) = self.attribute(id);
        let raised = (i64::from(effective) + i64::from(by)).max(0);
        self.attributes
            .insert(id, (base, u32::try_from(raised).unwrap_or(u32::MAX)));
    }

    /// Maximum Health from the level and the modifiers (`Player::UpdateMaxHealth`), never below the
    /// lowest maximum (body-values entry 2: "a character cannot decrease their maximum health below
    /// 1"). The reference truncates to a whole number (`SetMaxHealth((uint32)value)`).
    fn worked_out_max_health(&self, rules: &BodyRules) -> i32 {
        let level = i32::try_from(self.level).unwrap_or(i32::MAX);
        let created = self.created_health.unwrap_or_else(|| {
            rules
                .health
                .at_level_zero
                .saturating_add(rules.health.per_level.saturating_mul(level))
        });
        (self
            .modifiers
            .total(UnitMod::Health, f64::from(created), self.morale) as i32)
            .max(rules.health.lowest_maximum)
    }

    /// Maximum Energy from the base and the modifiers, less overcast (`Player::UpdateMaxPower`).
    fn worked_out_max_energy(&self, rules: &BodyRules) -> i32 {
        self.modifiers
            
            .total(
                UnitMod::Energy,
                f64::from(self.created_energy.unwrap_or(rules.energy.base)),
                self.morale,
            ) as i32
            - self.overcast
    }

    /// Work the maximums out again after a modifier changed (`Unit::UpdateUnitMod`). The current
    /// value moves by as much as its maximum did; a lowered maximum Health never takes a living body
    /// below 1 Health (body-values entries 2 and 6).
    fn update_maximums(&mut self, rules: &BodyRules) {
        let max_health = self.worked_out_max_health(rules);
        let moved = max_health - self.max_health;
        self.max_health = max_health;
        if !self.dead {
            self.health = (self.health + moved).clamp(1, self.max_health);
        }
        let max_energy = self.worked_out_max_energy(rules);
        let moved = max_energy - self.max_energy;
        self.max_energy = max_energy;
        if !self.dead {
            self.energy = (self.energy + moved).min(self.max_energy);
        }
    }

    /// Add or take away a flat amount: what an effect, an item or an attribute does to a value when it
    /// starts and when it ends (`Unit::HandleStatFlatModifier`).
    pub fn handle_flat(
        &mut self,
        rules: &BodyRules,
        value: UnitMod,
        kind: FlatModifier,
        amount: f64,
        apply: bool,
    ) {
        self.modifiers.handle_flat(value, kind, amount, apply);
        self.update_maximums(rules);
    }

    /// Apply or remove a percentage (`Unit::ApplyStatPctModifier`).
    pub fn handle_pct(
        &mut self,
        rules: &BodyRules,
        value: UnitMod,
        kind: PctModifier,
        percent: f64,
        apply: bool,
    ) -> bool {
        let handled = self.modifiers.handle_pct(value, kind, percent, apply);
        self.update_maximums(rules);
        handled
    }

    /// Change morale by some points, inside the scale, and apply it as the base percentage of Health and
    /// Energy (body-values entries 31 and 32). Answers how far it moved.
    pub fn add_morale(&mut self, rules: &BodyRules, points: i32) -> i32 {
        let morale = (self.morale + points).clamp(rules.morale.lowest, rules.morale.highest);
        let moved = morale - self.morale;
        if moved != 0 {
            self.morale = morale;
            self.update_maximums(rules);
        }
        moved
    }

    /// The death penalty, for a death a map's rules say costs one: nothing within the grace after a
    /// resurrection (body-values entry 32). Answers whether it was taken.
    pub fn suffer_death_penalty(&mut self, rules: &BodyRules) -> bool {
        if self
            .since_resurrection_ms
            .is_some_and(|since| since < rules.morale.grace_ms)
        {
            return false;
        }
        self.add_morale(rules, -rules.morale.death_penalty);
        true
    }

    /// Overcast some points: maximum Energy drops by them, and current Energy only where it is now
    /// above the maximum (body-values entry 9).
    pub fn add_overcast(&mut self, rules: &BodyRules, points: i32) {
        if points <= 0 {
            return;
        }
        self.overcast += points;
        self.max_energy = self.worked_out_max_energy(rules);
        self.energy = self.energy.min(self.max_energy);
    }

    /// Change Health by an amount that is not regeneration: damage, healing, Health loss, sacrifice
    /// (`Unit::ModifyHealth`, `Unit.cpp:10725`). It stops at the maximum; at zero the body dies. A loss
    /// ends natural regeneration. Answers how far Health moved.
    pub fn modify_health(&mut self, amount: i32) -> i32 {
        if self.dead || amount == 0 {
            return 0;
        }
        if amount < 0 {
            self.calm_ms = 0;
        }
        let before = self.health;
        let after = before.saturating_add(amount);
        if after <= 0 {
            self.die();
            return -before;
        }
        self.health = after.min(self.max_health);
        self.health - before
    }

    /// Change Energy by an amount that is not regeneration: a cost paid, Energy gained or stolen
    /// (`Unit::ModifyPower`, `Unit.cpp:10783`): it stops at zero and at the maximum. Answers how far
    /// it moved.
    pub fn modify_energy(&mut self, amount: i32) -> i32 {
        if self.dead || amount == 0 {
            return 0;
        }
        let before = self.energy;
        let after = if amount < 0 {
            (before + amount).max(0.min(before))
        } else {
            (before + amount).min(self.max_energy.max(before))
        };
        self.energy = after;
        after - before
    }

    /// The body attacked, was hit by an attack, or used or was the target of a foe's spell or signet:
    /// it is no longer calm (body-values entry 4).
    pub fn interrupt_natural_regeneration(&mut self) {
        self.calm_ms = 0;
    }

    /// The body dies (`Unit::setDeathState`): no Health, and "the loss of all energy and adrenaline"
    /// (body-values entry 48). Overcast and morale stay.
    pub fn die(&mut self) {
        self.dead = true;
        self.health = 0;
        self.health_fraction = 0.0;
        self.energy = 0;
        self.energy_fraction = 0.0;
        self.calm_ms = 0;
    }

    /// The body is brought back with a share of its maximum Health and Energy, as percentages
    /// (`Player::ResurrectPlayer(restore_percent)`, `Player.cpp:4574`). At least 1 Health.
    pub fn resurrect(&mut self, health_percent: u32, energy_percent: u32) {
        if !self.dead {
            return;
        }
        self.dead = false;
        let share =
            |max: i32, percent: u32| (i64::from(max.max(0)) * i64::from(percent) / 100) as i32;
        self.health = share(self.max_health, health_percent).clamp(1, self.max_health);
        self.energy = share(self.max_energy, energy_percent).min(self.max_energy);
        self.calm_ms = 0;
        self.since_resurrection_ms = Some(0);
    }

    /// The pips of natural regeneration the body has been calm long enough for: the last row whose
    /// time has passed.
    pub fn natural_pips(&self, rules: &BodyRules) -> i32 {
        rules
            .natural_regeneration
            .iter()
            .rev()
            .find(|(calm_ms, _)| self.calm_ms >= *calm_ms)
            .map_or(0, |(_, pips)| *pips)
    }

    /// The pips Health moves by now: every source summed, natural regeneration added when the body is
    /// below its maximum and the other sources sum to 0 or better, then the cap ("the cap is applied
    /// after all calculations", body-values entries 3 and 4).
    pub fn health_pips(&self, rules: &BodyRules) -> i32 {
        if self.dead {
            return 0;
        }
        let sources = self.modifiers.total(UnitMod::HealthRegeneration, 0.0, 0) as i32;
        let natural = if self.health < self.max_health && sources >= 0 {
            self.natural_pips(rules)
        } else {
            0
        };
        (sources + natural).clamp(-rules.health.pip_cap, rules.health.pip_cap)
    }

    /// The pips Energy moves by now: the base pips and every source, capped (body-values entry 8). A
    /// dead body's Energy does not regenerate.
    pub fn energy_pips(&self, rules: &BodyRules) -> i32 {
        if self.dead {
            return 0;
        }
        let sources = self.modifiers.total(
            UnitMod::EnergyRegeneration,
            f64::from(rules.energy.base_pips),
            0,
        ) as i32;
        sources.clamp(-rules.energy.pip_cap, rules.energy.pip_cap)
    }

    /// Run the time that passed (`Player::RegenerateAll`, `Player.cpp:1801`): overcast recovers, dead
    /// or alive; a living body's Health and Energy move by their pips, carrying the part of a point a
    /// step does not reach. Regeneration is neither healing nor damage, so it does not end natural
    /// regeneration, but degeneration to zero is a death (body-values entries 1 and 3). Answers whether
    /// the body died in it.
    pub fn regenerate(&mut self, rules: &BodyRules, elapsed_ms: u32) -> bool {
        if let Some(since) = self.since_resurrection_ms.as_mut() {
            *since = since.saturating_add(elapsed_ms);
        }
        if self.overcast > 0 {
            self.overcast_ms = self.overcast_ms.saturating_add(elapsed_ms);
            let recovered = self.overcast_ms / rules.overcast_recovers_one_every_ms;
            let recovered = i32::try_from(recovered)
                .unwrap_or(i32::MAX)
                .min(self.overcast);
            self.overcast -= recovered;
            self.overcast_ms = if self.overcast == 0 {
                0
            } else {
                self.overcast_ms % rules.overcast_recovers_one_every_ms
            };
            self.max_energy = self.worked_out_max_energy(rules);
        }
        if self.dead {
            return false;
        }

        let seconds = elapsed_ms as f32 / 1000.0;
        let health_pips = self.health_pips(rules);
        let energy_pips = self.energy_pips(rules);
        // A body under degeneration is not calm: retail's natural regeneration starts its first pip
        // 5 s after a degenerating condition ends, not at once (`recordings/client/feature/isle/
        // students.jsonl`: Disease off seq 338, first pip seq 402 +4969 ms; Poison off seq 1083,
        // seq 1127 +4985 ms; Bleeding off seq 2183, seq 2228 +4984 ms). Burning's first pip came
        // 2031 ms after its end (seq 1829, 1850), which this does not explain
        // (`isle-conditions-torches-death.md`, test 25, open question 4).
        if self.modifiers.total(UnitMod::HealthRegeneration, 0.0, 0) < 0.0 {
            self.calm_ms = 0;
        } else {
            self.calm_ms = self.calm_ms.saturating_add(elapsed_ms);
        }

        // Health (`Player::RegenerateHealth`, with the fraction carried as `Player::Regenerate` does).
        if health_pips != 0 && !(health_pips > 0 && self.health >= self.max_health) {
            let add = health_pips as f32 * rules.health.per_pip_per_second * seconds
                + self.health_fraction;
            let whole = add.trunc();
            self.health_fraction = add - whole;
            self.health = (self.health + whole as i32).min(self.max_health);
            // Only a rise stops at the top: a degeneration that has not yet taken a whole point from a
            // full body keeps its part of a point, or a step shorter than one point would never take any.
            if self.health >= self.max_health && health_pips > 0 {
                self.health_fraction = 0.0;
            }
            if self.health <= 0 {
                self.die();
                return true;
            }
        } else {
            self.health_fraction = 0.0;
        }

        // Energy (`Player::Regenerate`, `Player.cpp:1884-2027`): it stops at the maximum on the way up
        // and at zero on the way down, and keeps rising at the same rate from below zero.
        let rising = energy_pips > 0 && self.energy < self.max_energy;
        let falling = energy_pips < 0 && self.energy > 0;
        if rising || falling {
            let add = energy_pips as f32 * seconds / rules.energy.seconds_per_point
                + self.energy_fraction;
            let whole = add.trunc();
            self.energy_fraction = add - whole;
            self.energy += whole as i32;
            if self.energy >= self.max_energy && rising {
                self.energy = self.max_energy;
                self.energy_fraction = 0.0;
            }
            if self.energy <= 0 && falling {
                self.energy = 0;
                self.energy_fraction = 0.0;
            }
        } else {
            self.energy_fraction = 0.0;
        }
        false
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// The world pack's own file, so the tests run by the numbers the program does.
    pub(crate) fn rules() -> BodyRules {
        BodyRules::from_json(include_str!(
            "../../../config/flavors/Vanilla/World/body.json"
        ))
        .expect("the pack's body.json reads")
    }

    fn run(unit: &mut Unit, rules: &BodyRules, ms: u32) {
        for _ in 0..ms / 100 {
            unit.regenerate(rules, 100);
        }
    }

    /// A character has 100 Health at level 1 and 480 at level 20, and 20 Energy with 2 pips
    /// (body-values entries 2 and 7).
    #[test]
    fn a_body_is_created_full_by_its_level() {
        let rules = rules();
        let first = Unit::create(&rules, 1);
        assert_eq!((first.health(), first.max_health()), (100, 100));
        let twentieth = Unit::create(&rules, 20);
        assert_eq!((twentieth.health(), twentieth.max_health()), (480, 480));
        assert_eq!((twentieth.energy(), twentieth.max_energy()), (20, 20));
        assert_eq!(twentieth.energy_pips(&rules), 2);
        assert_eq!(
            twentieth.health_pips(&rules),
            0,
            "full Health gains no natural regeneration"
        );
    }

    /// Two pips of Energy give one point in 1.5 seconds: three seconds a point a pip.
    #[test]
    fn energy_regenerates_one_point_every_three_seconds_a_pip() {
        let rules = rules();
        let mut unit = Unit::create(&rules, 20);
        assert_eq!(unit.modify_energy(-10), -10);
        run(&mut unit, &rules, 1_500);
        assert_eq!(unit.energy(), 11);
        run(&mut unit, &rules, 15_000);
        assert_eq!(unit.energy(), 20, "and stops at the maximum");
    }

    /// Natural regeneration starts after 5 calm seconds at 1 pip and grows by one every 2 seconds to 7
    /// (body-values entry 4); a loss of Health starts the wait again.
    #[test]
    fn natural_regeneration_grows_with_calm_and_a_loss_restarts_it() {
        let rules = rules();
        let mut unit = Unit::create(&rules, 20);
        unit.modify_health(-400);
        assert_eq!(unit.health_pips(&rules), 0);
        run(&mut unit, &rules, 5_000);
        assert_eq!(unit.health_pips(&rules), 1);
        assert_eq!(
            unit.health(),
            80,
            "nothing regenerated before the first pip"
        );
        run(&mut unit, &rules, 12_000);
        assert_eq!(unit.health_pips(&rules), 7);
        unit.modify_health(-1);
        assert_eq!(unit.health_pips(&rules), 0);
    }

    /// Sources add, natural regeneration joins them only when they sum to 0 or better, and the total is
    /// capped at 10 either way "after all calculations" (body-values entry 3).
    #[test]
    fn pips_are_summed_then_capped() {
        let rules = rules();
        let mut unit = Unit::create(&rules, 20);
        unit.modify_health(-200);
        run(&mut unit, &rules, 20_000);
        unit.handle_flat(
            &rules,
            UnitMod::HealthRegeneration,
            FlatModifier::Total,
            6.0,
            true,
        );
        assert_eq!(
            unit.health_pips(&rules),
            10,
            "6 and 7 natural, capped at 10"
        );
        unit.handle_flat(
            &rules,
            UnitMod::HealthRegeneration,
            FlatModifier::Total,
            -13.0,
            true,
        );
        assert_eq!(
            unit.health_pips(&rules),
            -7,
            "-7 from sources stops natural regeneration"
        );
        unit.handle_flat(
            &rules,
            UnitMod::HealthRegeneration,
            FlatModifier::Total,
            -20.0,
            true,
        );
        assert_eq!(unit.health_pips(&rules), -10);
    }

    /// Ten pips of degeneration take 20 Health a second, and degeneration to zero is a death, which
    /// costs all Energy and stops regeneration (body-values entries 5 and 48).
    #[test]
    fn degeneration_to_zero_is_a_death() {
        let rules = rules();
        let mut unit = Unit::create(&rules, 20);
        unit.handle_flat(
            &rules,
            UnitMod::HealthRegeneration,
            FlatModifier::Total,
            -10.0,
            true,
        );
        run(&mut unit, &rules, 1_000);
        assert_eq!(unit.health(), 460);
        run(&mut unit, &rules, 23_000);
        assert!(unit.is_dead());
        assert_eq!((unit.health(), unit.energy()), (0, 0));
        assert_eq!((unit.health_pips(&rules), unit.energy_pips(&rules)), (0, 0));
        unit.resurrect(100, 25);
        assert_eq!((unit.health(), unit.energy()), (480, 5));
    }

    /// A death costs 15% of base Health and Energy, the scale stops at -60, and a death within the
    /// grace after a resurrection costs nothing (body-values entries 31 and 32).
    #[test]
    fn morale_is_a_percentage_of_the_base() {
        let rules = rules();
        let mut unit = Unit::create(&rules, 20);
        unit.die();
        assert!(unit.suffer_death_penalty(&rules));
        unit.resurrect(100, 100);
        assert_eq!(
            (unit.morale(), unit.max_health(), unit.max_energy()),
            (-15, 408, 17)
        );
        unit.die();
        assert!(!unit.suffer_death_penalty(&rules), "within the grace");
        unit.resurrect(100, 100);
        run(&mut unit, &rules, 14_000);
        for _ in 0..5 {
            unit.die();
            unit.suffer_death_penalty(&rules);
        }
        assert_eq!(unit.morale(), -60);
        unit.add_morale(&rules, 100);
        assert_eq!(unit.morale(), 10, "a boost stops at +10");
        // A staff's +10 Energy is not raised by morale: only the base is.
        unit.handle_flat(&rules, UnitMod::Energy, FlatModifier::Total, 10.0, true);
        assert_eq!(unit.max_energy(), 32);
    }

    /// A raised maximum raises the current value by as much; a lowered one never leaves a living body
    /// below 1 Health (body-values entry 2: "400 of 500 ... 430 of 530").
    #[test]
    fn a_changed_maximum_moves_the_current_value() {
        let rules = rules();
        let mut unit = Unit::create(&rules, 20);
        unit.modify_health(-80);
        unit.handle_flat(&rules, UnitMod::Health, FlatModifier::Total, 30.0, true);
        assert_eq!((unit.health(), unit.max_health()), (430, 510));
        unit.handle_flat(&rules, UnitMod::Health, FlatModifier::Total, -1000.0, true);
        assert_eq!((unit.health(), unit.max_health()), (1, 1));
    }

    /// Overcast lowers maximum Energy, touches current Energy only above it, recovers a point every 3
    /// seconds and keeps recovering after death (body-values entry 9).
    #[test]
    fn overcast_holds_back_maximum_energy() {
        let rules = rules();
        let mut unit = Unit::create(&rules, 20);
        unit.modify_energy(-5);
        unit.add_overcast(&rules, 10);
        assert_eq!((unit.energy(), unit.max_energy()), (10, 10));
        unit.die();
        run(&mut unit, &rules, 15_000);
        assert_eq!((unit.overcast(), unit.max_energy()), (5, 15));
        run(&mut unit, &rules, 15_000);
        assert_eq!((unit.overcast(), unit.max_energy()), (0, 20));
    }

    /// A field the file lacks, or one it does not know, stops the load.
    #[test]
    fn a_broken_file_is_refused() {
        let text = include_str!("../../../config/flavors/Vanilla/World/body.json");
        assert!(
            BodyRules::from_json(&text.replace("\"pip_cap\": 10,\n  \"lowest", "\"lowest"))
                .is_err()
        );
        assert!(BodyRules::from_json(&text.replace("\"base_pips\"", "\"basepips\"")).is_err());
        assert!(
            BodyRules::from_json(&text.replace("\"calm_ms\": 7000", "\"calm_ms\": 4000")).is_err()
        );
    }
}

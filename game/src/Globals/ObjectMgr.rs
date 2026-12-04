//! The rules a body's resources run by, read once at start-up and held for the life of the world.
//!
//! AzerothCore: `src/server/game/Globals/ObjectMgr.cpp`. Its `SetInitialWorldSettings` pass asks
//! `ObjectMgr` to load the base stats every body is built from - `LoadPlayerInfo` reads
//! `player_class_stats` (`ObjectMgr.cpp:4791`: `BaseHP`, `BaseMana` by class and level) and
//! `LoadCreatureClassLevelStats` reads `creature_classlevelstats` (`ObjectMgr.cpp:10686`: `basehp`,
//! `basemana` by level and class) - and every later `Creature::SelectLevel` and `Player::InitStatsForLevel`
//! reads them from memory. Only that part of `ObjectMgr` is ported here.
//!
//! Two departures, both recorded in `docs/decisions/0020-mechanic-rules-are-the-flavors.md`: the tables
//! are JSON files in the flavor's world pack rather than database rows (`AGENTS.md` rule 7), and each is
//! one table for every body - player, hero, henchman, foe - with a body that differs stating its own.
//!
//! The three files, each the generalities of one feature:
//!
//! - `health-rules.json`: base maximum health by level, the pip and its caps, natural regeneration;
//! - `energy-rules.json`: base maximum energy and regeneration, the pip and its caps, overcast recovery;
//! - `hard-mode-rules.json`: what hard mode changes while a party is in it.
//!
//! A file that is missing, is not JSON, lacks a value or states one that cannot be stops the world at
//! start-up, naming the file and the value, as AzerothCore's loaders refuse a table they cannot use.
//! Nothing reads these rules during play yet: health and energy on the body are the next step
//! (`docs/port/34-world-simulation.md`).

use std::collections::BTreeMap;
use std::path::Path;
use std::str::FromStr;

use common::configuration::json::{Document, Record};

/// The file names inside the flavor's world pack.
pub const HEALTH_RULES_FILE: &str = "health-rules.json";
/// See [`HEALTH_RULES_FILE`].
pub const ENERGY_RULES_FILE: &str = "energy-rules.json";
/// See [`HEALTH_RULES_FILE`].
pub const HARD_MODE_RULES_FILE: &str = "hard-mode-rules.json";

/// The three rule sets, together: what the world holds.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BodyRules {
    /// `health-rules.json`.
    pub health: HealthRules,
    /// `energy-rules.json`.
    pub energy: EnergyRules,
    /// `hard-mode-rules.json`.
    pub hard_mode: HardModeRules,
}

impl BodyRules {
    /// Read the three files from a world pack folder.
    pub fn load(world_pack: impl AsRef<Path>) -> Result<Self, String> {
        let folder = world_pack.as_ref();
        Ok(Self {
            health: HealthRules::load(folder.join(HEALTH_RULES_FILE))?,
            energy: EnergyRules::load(folder.join(ENERGY_RULES_FILE))?,
            hard_mode: HardModeRules::load(folder.join(HARD_MODE_RULES_FILE))?,
        })
    }
}

/// How fast a resource changes by pips, and the caps on the sum.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PipRules {
    /// What one pip adds or takes, per second.
    pub per_pip_per_second: f32,
    /// The highest net regeneration, in pips.
    pub regeneration_cap_pips: u32,
    /// The highest net degeneration, in pips (a positive number).
    pub degeneration_cap_pips: u32,
}

/// Natural health regeneration: what a body gains by itself out of active combat.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct NaturalRegeneration {
    /// Seconds before the first step.
    pub starts_after_seconds: f32,
    /// Seconds between steps.
    pub step_every_seconds: f32,
    /// Pips each step adds.
    pub pips_per_step: u32,
    /// The most it reaches.
    pub maximum_pips: u32,
}

/// `health-rules.json`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct HealthRules {
    /// Base maximum health by level. A level the file does not state has no row.
    pub levels: BTreeMap<u32, u32>,
    /// The pip and its caps.
    pub regeneration: PipRules,
    /// Natural regeneration.
    pub natural_regeneration: NaturalRegeneration,
}

impl HealthRules {
    /// Read and check `health-rules.json`.
    pub fn load(path: impl AsRef<Path>) -> Result<Self, String> {
        let path = path.as_ref();
        let document = read(path)?;
        let root = document.record("")?;

        let mut levels = BTreeMap::new();
        let rows = root.rows("levels")?;
        if rows.is_empty() {
            return Err(refusal(path, "levels", "states no level"));
        }
        for row in &rows {
            let level: u32 = number(row, "level")?;
            let health: u32 = number(row, "health")?;
            // Maximum health is never below 1 (`docs/evidence/mechanics-inventory/body-values.md:128`;
            // AzerothCore's `Unit::SetMaxHealth`, `Unit.cpp:12003`: `if (!val) val = 1;`).
            if health < 1 {
                return Err(refusal(path, row.at(), "states a health below 1"));
            }
            if levels.insert(level, health).is_some() {
                return Err(refusal(
                    path,
                    row.at(),
                    &format!("states level {level} twice"),
                ));
            }
        }

        let regeneration = document.record("regeneration")?;
        let natural = document.record("natural_regeneration")?;
        let rules = Self {
            levels,
            regeneration: PipRules {
                per_pip_per_second: positive(&regeneration, "health_per_pip_per_second")?,
                regeneration_cap_pips: number(&regeneration, "regeneration_cap_pips")?,
                degeneration_cap_pips: number(&regeneration, "degeneration_cap_pips")?,
            },
            natural_regeneration: NaturalRegeneration {
                starts_after_seconds: not_negative(&natural, "starts_after_seconds")?,
                step_every_seconds: positive(&natural, "step_every_seconds")?,
                pips_per_step: number(&natural, "pips_per_step")?,
                maximum_pips: number(&natural, "maximum_pips")?,
            },
        };
        Ok(rules)
    }

    /// Base maximum health at a level, when the file states that level.
    pub fn base_health(&self, level: u32) -> Option<u32> {
        self.levels.get(&level).copied()
    }
}

/// `energy-rules.json`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct EnergyRules {
    /// Every body's maximum energy before what it states on itself.
    pub base_maximum_energy: u32,
    /// Every body's regeneration before what it states on itself, in pips.
    pub base_regeneration_pips: u32,
    /// The pip and its caps.
    pub regeneration: PipRules,
    /// Maximum energy overcast gives back, per `overcast_every_seconds`.
    pub overcast_recovers: u32,
    /// See `overcast_recovers`.
    pub overcast_every_seconds: f32,
}

impl EnergyRules {
    /// Read and check `energy-rules.json`.
    pub fn load(path: impl AsRef<Path>) -> Result<Self, String> {
        let path = path.as_ref();
        let document = read(path)?;
        let base = document.record("base")?;
        let regeneration = document.record("regeneration")?;
        let overcast = document.record("overcast")?;

        // The file states one pip as an amount per a number of seconds, as the wiki does ("1 Energy
        // every 3 seconds"); held as a rate per second like health's.
        let per_pip: f32 = not_negative(&regeneration, "energy_per_pip")?;
        let every: f32 = positive(&regeneration, "every_seconds")?;
        Ok(Self {
            base_maximum_energy: number(&base, "maximum_energy")?,
            base_regeneration_pips: number(&base, "regeneration_pips")?,
            regeneration: PipRules {
                per_pip_per_second: per_pip / every,
                regeneration_cap_pips: number(&regeneration, "regeneration_cap_pips")?,
                degeneration_cap_pips: number(&regeneration, "degeneration_cap_pips")?,
            },
            overcast_recovers: number(&overcast, "recovers_maximum_energy")?,
            overcast_every_seconds: positive(&overcast, "every_seconds")?,
        })
    }
}

/// One row of a hard-mode level table: normal levels `from..=to` become `hard_from..=hard_to`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LevelShift {
    /// The lowest normal-mode level of the row.
    pub from: u32,
    /// The highest normal-mode level of the row.
    pub to: u32,
    /// The lowest hard-mode level.
    pub hard_from: u32,
    /// The highest hard-mode level; the same as `hard_from` for a row that states one level.
    pub hard_to: u32,
}

/// `hard-mode-rules.json`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct HardModeRules {
    /// The allies' level table.
    pub allies: Vec<LevelShift>,
    /// The non-boss foes' level table.
    pub foes: Vec<LevelShift>,
    /// The bosses' level table.
    pub bosses: Vec<LevelShift>,
    /// Extra maximum health per level above `extra_health_above_level`.
    pub extra_health_per_level: u32,
    /// See `extra_health_per_level`.
    pub extra_health_above_level: u32,
    /// A body below this normal-mode level gets `base_armor`.
    pub base_armor_below_level: u32,
    /// See `base_armor_below_level`.
    pub base_armor: u32,
    /// Movement speed added, in percent.
    pub movement_speed_increase_percent: f32,
    /// Attack speed added, in percent.
    pub attack_speed_increase_percent: f32,
    /// A skill that activates in more than this many seconds is multiplied by `activation_multiplier`.
    pub activation_halved_above_seconds: f32,
    /// See `activation_halved_above_seconds`.
    pub activation_multiplier: f32,
    /// Experience multiplier.
    pub experience_multiplier: f32,
    /// Shrines stop resurrecting when every party member has this death penalty, in percent.
    pub shrines_stop_at_party_death_penalty_percent: u32,
    /// The reward multipliers, by the file's names.
    pub rewards: BTreeMap<String, f32>,
}

impl HardModeRules {
    /// Read and check `hard-mode-rules.json`.
    pub fn load(path: impl AsRef<Path>) -> Result<Self, String> {
        let path = path.as_ref();
        let document = read(path)?;
        let levels = document.record("levels")?;
        let health = document.record("health")?;
        let armor = document.record("armor")?;
        let speed = document.record("speed")?;
        let activation = document.record("activation")?;
        let experience = document.record("experience")?;
        let death = document.record("death")?;
        let rewards_record = document.record("rewards")?;

        // Every reward is a named multiplier; the names are the file's.
        let reward_fields = document
            .record("")?
            .fields("rewards")?
            .ok_or_else(|| refusal(path, "rewards", "states no reward"))?;
        let mut rewards = BTreeMap::new();
        for (name, _) in reward_fields {
            let value: f32 = not_negative(&rewards_record, &name)?;
            rewards.insert(name, value);
        }

        Ok(Self {
            allies: shifts(path, &levels, "allies")?,
            foes: shifts(path, &levels, "foes")?,
            bosses: shifts(path, &levels, "bosses")?,
            extra_health_per_level: number(&health, "extra_health_per_level_above")?,
            extra_health_above_level: number(&health, "above_level")?,
            base_armor_below_level: number(&armor, "base_armor_below_level")?,
            base_armor: number(&armor, "base_armor")?,
            movement_speed_increase_percent: not_negative(
                &speed,
                "movement_speed_increase_percent",
            )?,
            attack_speed_increase_percent: not_negative(&speed, "attack_speed_increase_percent")?,
            activation_halved_above_seconds: not_negative(&activation, "halved_above_seconds")?,
            activation_multiplier: positive(&activation, "activation_multiplier")?,
            experience_multiplier: not_negative(&experience, "multiplier")?,
            shrines_stop_at_party_death_penalty_percent: number(
                &death,
                "shrines_stop_at_party_death_penalty_percent",
            )?,
            rewards,
        })
    }
}

/// One level table, each row checked.
fn shifts(path: &Path, levels: &Record<'_>, table: &str) -> Result<Vec<LevelShift>, String> {
    let rows = levels.rows(table)?;
    if rows.is_empty() {
        return Err(refusal(path, &format!("levels.{table}"), "states no row"));
    }
    let mut shifts = Vec::with_capacity(rows.len());
    for row in &rows {
        let from: u32 = number(row, "from")?;
        let to: u32 = number(row, "to")?;
        // A row states one hard-mode level (`hard`) or a range (`hard_from`, `hard_to`), never both.
        let (hard_from, hard_to) = match row.text("hard")? {
            Some(_) => {
                if row.text("hard_from")?.is_some() || row.text("hard_to")?.is_some() {
                    return Err(refusal(
                        path,
                        row.at(),
                        "states both 'hard' and a hard range",
                    ));
                }
                let hard: u32 = number(row, "hard")?;
                (hard, hard)
            }
            None => (number(row, "hard_from")?, number(row, "hard_to")?),
        };
        if from > to || hard_from > hard_to {
            return Err(refusal(
                path,
                row.at(),
                "states a range whose start is past its end",
            ));
        }
        shifts.push(LevelShift {
            from,
            to,
            hard_from,
            hard_to,
        });
    }
    Ok(shifts)
}

/// Read a file, naming it in the refusal.
fn read(path: &Path) -> Result<Document, String> {
    Document::read(path).map_err(|error| error.to_string())
}

/// A value a rule cannot be without, as a number of the type asked for.
fn number<T: FromStr>(record: &Record<'_>, field: &str) -> Result<T, String> {
    let text = record.required(field)?;
    text.parse::<T>().map_err(|_| {
        format!(
            "> Config: {}.{field} is '{text}', which is not a number this rule can hold",
            record.at()
        )
    })
}

/// A number that cannot be below zero.
fn not_negative(record: &Record<'_>, field: &str) -> Result<f32, String> {
    let value: f32 = number(record, field)?;
    if !value.is_finite() || value < 0.0 {
        return Err(format!(
            "> Config: {}.{field} is {value}, but it cannot be below 0",
            record.at()
        ));
    }
    Ok(value)
}

/// A number that must be above zero: a rate or a period a rule divides by.
fn positive(record: &Record<'_>, field: &str) -> Result<f32, String> {
    let value = not_negative(record, field)?;
    if value == 0.0 {
        return Err(format!(
            "> Config: {}.{field} is 0, but it must be above 0",
            record.at()
        ));
    }
    Ok(value)
}

/// A refusal that names the file and where in it.
fn refusal(path: &Path, at: &str, what: &str) -> String {
    format!("> Config: {} in {} {what}", at, path.display())
}

#[cfg(test)]
mod tests {
    use super::*;

    const PACK: &str = "../config/flavors/Vanilla/World";

    /// The Vanilla flavor's three files read, with the wiki's numbers where the code can see them.
    #[test]
    fn the_vanilla_rules_read() {
        let rules = BodyRules::load(PACK).expect("the Vanilla rules read");

        assert_eq!(rules.health.levels.len(), 38);
        assert_eq!(rules.health.base_health(1), Some(100));
        assert_eq!(rules.health.base_health(20), Some(480));
        assert_eq!(rules.health.base_health(42), Some(920));
        assert_eq!(rules.health.base_health(35), None);
        assert_eq!(rules.health.regeneration.per_pip_per_second, 2.0);
        assert_eq!(rules.health.regeneration.regeneration_cap_pips, 10);
        assert_eq!(rules.health.natural_regeneration.maximum_pips, 7);

        assert_eq!(rules.energy.base_maximum_energy, 20);
        assert_eq!(rules.energy.base_regeneration_pips, 2);
        assert!((rules.energy.regeneration.per_pip_per_second - 1.0 / 3.0).abs() < 1e-6);

        assert_eq!(rules.hard_mode.foes.len(), 11);
        assert_eq!(
            rules.hard_mode.foes.last(),
            Some(&LevelShift {
                from: 34,
                to: 34,
                hard_from: 36,
                hard_to: 40
            })
        );
        assert_eq!(rules.hard_mode.extra_health_per_level, 20);
        assert_eq!(rules.hard_mode.experience_multiplier, 1.5);
        assert_eq!(rules.hard_mode.rewards.len(), 4);
    }

    /// A pack without one of the files does not open.
    #[test]
    fn a_missing_rules_file_is_refused() {
        let error = HealthRules::load(format!("{PACK}/does-not-exist.json"))
            .expect_err("a missing file is refused");
        assert!(error.contains("does-not-exist"), "{error}");
    }

    /// A health below 1 is refused, naming the row.
    #[test]
    fn a_health_below_one_is_refused() {
        let folder = std::env::temp_dir().join(format!("kryta-health-{}", std::process::id()));
        std::fs::create_dir_all(&folder).expect("a temporary folder");
        let path = folder.join(HEALTH_RULES_FILE);
        std::fs::write(
            &path,
            r#"{"levels": [{"level": 1, "health": 0}],
                "regeneration": {"health_per_pip_per_second": 2, "regeneration_cap_pips": 10, "degeneration_cap_pips": 10},
                "natural_regeneration": {"starts_after_seconds": 5, "step_every_seconds": 2, "pips_per_step": 1, "maximum_pips": 7}}"#,
        )
        .expect("the file writes");
        let error = HealthRules::load(&path).expect_err("health 0 is refused");
        let _ = std::fs::remove_dir_all(&folder);
        assert!(error.contains("below 1"), "{error}");
    }
}

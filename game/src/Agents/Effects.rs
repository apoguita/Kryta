//! Lasting effects on a body: the reference's `Aura` and `AuraApplication`
//! (`Spells/Auras/SpellAuras.{h,cpp}`), with the game's numbers
//! (`docs/port/31-mechanics-model.md`, "what lasts"; `docs/decisions/0020-the-mechanics-model.md`).
//!
//! An effect is put on a body, renewed and taken off; while it lasts its standing changes are modifiers
//! of the body (`Unit::handle_flat`, the reference's `AuraEffect::HandleEffect` through
//! `Unit::HandleStatFlatModifier`), and regeneration is the body's sum of pips (departure 4). What each
//! effect changes is its skill's own file (`skill.json`, `does.lasting`); how a client is shown it -
//! the marks it draws and the bits of the status word - is the pack's `effects.json`, both read once at
//! start-up (`World::load_life`). This file parses text and holds no number of its own.
//!
//! The messages each change sends, and their order, are the retail recordings of 2026-12-02
//! (`docs/evidence/recordings-2026-12-02/isle-conditions-torches-death.md`, tests 25, 26 and 29):
//!
//! - **put on**: `0x0042`, the class's marks when it is the first of its class (`[6, 1]`, `[6, 9]` for a
//!   hex, `torches.jsonl` seq 77-78; `[6, 13]` for an enchantment, `master-of-hexes-death.jsonl`
//!   seq 425), the skill's own mark (`students.jsonl` seq 176), the status word when it changed (seq
//!   177), the maximum Health when it changed (seq 2266), the regeneration when it changed or the maximum
//!   it is told over did (seq 178, 2267), and the walking speed when it changed (seq 1387);
//! - **renewed**: `0x0043` alone (seq 191);
//! - **taken off**: `0x0044`, the class's marks when it was the last of its class (`torches.jsonl` seq
//!   323-324, and only then: seq 1024 against 1031-1034), the skill's own mark (`students.jsonl` seq 339),
//!   the status word, the maximum, the regeneration and the speed as above (seq 340-341, 2477-2478,
//!   1567-1569).

use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;

use super::Agent;
use super::stat_system::{FlatModifier, UnitMod};
use super::unit::{BodyRules, Fields, Unit};
use crate::server::packets::{agent_packets, effect_packets, skill_packets};
use crate::skills::factory::value_at_rank;

/// The name of the file in a world pack that says how a client is shown an effect.
pub const EFFECTS_FILE: &str = "effects.json";

/// The kind of a lasting effect: the skill file's `does.lasting.kind`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum EffectClass {
    /// A condition.
    Condition,
    /// A hex.
    Hex,
    /// An enchantment.
    Enchantment,
    /// A stance.
    Stance,
}

impl EffectClass {
    const ALL: [(EffectClass, &'static str); 4] = [
        (EffectClass::Condition, "condition"),
        (EffectClass::Hex, "hex"),
        (EffectClass::Enchantment, "enchantment"),
        (EffectClass::Stance, "stance"),
    ];

    fn from_name(name: &str) -> Option<Self> {
        Self::ALL
            .iter()
            .find(|(_, known)| *known == name)
            .map(|(class, _)| *class)
    }
}

/// How a client is shown a class: the marks and bits the first of it brings and the last takes away.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClassMarks {
    /// `0x009F` kind 6 ids, in the order they are sent.
    pub marks: Vec<u32>,
    /// Bits of the status word while any effect of the class is on.
    pub status: u32,
    /// Bits more while one of the class degenerates Health.
    pub degeneration_status: u32,
}

/// One skill's lasting effect: what it is, what it changes, and how a client is shown it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EffectKind {
    /// The skill.
    pub skill: u16,
    /// Its class.
    pub class: EffectClass,
    /// Its own `0x009F` kind 6 id, if it has one.
    pub mark: Option<u32>,
    /// Its own bits of the status word.
    pub status: u32,
    /// Health regeneration (above zero) or degeneration (below), in pips.
    pub health_pips: i32,
    /// Maximum Health lowered by this percentage of itself, and by no more than the cap.
    pub max_health_percent: i32,
    /// The most a lowered maximum loses.
    pub max_health_cap: Option<i32>,
    /// Walking speed changed by this percentage.
    pub speed_percent: i32,
    /// Where the Health pips are a progression by rank: the record's two ends, rank 0 and rank 15, and
    /// `health_pips` is then only their sign (Putrid Bile's "1...3" from the scale).
    pub health_ranked: Option<(u32, u32)>,
    /// The attributes it raises, by the client's attribute id, in id order: the order retail sends
    /// their `0x003B` (`practice-target.jsonl` seq 105-111).
    pub attributes: Vec<u32>,
    /// How far it raises them, where the amount is one number.
    pub attribute_raise: i32,
    /// Where the raise is a progression by rank: the record's two ends.
    pub attribute_ranked: Option<(u32, u32)>,
    /// The highest rank the raise takes an attribute to.
    pub attribute_cap: Option<u32>,
    /// The standing changes the skill states that the body does not hold yet, by their term: carried so
    /// the world can say what it leaves out.
    pub unheld: Vec<String>,
}

impl EffectKind {
    /// The Health pips at a rank: the progression's value with the stated sign, or the one number.
    pub fn health_pips_at(&self, rank: u32) -> i32 {
        match self.health_ranked {
            Some((low, high)) => {
                let pips = i32::try_from(value_at_rank(low, high, rank)).unwrap_or(i32::MAX);
                if self.health_pips < 0 { -pips } else { pips }
            }
            None => self.health_pips,
        }
    }

    /// The attribute raise at a rank.
    pub fn attribute_raise_at(&self, rank: u32) -> i32 {
        match self.attribute_ranked {
            Some((low, high)) => i32::try_from(value_at_rank(low, high, rank)).unwrap_or(i32::MAX),
            None => self.attribute_raise,
        }
    }
}

/// The client's attribute ids by the names a skill file writes: Headquarter's `AttributeID`
/// (`research/Headquarter/include/client/constants.h:53-97`), which retail's `0x003B` confirms for the
/// seven weapon attributes (`practice-target.jsonl` seq 105-111: 18, 19, 20, 25, 29, 37, 41).
pub const ATTRIBUTE_IDS: [(&str, u32); 42] = [
    ("Fast Casting", 0),
    ("Illusion Magic", 1),
    ("Domination Magic", 2),
    ("Inspiration Magic", 3),
    ("Blood Magic", 4),
    ("Death Magic", 5),
    ("Soul Reaping", 6),
    ("Curses", 7),
    ("Air Magic", 8),
    ("Earth Magic", 9),
    ("Fire Magic", 10),
    ("Water Magic", 11),
    ("Energy Storage", 12),
    ("Healing Prayers", 13),
    ("Smiting Prayers", 14),
    ("Protection Prayers", 15),
    ("Divine Favor", 16),
    ("Strength", 17),
    ("Axe Mastery", 18),
    ("Hammer Mastery", 19),
    ("Swordsmanship", 20),
    ("Tactics", 21),
    ("Beast Mastery", 22),
    ("Expertise", 23),
    ("Wilderness Survival", 24),
    ("Marksmanship", 25),
    ("Dagger Mastery", 29),
    ("Deadly Arts", 30),
    ("Shadow Arts", 31),
    ("Communing", 32),
    ("Restoration Magic", 33),
    ("Channeling Magic", 34),
    ("Critical Strikes", 35),
    ("Spawning Power", 36),
    ("Spear Mastery", 37),
    ("Command", 38),
    ("Motivation", 39),
    ("Leadership", 40),
    ("Scythe Mastery", 41),
    ("Wind Prayers", 42),
    ("Earth Prayers", 43),
    ("Mysticism", 44),
];

/// The record's two ends of an amount a part names, when the part writes a progression ("1...3").
fn ranked_ends(
    part: &crate::skills::Part,
    record: &crate::data_stores::skill_table::SkillRecord,
) -> Option<(u32, u32)> {
    use crate::skills::Source;
    if !part.value.contains("...") {
        return None;
    }
    match part.from {
        Source::Scale => Some((record.scale0, record.scale15)),
        Source::BonusScale => Some((record.bonus_scale0, record.bonus_scale15)),
        Source::Duration => Some((record.duration0, record.duration15)),
        _ => None,
    }
}

/// Every effect a world can put on a body, by skill, and its classes.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct EffectRules {
    classes: BTreeMap<EffectClass, ClassMarks>,
    kinds: BTreeMap<u16, EffectKind>,
}

/// A number the skill file writes as text: a whole number, signed, with or without a percent sign.
fn whole(value: &str, at: &str) -> Result<i32, String> {
    value
        .trim()
        .trim_end_matches('%')
        .trim_start_matches('+')
        .parse::<i32>()
        .map_err(|_| format!("{at}: '{value}' is not one number; an effect is held only with one"))
}

impl EffectRules {
    /// Read `effects.json` against the world's skills: each row names a skill whose file says what its
    /// lasting effect is and changes.
    pub fn from_json(text: &str, skills: &crate::skills::Catalog) -> Result<Self, String> {
        let file: Value =
            serde_json::from_str(text).map_err(|error| format!("{EFFECTS_FILE}: {error}"))?;
        let top = Fields::new(
            &file,
            EFFECTS_FILE,
            &["note", "information", "classes", "effects"],
        )?;

        let mut classes = BTreeMap::new();
        let stated = top
            .value("classes")
            .as_object()
            .ok_or("classes is not an object")?;
        for (name, row) in stated {
            let class = EffectClass::from_name(name)
                .ok_or_else(|| format!("classes has a class it does not know: {name}"))?;
            let row = Fields::new(
                row,
                &format!("classes.{name}"),
                &["marks", "status", "degeneration_status"],
            )?;
            let marks = row
                .value("marks")
                .as_array()
                .ok_or_else(|| format!("classes.{name}.marks is not a list"))?
                .iter()
                .map(|mark| {
                    mark.as_u64()
                        .and_then(|mark| u32::try_from(mark).ok())
                        .ok_or_else(|| {
                            format!("classes.{name}.marks holds a value that is not a mark id")
                        })
                })
                .collect::<Result<Vec<u32>, String>>()?;
            classes.insert(
                class,
                ClassMarks {
                    marks,
                    status: row.count("status")?,
                    degeneration_status: row.count("degeneration_status")?,
                },
            );
        }
        for (class, name) in EffectClass::ALL {
            if !classes.contains_key(&class) {
                return Err(format!("classes lacks the class {name}"));
            }
        }

        let mut kinds = BTreeMap::new();
        let rows = top
            .value("effects")
            .as_array()
            .ok_or("effects is not a list")?;
        for (index, row) in rows.iter().enumerate() {
            let at = format!("effects[{index}]");
            let row = Fields::new(row, &at, &["skill", "name", "mark", "status", "seen"])?;
            let skill = u16::try_from(row.count("skill")?)
                .map_err(|_| format!("{at}.skill is not a skill id"))?;
            let kind = Self::kind_of(
                skill,
                skills,
                row.optional_count("mark")?,
                row.count("status")?,
            )?;
            if kinds.insert(skill, kind).is_some() {
                return Err(format!("{at}: skill {skill} is stated twice"));
            }
        }
        Ok(Self { classes, kinds })
    }

    /// What one skill's file says its lasting effect is and changes.
    fn kind_of(
        skill: u16,
        skills: &crate::skills::Catalog,
        mark: Option<u32>,
        status: u32,
    ) -> Result<EffectKind, String> {
        let at = format!("skill {skill}");
        let held = skills
            .get(u32::from(skill))
            .ok_or_else(|| format!("{at}: the world has no such skill"))?;
        let record = &held.client;
        let does = held
            .does
            .as_ref()
            .ok_or_else(|| format!("{at}: its file does not say what it does"))?;
        let [lasting] = does.lasting.as_slice() else {
            return Err(format!(
                "{at}: its file states {} lasting effects, and one is held",
                does.lasting.len()
            ));
        };
        let class = EffectClass::from_name(&lasting.kind.is).ok_or_else(|| {
            format!(
                "{at}: a lasting {} is not a class an effect is held as",
                lasting.kind.is
            )
        })?;
        let mut kind = EffectKind {
            skill,
            class,
            mark,
            status,
            health_pips: 0,
            max_health_percent: 0,
            max_health_cap: None,
            speed_percent: 0,
            health_ranked: None,
            attributes: Vec::new(),
            attribute_raise: 0,
            attribute_ranked: None,
            attribute_cap: None,
            unheld: Vec::new(),
        };
        use crate::skills::does::PartKind;
        for change in &lasting.changes {
            let part = |wanted: PartKind| change.by.iter().find(|part| part.part == wanted);
            let named = format!("{at}: {}", change.change.is);
            match change.change.is.as_str() {
                "health_degeneration" | "health_regeneration" => {
                    let base =
                        part(PartKind::Base).ok_or_else(|| format!("{named} states no amount"))?;
                    // A progression ("1...3", Putrid Bile) is read at the caster's rank from the
                    // record's two ends; one number is the amount.
                    kind.health_ranked = ranked_ends(base, record);
                    let pips = if kind.health_ranked.is_some() {
                        1
                    } else {
                        whole(&base.value, &named)?
                    };
                    // The file writes a degeneration signed (`-4`); a regeneration has no sign.
                    kind.health_pips = if change.change.is == "health_degeneration" {
                        -pips.abs()
                    } else {
                        pips
                    };
                }
                // Attribute ranks raised while it lasts, where the file names the attributes (Seven
                // Weapon Stance's seven weapon attributes); a change that names none (Weakness's
                // "all attributes") is not held.
                "attribute_ranks"
                    if change
                        .applies_to
                        .as_ref()
                        .and_then(|term| term.with.as_ref())
                        .is_some() =>
                {
                    let names = change
                        .applies_to
                        .as_ref()
                        .and_then(|term| term.with.as_deref())
                        .unwrap_or_default();
                    let mut ids = Vec::new();
                    for name in names.split(", ").flat_map(|name| name.split(" and ")) {
                        let name = name.trim();
                        let id = ATTRIBUTE_IDS
                            .iter()
                            .find(|(known, _)| *known == name)
                            .map(|(_, id)| *id)
                            .ok_or_else(|| format!("{named}: '{name}' is not an attribute"))?;
                        ids.push(id);
                    }
                    ids.sort_unstable();
                    ids.dedup();
                    kind.attributes = ids;
                    let base =
                        part(PartKind::Base).ok_or_else(|| format!("{named} states no amount"))?;
                    kind.attribute_ranked = ranked_ends(base, record);
                    if kind.attribute_ranked.is_none() {
                        kind.attribute_raise = whole(&base.value, &named)?;
                    }
                    // "rank 20": the most a raised attribute reaches.
                    kind.attribute_cap = part(PartKind::Maximum)
                        .map(|cap| {
                            cap.value
                                .trim()
                                .trim_start_matches("rank")
                                .trim()
                                .parse::<u32>()
                                .map_err(|_| format!("{named}: '{}' is not a rank", cap.value))
                        })
                        .transpose()?;
                }
                "maximum_health" => {
                    let percent = part(PartKind::Percent)
                        .ok_or_else(|| format!("{named} states no percentage"))?;
                    kind.max_health_percent = whole(&percent.value, &named)?;
                    kind.max_health_cap = part(PartKind::Cap)
                        .map(|cap| whole(&cap.value, &named))
                        .transpose()?;
                }
                "movement_speed" => {
                    let percent = part(PartKind::Percent)
                        .ok_or_else(|| format!("{named} states no percentage"))?;
                    kind.speed_percent = whole(&percent.value, &named)?;
                }
                other => kind.unheld.push(other.to_owned()),
            }
        }
        Ok(kind)
    }

    /// An effect of one skill, if the world holds it.
    pub fn kind(&self, skill: u32) -> Option<&EffectKind> {
        u16::try_from(skill)
            .ok()
            .and_then(|skill| self.kinds.get(&skill))
    }

    /// How many effects the world holds.
    pub fn len(&self) -> usize {
        self.kinds.len()
    }

    /// Whether it holds none.
    pub fn is_empty(&self) -> bool {
        self.kinds.is_empty()
    }

    /// Every effect, by skill.
    pub fn iter(&self) -> impl Iterator<Item = &EffectKind> {
        self.kinds.values()
    }

    fn class(&self, class: EffectClass) -> &ClassMarks {
        &self.classes[&class]
    }
}

/// The effect ids a copy hands out. Rurik: "Buff ids must be small and dense, or the client asserts at
/// GmEffect:3030" (`rurik.md`, section 3, "Effects"); retail's own scheme is not known (the recordings
/// show 100 to 160 in use, and an id reused once it is free, `students.jsonl` seq 152-175).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EffectIds {
    first: u32,
    used: BTreeSet<u32>,
}

impl Default for EffectIds {
    fn default() -> Self {
        Self::starting_at(1)
    }
}

impl EffectIds {
    /// Ids from `first` up, the lowest free first.
    pub fn starting_at(first: u32) -> Self {
        Self {
            first,
            used: BTreeSet::new(),
        }
    }

    fn take(&mut self) -> u32 {
        let mut id = self.first;
        while self.used.contains(&id) {
            id += 1;
        }
        self.used.insert(id);
        id
    }

    pub(crate) fn free(&mut self, id: u32) {
        self.used.remove(&id);
    }
}

/// One effect on a body (`Aura`).
#[derive(Debug, Clone, PartialEq)]
pub struct Effect {
    /// The id the client knows it by.
    pub id: u32,
    /// Its skill.
    pub skill: u16,
    /// Its rank.
    pub rank: u32,
    /// Its duration, as the client is told it.
    pub seconds: f32,
    /// When it ends, on the copy's clock.
    pub ends_ms: u64,
    /// The map's area that put it on, if one did.
    pub area: Option<usize>,
    /// The maximum Health it took, to give back.
    max_health_taken: i32,
    /// The Health pips it put on the body at its rank, to take off.
    health_pips: i32,
    /// The attribute ranks it raised, and by how much, to lower again.
    raised: Vec<(u32, i32)>,
}

/// The effects on one body, in the order they were put on, and what its client was last told of its
/// regeneration.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BodyEffects {
    effects: Vec<Effect>,
    /// The pips the client was last told (`0x00A2` 44): zero until it is told anything.
    sent_pips: i32,
    /// The body's walking speed with no effect on it, kept while an effect changes it.
    unmodified_speed: Option<f32>,
}

/// What a taking-off is part of.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Removal {
    /// The effect ended or was taken off: the whole batch.
    Ended,
    /// The body died: the death tick sends the maximums and the regeneration itself
    /// (`master-of-hexes-death.jsonl` seq 334-343), so they are left out here.
    Death,
}

impl BodyEffects {
    /// The effects, oldest first.
    pub fn effects(&self) -> &[Effect] {
        &self.effects
    }

    /// The effect an area put on, if it is on.
    pub fn from_area(&self, area: usize) -> Option<&Effect> {
        self.effects.iter().find(|effect| effect.area == Some(area))
    }

    /// The pips the client was last told.
    pub fn sent_pips(&self) -> i32 {
        self.sent_pips
    }

    /// The client has been told this regeneration by a message of another batch (the death tick).
    pub fn told_pips(&mut self, pips: i32) {
        self.sent_pips = pips;
    }

    /// The status word the effects make: every class's and skill's bits ORed.
    pub fn status(&self, rules: &EffectRules) -> u32 {
        self.effects
            .iter()
            .filter_map(|effect| Some((effect, rules.kind(u32::from(effect.skill))?)))
            .fold(0, |word, (effect, kind)| {
                let class = rules.class(kind.class);
                let degenerating = if effect.health_pips < 0 {
                    class.degeneration_status
                } else {
                    0
                };
                word | class.status | kind.status | degenerating
            })
    }

    fn of_class(&self, rules: &EffectRules, class: EffectClass) -> usize {
        self.effects
            .iter()
            .filter(|effect| {
                rules
                    .kind(u32::from(effect.skill))
                    .is_some_and(|kind| kind.class == class)
            })
            .count()
    }

    /// The regeneration message, when what the client was told differs from the body's pips now or the
    /// maximum it is told over changed: pips times Health a pip moves a second over maximum Health
    /// (`students.jsonl` seq 178 and 2267).
    pub fn regeneration(
        &mut self,
        unit: &Unit,
        body: &BodyRules,
        agent: u32,
        max_changed: bool,
    ) -> Option<Vec<u8>> {
        let pips = unit.health_pips(body);
        if pips == self.sent_pips && !(max_changed && pips != 0) {
            return None;
        }
        self.sent_pips = pips;
        Some(regeneration_frame(unit, body, agent, pips))
    }

    /// The walking speed every effect on the body makes, against its speed with none; `None` when it did
    /// not change.
    fn speed(&mut self, rules: &EffectRules, agent: &mut Agent) -> Option<Vec<u8>> {
        let percents: Vec<i32> = self
            .effects
            .iter()
            .filter_map(|effect| rules.kind(u32::from(effect.skill)))
            .map(|kind| kind.speed_percent)
            .filter(|percent| *percent != 0)
            .collect();
        if percents.is_empty() && self.unmodified_speed.is_none() {
            return None;
        }
        let unmodified = *self.unmodified_speed.get_or_insert(agent.speed_base);
        let speed = percents.iter().fold(unmodified, |speed, percent| {
            speed * (100 + percent) as f32 / 100.0
        });
        if percents.is_empty() {
            self.unmodified_speed = None;
        }
        if speed == agent.speed_base {
            return None;
        }
        agent.speed_base = speed;
        Some(effect_packets::agent_update_speed_base(
            agent.agent_id,
            speed,
        ))
    }

    /// Put an effect on the body (`Unit::_AddAura`, `Aura::_ApplyForTarget`): its changes go on the
    /// body, and the client is told in the recorded order. `now_ms` is the copy's clock.
    #[allow(clippy::too_many_arguments)]
    pub fn apply(
        &mut self,
        rules: &EffectRules,
        body: &BodyRules,
        ids: &mut EffectIds,
        kind: &EffectKind,
        rank: u32,
        seconds: f32,
        area: Option<usize>,
        now_ms: u64,
        unit: &mut Unit,
        agent: &mut Agent,
    ) -> Vec<Vec<u8>> {
        self.apply_shown(
            rules, body, ids, kind, rank, seconds, area, now_ms, unit, agent, true,
        )
    }

    /// Put an effect on a creature: the same changes and messages less the body's own effect list -
    /// no `0x0042` (Putrid Bile on agent 29, `own-skill.jsonl` seq 68-71: the hex's marks, the status
    /// word and the degeneration, and no `0x0042`; Rurik, "on a foe, 0x0042 is not sent but [6] still
    /// is", `docs/evidence/isle-of-the-nameless/rurik.md`, section 3).
    #[allow(clippy::too_many_arguments)]
    pub fn apply_to_creature(
        &mut self,
        rules: &EffectRules,
        body: &BodyRules,
        ids: &mut EffectIds,
        kind: &EffectKind,
        rank: u32,
        seconds: f32,
        now_ms: u64,
        unit: &mut Unit,
        agent: &mut Agent,
    ) -> Vec<Vec<u8>> {
        self.apply_shown(
            rules, body, ids, kind, rank, seconds, None, now_ms, unit, agent, false,
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn apply_shown(
        &mut self,
        rules: &EffectRules,
        body: &BodyRules,
        ids: &mut EffectIds,
        kind: &EffectKind,
        rank: u32,
        seconds: f32,
        area: Option<usize>,
        now_ms: u64,
        unit: &mut Unit,
        agent: &mut Agent,
        listed: bool,
    ) -> Vec<Vec<u8>> {
        let id = ids.take();
        let first_of_class = self.of_class(rules, kind.class) == 0;
        let status_before = self.status(rules);
        let max_before = unit.max_health();

        let health_pips = kind.health_pips_at(rank);
        if health_pips != 0 {
            unit.handle_flat(
                body,
                UnitMod::HealthRegeneration,
                FlatModifier::Total,
                f64::from(health_pips),
                true,
            );
        }
        // Each attribute raised by the amount at the rank, to the cap and never down by a cap below
        // where the rank already is (Seven Weapon Stance: "attributes are still capped at rank 20").
        let raise = kind.attribute_raise_at(rank);
        let mut raised = Vec::new();
        for attribute in &kind.attributes {
            let (_, effective) = unit.attribute(*attribute);
            let mut to = i64::from(effective) + i64::from(raise);
            if let Some(cap) = kind.attribute_cap {
                to = to.min(i64::from(cap.max(effective)));
            }
            let by = i32::try_from(to - i64::from(effective)).unwrap_or(0);
            unit.raise_attribute(*attribute, by);
            raised.push((*attribute, by));
        }
        let mut max_health_taken = 0;
        if kind.max_health_percent != 0 {
            let taken = i64::from(max_before) * i64::from(-kind.max_health_percent) / 100;
            let taken = kind
                .max_health_cap
                .map_or(taken, |cap| taken.min(i64::from(cap)));
            max_health_taken = i32::try_from(taken).unwrap_or(0);
            unit.handle_flat(
                body,
                UnitMod::Health,
                FlatModifier::Total,
                f64::from(-max_health_taken),
                true,
            );
        }
        self.effects.push(Effect {
            id,
            skill: kind.skill,
            rank,
            seconds,
            ends_ms: now_ms + (f64::from(seconds) * 1000.0).round() as u64,
            area,
            max_health_taken,
            health_pips,
            raised: raised.clone(),
        });

        let target = agent.agent_id;
        let mut frames = Vec::new();
        if listed {
            frames.push(effect_packets::effect_applied(
                target, kind.skill, rank, id, seconds,
            ));
        }
        if first_of_class {
            for mark in &rules.class(kind.class).marks {
                frames.push(agent_packets::agent_property_update_int(
                    effect_packets::PROPERTY_MARK_ON,
                    target,
                    *mark,
                ));
            }
        }
        if let Some(mark) = kind.mark {
            frames.push(agent_packets::agent_property_update_int(
                effect_packets::PROPERTY_MARK_ON,
                target,
                mark,
            ));
        }
        let status = self.status(rules);
        if status != status_before {
            frames.push(agent_packets::agent_update_effects(target, status).1);
        }
        // The raised attributes, after the effect and before the maximum (`practice-target.jsonl`
        // seq 104-112).
        frames.extend(attribute_frames(unit, target, &raised));
        let max_changed = unit.max_health() != max_before;
        if max_changed {
            frames.push(agent_packets::agent_property_update_int(
                agent_packets::AGENT_PROPERTY_HEALTH,
                target,
                unit.max_health().max(0) as u32,
            ));
        }
        frames.extend(self.regeneration(unit, body, target, max_changed));
        frames.extend(self.speed(rules, agent));
        frames
    }

    /// Renew an effect for its whole duration from `from_ms` (`Aura::RefreshDuration`): `0x0043` alone
    /// (`students.jsonl` seq 191).
    pub fn renew(&mut self, effect_id: u32, from_ms: u64, agent: u32) -> Option<Vec<u8>> {
        let effect = self
            .effects
            .iter_mut()
            .find(|effect| effect.id == effect_id)?;
        effect.ends_ms = from_ms + (f64::from(effect.seconds) * 1000.0).round() as u64;
        Some(effect_packets::effect_renewed(
            agent,
            effect.rank,
            effect.id,
            effect.seconds,
        ))
    }

    /// Take an effect off (`Unit::RemoveAura`, `Aura::_UnapplyForTarget`): its changes come off the
    /// body, its id is free again, and the client is told in the recorded order.
    #[allow(clippy::too_many_arguments)]
    pub fn remove(
        &mut self,
        rules: &EffectRules,
        body: &BodyRules,
        ids: &mut EffectIds,
        effect_id: u32,
        removal: Removal,
        unit: &mut Unit,
        agent: &mut Agent,
    ) -> Vec<Vec<u8>> {
        self.remove_shown(rules, body, ids, effect_id, removal, unit, agent, true)
    }

    /// Take an effect off a creature: no `0x0044`, as no `0x0042` put it on (Putrid Bile's end on
    /// agent 29, `own-skill.jsonl` seq 220-223: the marks off, the status word and the degeneration
    /// to 0).
    #[allow(clippy::too_many_arguments)]
    pub fn remove_from_creature(
        &mut self,
        rules: &EffectRules,
        body: &BodyRules,
        ids: &mut EffectIds,
        effect_id: u32,
        removal: Removal,
        unit: &mut Unit,
        agent: &mut Agent,
    ) -> Vec<Vec<u8>> {
        self.remove_shown(rules, body, ids, effect_id, removal, unit, agent, false)
    }

    #[allow(clippy::too_many_arguments)]
    fn remove_shown(
        &mut self,
        rules: &EffectRules,
        body: &BodyRules,
        ids: &mut EffectIds,
        effect_id: u32,
        removal: Removal,
        unit: &mut Unit,
        agent: &mut Agent,
        listed: bool,
    ) -> Vec<Vec<u8>> {
        let Some(at) = self
            .effects
            .iter()
            .position(|effect| effect.id == effect_id)
        else {
            return Vec::new();
        };
        let status_before = self.status(rules);
        let max_before = unit.max_health();
        let effect = self.effects.remove(at);
        ids.free(effect.id);
        let Some(kind) = rules.kind(u32::from(effect.skill)) else {
            return Vec::new();
        };
        if effect.health_pips != 0 {
            unit.handle_flat(
                body,
                UnitMod::HealthRegeneration,
                FlatModifier::Total,
                f64::from(effect.health_pips),
                false,
            );
        }
        let lowered: Vec<(u32, i32)> = effect
            .raised
            .iter()
            .map(|(attribute, by)| {
                unit.raise_attribute(*attribute, -by);
                (*attribute, -by)
            })
            .collect();
        if effect.max_health_taken != 0 {
            unit.handle_flat(
                body,
                UnitMod::Health,
                FlatModifier::Total,
                f64::from(-effect.max_health_taken),
                false,
            );
        }

        let target = agent.agent_id;
        let mut frames = Vec::new();
        if listed {
            frames.push(effect_packets::effect_removed(target, effect.id));
        }
        if self.of_class(rules, kind.class) == 0 {
            for mark in &rules.class(kind.class).marks {
                frames.push(agent_packets::agent_property_update_int(
                    effect_packets::PROPERTY_MARK_OFF,
                    target,
                    *mark,
                ));
            }
        }
        if let Some(mark) = kind.mark {
            frames.push(agent_packets::agent_property_update_int(
                effect_packets::PROPERTY_MARK_OFF,
                target,
                mark,
            ));
        }
        let status = self.status(rules);
        if status != status_before {
            // At a death the status keeps the dead bit (`master-of-hexes-death.jsonl` seq 343).
            let dead = if removal == Removal::Death {
                crate::server::packets::death_packets::STATUS_DEAD
            } else {
                0
            };
            frames.push(agent_packets::agent_update_effects(target, status | dead).1);
        }
        // The attributes back where they were, before the maximum (`practice-target.jsonl` seq
        // 325-333).
        frames.extend(attribute_frames(unit, target, &lowered));
        if removal == Removal::Ended {
            let max_changed = unit.max_health() != max_before;
            if max_changed {
                frames.push(agent_packets::agent_property_update_int(
                    agent_packets::AGENT_PROPERTY_HEALTH,
                    target,
                    unit.max_health().max(0) as u32,
                ));
            }
            frames.extend(self.regeneration(unit, body, target, max_changed));
        }
        frames.extend(self.speed(rules, agent));
        frames
    }

    /// The ids of the effects whose time ran out by `now_ms`, oldest first.
    pub fn ended(&self, now_ms: u64) -> Vec<u32> {
        self.effects
            .iter()
            .filter(|effect| effect.ends_ms <= now_ms)
            .map(|effect| effect.id)
            .collect()
    }
}

/// `0x003B` for each attribute an effect moved, with its ranks after the move.
fn attribute_frames(unit: &Unit, agent: u32, moved: &[(u32, i32)]) -> Vec<Vec<u8>> {
    moved
        .iter()
        .map(|(attribute, _)| {
            let (base, effective) = unit.attribute(*attribute);
            skill_packets::agent_update_attribute(agent, *attribute, base, effective)
        })
        .collect()
}

/// `0x00A2` 44: pips times Health a pip moves a second, over maximum Health.
pub fn regeneration_frame(unit: &Unit, body: &BodyRules, agent: u32, pips: i32) -> Vec<u8> {
    let rate = f64::from(pips) * f64::from(body.health.per_pip_per_second)
        / f64::from(unit.max_health().max(1));
    agent_packets::agent_property_update_float(
        effect_packets::PROPERTY_HEALTH_REGENERATION,
        agent,
        rate as f32,
    )
}

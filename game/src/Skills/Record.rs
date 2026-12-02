//! One skill, as its JSON file states it: the whole description of a skill.
//!
//! A skill is three layers, and the file holds all three (`docs/port/28-skill-system.md`):
//!
//! - `client`: the client's own record - type, target, costs, timings, amounts, visuals, icons and
//!   texts. For the game's skills it is generated from the client's table
//!   (`game/src/DataStores/SkillTable.rs`); for a skill a user makes it is written.
//! - `does`: what the skill does, in the terms of the mechanics model (`Does.rs`).
//! - `effect`: what the wiki's fields say each amount means, and what it causes and removes.
//! - `usage`: when a body uses it - HeroAI's record as it stands (`CustomSkill` and
//!   `CastConditions`, Py4GW Reforged `Py4GWCoreLib/HeroAI/custom_skill_src/skill_types.py` at
//!   `007b71d6`), with HeroAI's own field names and values.
//!
//! The file describes; it does not say how the server carries the skill out. That is the factory
//! (`Factory.rs`).

use std::collections::BTreeMap;

use serde_json::{json, Map, Value};

use crate::data_stores::skill_table::SkillRecord;

use super::does::Does;

/// What kind of value one of HeroAI's `CastConditions` fields holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConditionKind {
    /// `True` or `False`.
    Flag,
    /// A number.
    Number,
    /// A word, such as a weapon's name.
    Word,
    /// A list of skill ids.
    Skills,
}

/// Every field of HeroAI's `CastConditions`, in its order, with the kind of value it holds
/// (`custom_skill_src/skill_types.py:7-101`). `EnemiesInRangeArea` is HeroAI's own second name
/// for `EnemiesInRange` and is kept, because a record may be written with either.
pub const CONDITIONS: [(&str, ConditionKind); 58] = [
    ("IsAlive", ConditionKind::Flag),
    ("HasCondition", ConditionKind::Flag),
    ("HasBleeding", ConditionKind::Flag),
    ("HasBlindness", ConditionKind::Flag),
    ("HasBurning", ConditionKind::Flag),
    ("HasCrackedArmor", ConditionKind::Flag),
    ("HasCrippled", ConditionKind::Flag),
    ("HasDazed", ConditionKind::Flag),
    ("HasDeepWound", ConditionKind::Flag),
    ("HasDisease", ConditionKind::Flag),
    ("HasPoison", ConditionKind::Flag),
    ("HasWeakness", ConditionKind::Flag),
    ("HasWeaponSpell", ConditionKind::Flag),
    ("WeaponSpellList", ConditionKind::Skills),
    ("AllowOverlapWeaponSpell", ConditionKind::Flag),
    ("HasEnchantment", ConditionKind::Flag),
    ("EnchantmentList", ConditionKind::Skills),
    ("HasDervishEnchantment", ConditionKind::Flag),
    ("HasHex", ConditionKind::Flag),
    ("HexList", ConditionKind::Skills),
    ("HasChant", ConditionKind::Flag),
    ("ChantList", ConditionKind::Skills),
    ("IsCasting", ConditionKind::Flag),
    ("CastingSkillList", ConditionKind::Skills),
    ("IsKnockedDown", ConditionKind::Flag),
    ("IsMoving", ConditionKind::Flag),
    ("IsAttacking", ConditionKind::Flag),
    ("IsHoldingItem", ConditionKind::Flag),
    ("RequiresSpiritInEarshot", ConditionKind::Flag),
    ("SharedEffects", ConditionKind::Skills),
    ("RequireWeapon", ConditionKind::Word),
    ("TargetingStrict", ConditionKind::Flag),
    ("SelfFirst", ConditionKind::Flag),
    ("ModelIDFilter", ConditionKind::Number),
    ("LessLife", ConditionKind::Number),
    ("MoreLife", ConditionKind::Number),
    ("LessEnergy", ConditionKind::Number),
    ("LessSelfEnergyPercentage", ConditionKind::Number),
    ("Overcast", ConditionKind::Number),
    ("SacrificeHealth", ConditionKind::Number),
    ("SacrificePercent", ConditionKind::Number),
    ("MinHealthAfterSacrificePercent", ConditionKind::Number),
    ("MinHealthAfterSacrificeAbsolute", ConditionKind::Number),
    ("IsPartyWide", ConditionKind::Flag),
    ("PartyWideArea", ConditionKind::Number),
    ("UniqueProperty", ConditionKind::Flag),
    ("IsOutOfCombat", ConditionKind::Flag),
    ("AllowRecastAtLife", ConditionKind::Number),
    ("CloseToAggro", ConditionKind::Flag),
    ("EnemiesInRange", ConditionKind::Number),
    ("EnemiesInRangeArea", ConditionKind::Number),
    ("EnemyCount", ConditionKind::Number),
    ("AlliesInRange", ConditionKind::Number),
    ("AlliesInRangeArea", ConditionKind::Number),
    ("SpiritsInRange", ConditionKind::Number),
    ("SpiritsInRangeArea", ConditionKind::Number),
    ("MinionsInRange", ConditionKind::Number),
    ("MinionsInRangeArea", ConditionKind::Number),
];

/// The four fields of HeroAI's `CustomSkill` beside the type, target, nature and conditions
/// (`custom_skill_src/skill_types.py:110-125`).
pub const COORDINATION: [(&str, ConditionKind); 4] = [
    ("CoordinatesViaWhiteboard", ConditionKind::Flag),
    ("SkillLock", ConditionKind::Flag),
    ("SkillLockAftercastMs", ConditionKind::Number),
    ("SpikeLock", ConditionKind::Flag),
];

/// A list of HeroAI's values as a type: each value with the name HeroAI writes it by.
macro_rules! named_values {
    ($(#[$meta:meta])* $name:ident { $( $variant:ident = $text:literal ),* $(,)? }) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub enum $name {
            $( #[doc = concat!("HeroAI's `", $text, "`.")] $variant, )*
        }

        impl $name {
            /// Every value, in HeroAI's order.
            pub const ALL: &'static [Self] = &[ $( Self::$variant, )* ];

            /// The name HeroAI writes this value by, which is the name a skill's file states.
            pub fn name(self) -> &'static str {
                match self { $( Self::$variant => $text, )* }
            }

            /// The value with this name, or `None` where HeroAI defines no such value.
            pub fn from_name(name: &str) -> Option<Self> {
                match name { $( $text => Some(Self::$variant), )* _ => None }
            }
        }
    };
}

named_values! {
    /// HeroAI's `SkillType` (`Py4GWCoreLib/HeroAI/types.py:183-212`): the family of a skill. Its 29
    /// values are numbered as the client's own type column is, from 1.
    SkillType {
        Bounty = "Bounty", Scroll = "Scroll", Stance = "Stance", Hex = "Hex", Spell = "Spell",
        Enchantment = "Enchantment", Signet = "Signet", Condition = "Condition", Well = "Well",
        Skill = "Skill", Ward = "Ward", Glyph = "Glyph", Title = "Title", Attack = "Attack",
        Shout = "Shout", Skill2 = "Skill2", Passive = "Passive", Environmental = "Environmental",
        Preparation = "Preparation", PetAttack = "PetAttack", Trap = "Trap", Ritual = "Ritual",
        EnvironmentalTrap = "EnvironmentalTrap", ItemSpell = "ItemSpell",
        WeaponSpell = "WeaponSpell", Form = "Form", Chant = "Chant", EchoRefrain = "EchoRefrain",
        Disguise = "Disguise",
    }
}

impl SkillType {
    /// The number of this type in the client's type column: 1 for `Bounty` to 29 for `Disguise`.
    pub fn number(self) -> u32 {
        Self::ALL.iter().position(|value| *value == self).map_or(0, |index| index as u32 + 1)
    }
}

named_values! {
    /// HeroAI's `Skilltarget` (`Py4GWCoreLib/HeroAI/types.py:99-146`): who a skill goes on.
    TargetAllegiance {
        Enemy = "Enemy", EnemyCaster = "EnemyCaster", EnemyMartial = "EnemyMartial",
        EnemyMartialMelee = "EnemyMartialMelee", EnemyMartialRanged = "EnemyMartialRanged",
        Ally = "Ally", AllyCaster = "AllyCaster", AllyMartial = "AllyMartial",
        AllyMartialMelee = "AllyMartialMelee", AllyMartialRanged = "AllyMartialRanged",
        OtherAlly = "OtherAlly", DeadAlly = "DeadAlly", SelfTarget = "Self", Corpse = "Corpse",
        Minion = "Minion", Spirit = "Spirit", Pet = "Pet", AllyNpcByModel = "AllyNPCByModel",
        MinionOrAllyNonEnchanted = "MinionOrAllyNonEnchanted",
        MinionNonEnchanted = "MinionNonEnchanted", AllyNonEnchanted = "AllyNonEnchanted",
        ExploitableCorpse = "ExploitableCorpse", EnemyClustered = "EnemyClustered",
        EnemyAttacking = "EnemyAttacking", EnemyCasting = "EnemyCasting",
        EnemyCastingSpell = "EnemyCastingSpell", EnemyInjured = "EnemyInjured",
        EnemyConditioned = "EnemyConditioned", EnemyHexed = "EnemyHexed",
        EnemyDegenHexed = "EnemyDegenHexed", EnemyEnchanted = "EnemyEnchanted",
        EnemyMoving = "EnemyMoving", EnemyKnockedDown = "EnemyKnockedDown",
        EnemyBleeding = "EnemyBleeding", EnemyPoisoned = "EnemyPoisoned",
        EnemyCrippled = "EnemyCrippled", EnemyHealthy = "EnemyHealthy",
        EnemyCastingSpellOrChant = "EnemyCastingSpellOrChant", AllyWeaponSpell = "AllyWeaponSpell",
        NonWeaponSpelledAlly = "NonWeaponSpelledAlly", ResurrectionAlly = "ResurrectionAlly",
        HexedAlly = "HexedAlly", EnemyNotNearby = "EnemyNotNearby",
        SplinterWeapon = "SplinterWeapon",
    }
}

named_values! {
    /// HeroAI's `SkillNature` (`Py4GWCoreLib/HeroAI/types.py:150-178`): what kind of thing a skill
    /// does, which is also what HeroAI orders a bar by.
    Nature {
        Offensive = "Offensive", EnchantmentRemoval = "Enchantment_Removal", Healing = "Healing",
        HexRemoval = "Hex_Removal", CondiCleanse = "Condi_Cleanse", Buff = "Buff",
        EnergyBuff = "EnergyBuff", Neutral = "Neutral", SelfTargeted = "SelfTargeted",
        Resurrection = "Resurrection", Interrupt = "Interrupt", CustomA = "CustomA",
        CustomB = "CustomB", CustomC = "CustomC", CustomD = "CustomD", CustomE = "CustomE",
        CustomF = "CustomF", CustomG = "CustomG", CustomH = "CustomH", CustomI = "CustomI",
        CustomJ = "CustomJ", CustomK = "CustomK", CustomL = "CustomL", CustomM = "CustomM",
        CustomN = "CustomN", OffensiveA = "OffensiveA", OffensiveB = "OffensiveB",
        OffensiveC = "OffensiveC",
    }
}

/// A value one of HeroAI's fields can hold, read from a skill's file.
trait Stated: Sized {
    fn read(value: &Value) -> Option<Self>;
}

impl Stated for bool {
    fn read(value: &Value) -> Option<Self> {
        value.as_bool()
    }
}

impl Stated for f64 {
    fn read(value: &Value) -> Option<Self> {
        value.as_f64()
    }
}

impl Stated for String {
    fn read(value: &Value) -> Option<Self> {
        value.as_str().map(str::to_owned)
    }
}

impl Stated for Vec<u32> {
    fn read(value: &Value) -> Option<Self> {
        value
            .as_array()?
            .iter()
            .map(|id| id.as_u64().and_then(|id| u32::try_from(id).ok()))
            .collect()
    }
}

/// A record of HeroAI's as a type: each field with HeroAI's name for it and HeroAI's default.
macro_rules! heroai_fields {
    ($(#[$meta:meta])* $name:ident { $( $text:literal => $field:ident : $kind:ty = $default:expr ),* $(,)? }) => {
        $(#[$meta])*
        #[derive(Debug, Clone, PartialEq)]
        pub struct $name {
            $( #[doc = concat!("HeroAI's `", $text, "`.")] pub $field: $kind, )*
        }

        impl Default for $name {
            /// Every field at HeroAI's own default.
            fn default() -> Self {
                Self { $( $field: $default, )* }
            }
        }

        impl $name {
            /// Sets the field HeroAI names `name`. Answers whether there is such a field and the
            /// value is of its kind.
            fn set(&mut self, name: &str, value: &Value) -> bool {
                match name {
                    $( $text => <$kind as Stated>::read(value).map(|read| self.$field = read).is_some(), )*
                    _ => false,
                }
            }
        }
    };
}

/// The distance HeroAI calls `Range.Area`, the default of its four "in range" areas
/// (`Py4GWCoreLib/enums_src/GameData_enums.py:9`).
pub const RANGE_AREA: f64 = 322.0;

heroai_fields! {
    /// HeroAI's `CastConditions` (`custom_skill_src/skill_types.py:7-101`): what must be true for a
    /// skill to make sense, every field with HeroAI's default. A field at its default states no
    /// rule.
    Conditions {
        "IsAlive" => is_alive: bool = true,
        "HasCondition" => has_condition: bool = false,
        "HasBleeding" => has_bleeding: bool = false,
        "HasBlindness" => has_blindness: bool = false,
        "HasBurning" => has_burning: bool = false,
        "HasCrackedArmor" => has_cracked_armor: bool = false,
        "HasCrippled" => has_crippled: bool = false,
        "HasDazed" => has_dazed: bool = false,
        "HasDeepWound" => has_deep_wound: bool = false,
        "HasDisease" => has_disease: bool = false,
        "HasPoison" => has_poison: bool = false,
        "HasWeakness" => has_weakness: bool = false,
        "HasWeaponSpell" => has_weapon_spell: bool = false,
        "WeaponSpellList" => weapon_spell_list: Vec<u32> = Vec::new(),
        "AllowOverlapWeaponSpell" => allow_overlap_weapon_spell: bool = false,
        "HasEnchantment" => has_enchantment: bool = false,
        "EnchantmentList" => enchantment_list: Vec<u32> = Vec::new(),
        "HasDervishEnchantment" => has_dervish_enchantment: bool = false,
        "HasHex" => has_hex: bool = false,
        "HexList" => hex_list: Vec<u32> = Vec::new(),
        "HasChant" => has_chant: bool = false,
        "ChantList" => chant_list: Vec<u32> = Vec::new(),
        "IsCasting" => is_casting: bool = false,
        "CastingSkillList" => casting_skill_list: Vec<u32> = Vec::new(),
        "IsKnockedDown" => is_knocked_down: bool = false,
        "IsMoving" => is_moving: bool = false,
        "IsAttacking" => is_attacking: bool = false,
        "IsHoldingItem" => is_holding_item: bool = false,
        "RequiresSpiritInEarshot" => requires_spirit_in_earshot: bool = false,
        "SharedEffects" => shared_effects: Vec<u32> = Vec::new(),
        "RequireWeapon" => require_weapon: String = String::new(),
        "TargetingStrict" => targeting_strict: bool = true,
        "SelfFirst" => self_first: bool = false,
        "ModelIDFilter" => model_id_filter: f64 = 0.0,
        "LessLife" => less_life: f64 = 0.0,
        "MoreLife" => more_life: f64 = 0.0,
        "LessEnergy" => less_energy: f64 = 0.0,
        "LessSelfEnergyPercentage" => less_self_energy_percentage: f64 = 0.0,
        "Overcast" => overcast: f64 = 0.0,
        "SacrificeHealth" => sacrifice_health: f64 = 0.0,
        "SacrificePercent" => sacrifice_percent: f64 = 0.0,
        "MinHealthAfterSacrificePercent" => min_health_after_sacrifice_percent: f64 = 0.0,
        "MinHealthAfterSacrificeAbsolute" => min_health_after_sacrifice_absolute: f64 = 0.0,
        "IsPartyWide" => is_party_wide: bool = false,
        "PartyWideArea" => party_wide_area: f64 = 0.0,
        "UniqueProperty" => unique_property: bool = false,
        "IsOutOfCombat" => is_out_of_combat: bool = false,
        "AllowRecastAtLife" => allow_recast_at_life: f64 = 0.0,
        "CloseToAggro" => close_to_aggro: bool = false,
        "EnemiesInRange" => enemies_in_range: f64 = RANGE_AREA,
        "EnemyCount" => enemy_count: f64 = 0.0,
        "AlliesInRange" => allies_in_range: f64 = 0.0,
        "AlliesInRangeArea" => allies_in_range_area: f64 = RANGE_AREA,
        "SpiritsInRange" => spirits_in_range: f64 = 0.0,
        "SpiritsInRangeArea" => spirits_in_range_area: f64 = RANGE_AREA,
        "MinionsInRange" => minions_in_range: f64 = 0.0,
        "MinionsInRangeArea" => minions_in_range_area: f64 = RANGE_AREA,
    }
}

heroai_fields! {
    /// The four fields of HeroAI's `CustomSkill` for bodies acting together
    /// (`custom_skill_src/skill_types.py:110-125`), each with HeroAI's default.
    Coordination {
        "CoordinatesViaWhiteboard" => coordinates_via_whiteboard: bool = false,
        "SkillLock" => skill_lock: bool = false,
        "SkillLockAftercastMs" => skill_lock_aftercast_ms: f64 = 0.0,
        "SpikeLock" => spike_lock: bool = false,
    }
}

/// When a body uses the skill: HeroAI's record.
///
/// The three words are HeroAI's own values. A skill's file states only the conditions that differ
/// from HeroAI's defaults, as HeroAI's records do; what it states is kept as it was stated, so the
/// file is written back unchanged, and [`Usage::conditions`] gives every field with the defaults
/// filled in.
#[derive(Debug, Clone, PartialEq)]
pub struct Usage {
    /// `SkillType`.
    pub skill_type: SkillType,
    /// `TargetAllegiance`.
    pub target_allegiance: TargetAllegiance,
    /// `Nature`.
    pub nature: Nature,
    /// `Conditions`: the fields the file states, by HeroAI's names.
    pub stated_conditions: Map<String, Value>,
    /// The coordination fields the file states.
    pub stated_coordination: Map<String, Value>,
}

impl Usage {
    /// Every condition, with HeroAI's default where the file states none.
    pub fn conditions(&self) -> Conditions {
        let mut conditions = Conditions::default();
        for (name, value) in &self.stated_conditions {
            // `EnemiesInRangeArea` is HeroAI's second name for `EnemiesInRange`
            // (`skill_types.py:95-101`).
            let name = if name == "EnemiesInRangeArea" { "EnemiesInRange" } else { name.as_str() };
            conditions.set(name, value);
        }
        conditions
    }

    /// The four coordination fields, with HeroAI's default where the file states none.
    pub fn coordination(&self) -> Coordination {
        let mut coordination = Coordination::default();
        for (name, value) in &self.stated_coordination {
            coordination.set(name, value);
        }
        coordination
    }
}

/// What the skill does: what each of the client record's amounts stands for, and what the skill
/// causes, removes, needs and prevents. The words are the Guild Wars Wiki's own for the game's
/// skills (its skill form's number table and its `causes`, `removes`, `requires` and `prevents`
/// fields); the factory acts on the ones it knows.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Effect {
    /// What the scale amount stands for, such as "Fire damage" or "Healing".
    pub scale_means: Option<String>,
    /// What the bonus scale amount stands for.
    pub bonus_scale_means: Option<String>,
    /// What the duration amount stands for, such as "Duration" or "Burning duration".
    pub duration_means: Option<String>,
    /// The sentence of the description that states the scale amount, where no row of the wiki's
    /// number table names it: a weaker witness than a `_means` label, kept apart from it.
    pub scale_sentence: Option<String>,
    /// The sentence that states the bonus scale amount.
    pub bonus_scale_sentence: Option<String>,
    /// The sentence that states the duration amount.
    pub duration_sentence: Option<String>,
    /// What the skill causes.
    pub causes: Vec<String>,
    /// What the skill removes.
    pub removes: Vec<String>,
    /// What the skill needs to be true.
    pub requires: Vec<String>,
    /// What the skill prevents.
    pub prevents: Vec<String>,
    /// The areas the skill names, such as "nearby".
    pub area: Vec<String>,
}

/// The skill's words, as a person reads them.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Text {
    /// The full description.
    pub description: Option<String>,
    /// The concise description.
    pub concise: Option<String>,
}

/// One skill: everything its file states.
#[derive(Debug, Clone, PartialEq)]
pub struct Skill {
    /// The skill's id.
    pub id: u32,
    /// The skill's name.
    pub name: String,
    /// The client's record.
    pub client: SkillRecord,
    /// What the skill does.
    pub effect: Effect,
    /// When a body uses it, where HeroAI has a record for it.
    pub usage: Option<Usage>,
    /// Its categories: for each question of the pack's `categories.json` the skill has an answer to,
    /// its answers (`Categories.rs`). Which questions and answers exist is the pack's file; a skill
    /// file only names them.
    pub categories: BTreeMap<String, Vec<String>>,
    /// What the skill does, in the terms of the mechanics model; none for a skill the census did not
    /// read (`Does.rs`).
    pub does: Option<Does>,
    /// What the Guild Wars Wiki states about the skill, field for field as the wiki writes it: its
    /// type, target, range, costs, and every row of its number table. Empty for a skill the wiki has
    /// no page for, and for a skill a user makes.
    pub wiki: Map<String, Value>,
    /// Its descriptions.
    pub text: Text,
}

/// Why a skill file was refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkillError(pub String);

impl std::fmt::Display for SkillError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for SkillError {}

fn refuse<T>(reason: impl Into<String>) -> Result<T, SkillError> {
    Err(SkillError(reason.into()))
}

/// An `f32` as the shortest decimal that reads back to the same `f32`, so a file says `0.75`.
fn decimal(value: f32) -> Result<Value, SkillError> {
    if !value.is_finite() {
        return refuse(format!("{value} is not a number a file can state"));
    }
    let shortest: f64 = format!("{value}").parse().expect("a printed f32 parses");
    Ok(json!(shortest))
}

/// JSON text with every character outside ASCII written as a `\u` escape, so that a skill's file is
/// ASCII whatever its words are (`AGENTS.md`, rule 10). Such a character can only stand inside a
/// string, where the escape reads back as the same character.
fn ascii(json_text: &str) -> String {
    let mut out = String::with_capacity(json_text.len());
    for character in json_text.chars() {
        if character.is_ascii() {
            out.push(character);
        } else {
            let mut units = [0u16; 2];
            for unit in character.encode_utf16(&mut units) {
                out.push_str(&format!("\\u{unit:04x}"));
            }
        }
    }
    out
}

fn words(list: &[String]) -> Value {
    Value::Array(list.iter().map(|word| json!(word)).collect())
}

fn word_list(object: &Map<String, Value>, key: &str) -> Result<Vec<String>, SkillError> {
    match object.get(key) {
        None => Ok(Vec::new()),
        Some(Value::Array(items)) => items
            .iter()
            .map(|item| match item.as_str() {
                Some(word) => Ok(word.to_owned()),
                None => refuse(format!("`{key}` holds something that is not a word")),
            })
            .collect(),
        Some(_) => refuse(format!("`{key}` is not a list")),
    }
}

fn optional_word(object: &Map<String, Value>, key: &str) -> Result<Option<String>, SkillError> {
    match object.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(word)) => Ok(Some(word.clone())),
        Some(_) => refuse(format!("`{key}` is not a word")),
    }
}

fn section<'a>(
    object: &'a Map<String, Value>,
    key: &str,
) -> Result<Option<&'a Map<String, Value>>, SkillError> {
    match object.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::Object(inner)) => Ok(Some(inner)),
        Some(_) => refuse(format!("`{key}` is not an object")),
    }
}

/// Reads a whole number that must fit `max`.
fn whole(object: &Map<String, Value>, key: &str, max: u64) -> Result<u64, SkillError> {
    match object.get(key).and_then(Value::as_u64) {
        Some(value) if value <= max => Ok(value),
        Some(value) => refuse(format!("`client.{key}` is {value}, above {max}")),
        None => refuse(format!("`client.{key}` is missing or is not a whole number")),
    }
}

fn fraction(object: &Map<String, Value>, key: &str) -> Result<f32, SkillError> {
    match object.get(key).and_then(Value::as_f64) {
        Some(value) => Ok(value as f32),
        None => refuse(format!("`client.{key}` is missing or is not a number")),
    }
}

fn client_to_json(record: &SkillRecord) -> Result<Value, SkillError> {
    let mut object = Map::new();
    let mut put = |key: &str, value: Value| drop(object.insert(key.to_owned(), value));
    put("skill_id", json!(record.skill_id));
    put("h0004", json!(record.h0004));
    put("campaign", json!(record.campaign));
    put("skill_type", json!(record.skill_type));
    put("special", json!(record.special));
    put("combo_req", json!(record.combo_req));
    put("effect1", json!(record.effect1));
    put("condition", json!(record.condition));
    put("effect2", json!(record.effect2));
    put("weapon_req", json!(record.weapon_req));
    put("profession", json!(record.profession));
    put("attribute", json!(record.attribute));
    put("title", json!(record.title));
    put("skill_id_pvp", json!(record.skill_id_pvp));
    put("combo", json!(record.combo));
    put("target", json!(record.target));
    put("h0032", json!(record.h0032));
    put("skill_equip_type", json!(record.skill_equip_type));
    put("overcast", json!(record.overcast));
    put("energy_cost", json!(record.energy_cost));
    put("health_cost", json!(record.health_cost));
    put("h0037", json!(record.h0037));
    put("adrenaline", json!(record.adrenaline));
    put("activation", decimal(record.activation)?);
    put("aftercast", decimal(record.aftercast)?);
    put("duration0", json!(record.duration0));
    put("duration15", json!(record.duration15));
    put("recharge", json!(record.recharge));
    put("h0050", json!(record.h0050));
    put("skill_arguments", json!(record.skill_arguments));
    put("scale0", json!(record.scale0));
    put("scale15", json!(record.scale15));
    put("bonus_scale0", json!(record.bonus_scale0));
    put("bonus_scale15", json!(record.bonus_scale15));
    put("aoe_range", decimal(record.aoe_range)?);
    put("const_effect", decimal(record.const_effect)?);
    put("caster_overhead_animation_id", json!(record.caster_overhead_animation_id));
    put("caster_body_animation_id", json!(record.caster_body_animation_id));
    put("target_body_animation_id", json!(record.target_body_animation_id));
    put("target_overhead_animation_id", json!(record.target_overhead_animation_id));
    put("projectile_animation_1_id", json!(record.projectile_animation_1_id));
    put("projectile_animation_2_id", json!(record.projectile_animation_2_id));
    put("icon_file_id", json!(record.icon_file_id));
    put("icon_file_id_2", json!(record.icon_file_id_2));
    put("icon_file_id_hi_res", json!(record.icon_file_id_hi_res));
    put("name", json!(record.name));
    put("concise", json!(record.concise));
    put("description", json!(record.description));
    Ok(Value::Object(object))
}

fn client_from_json(object: &Map<String, Value>) -> Result<SkillRecord, SkillError> {
    const U8: u64 = u8::MAX as u64;
    const U16: u64 = u16::MAX as u64;
    const U32: u64 = u32::MAX as u64;
    let h0050 = match object.get("h0050").and_then(Value::as_array) {
        Some(words) if words.len() == 4 => {
            let mut out = [0u16; 4];
            for (slot, word) in out.iter_mut().zip(words) {
                *slot = match word.as_u64() {
                    Some(value) if value <= U16 => value as u16,
                    _ => return refuse("`client.h0050` holds something that is not a word"),
                };
            }
            out
        }
        _ => return refuse("`client.h0050` is missing or is not four words"),
    };
    Ok(SkillRecord {
        skill_id: whole(object, "skill_id", U32)? as u32,
        h0004: whole(object, "h0004", U32)? as u32,
        campaign: whole(object, "campaign", U32)? as u32,
        skill_type: whole(object, "skill_type", U32)? as u32,
        special: whole(object, "special", U32)? as u32,
        combo_req: whole(object, "combo_req", U32)? as u32,
        effect1: whole(object, "effect1", U32)? as u32,
        condition: whole(object, "condition", U32)? as u32,
        effect2: whole(object, "effect2", U32)? as u32,
        weapon_req: whole(object, "weapon_req", U32)? as u32,
        profession: whole(object, "profession", U8)? as u8,
        attribute: whole(object, "attribute", U8)? as u8,
        title: whole(object, "title", U16)? as u16,
        skill_id_pvp: whole(object, "skill_id_pvp", U32)? as u32,
        combo: whole(object, "combo", U8)? as u8,
        target: whole(object, "target", U8)? as u8,
        h0032: whole(object, "h0032", U8)? as u8,
        skill_equip_type: whole(object, "skill_equip_type", U8)? as u8,
        overcast: whole(object, "overcast", U8)? as u8,
        energy_cost: whole(object, "energy_cost", U8)? as u8,
        health_cost: whole(object, "health_cost", U8)? as u8,
        h0037: whole(object, "h0037", U8)? as u8,
        adrenaline: whole(object, "adrenaline", U32)? as u32,
        activation: fraction(object, "activation")?,
        aftercast: fraction(object, "aftercast")?,
        duration0: whole(object, "duration0", U32)? as u32,
        duration15: whole(object, "duration15", U32)? as u32,
        recharge: whole(object, "recharge", U32)? as u32,
        h0050,
        skill_arguments: whole(object, "skill_arguments", U32)? as u32,
        scale0: whole(object, "scale0", U32)? as u32,
        scale15: whole(object, "scale15", U32)? as u32,
        bonus_scale0: whole(object, "bonus_scale0", U32)? as u32,
        bonus_scale15: whole(object, "bonus_scale15", U32)? as u32,
        aoe_range: fraction(object, "aoe_range")?,
        const_effect: fraction(object, "const_effect")?,
        caster_overhead_animation_id: whole(object, "caster_overhead_animation_id", U32)? as u32,
        caster_body_animation_id: whole(object, "caster_body_animation_id", U32)? as u32,
        target_body_animation_id: whole(object, "target_body_animation_id", U32)? as u32,
        target_overhead_animation_id: whole(object, "target_overhead_animation_id", U32)? as u32,
        projectile_animation_1_id: whole(object, "projectile_animation_1_id", U32)? as u32,
        projectile_animation_2_id: whole(object, "projectile_animation_2_id", U32)? as u32,
        icon_file_id: whole(object, "icon_file_id", U32)? as u32,
        icon_file_id_2: whole(object, "icon_file_id_2", U32)? as u32,
        icon_file_id_hi_res: whole(object, "icon_file_id_hi_res", U32)? as u32,
        name: whole(object, "name", U32)? as u32,
        concise: whole(object, "concise", U32)? as u32,
        description: whole(object, "description", U32)? as u32,
    })
}

/// Checks one HeroAI field's value against the kind its name takes.
fn check_kind(name: &str, kind: ConditionKind, value: &Value) -> Result<(), SkillError> {
    let fits = match kind {
        ConditionKind::Flag => value.is_boolean(),
        ConditionKind::Number => value.is_number(),
        ConditionKind::Word => value.is_string(),
        ConditionKind::Skills => value
            .as_array()
            .is_some_and(|ids| ids.iter().all(Value::is_u64)),
    };
    if fits {
        Ok(())
    } else {
        refuse(format!("`usage` field `{name}` does not hold a {kind:?}"))
    }
}

fn checked_fields(
    object: &Map<String, Value>,
    key: &str,
    known: &[(&str, ConditionKind)],
) -> Result<Map<String, Value>, SkillError> {
    let Some(fields) = section(object, key)? else {
        return Ok(Map::new());
    };
    for (name, value) in fields {
        match known.iter().find(|(known_name, _)| known_name == name) {
            Some((_, kind)) => check_kind(name, *kind, value)?,
            None => return refuse(format!("`usage.{key}` has no field named `{name}`")),
        }
    }
    Ok(fields.clone())
}

/// One of HeroAI's values by its name, or a refusal naming the field.
fn one_of<T>(value: &str, key: &str, from_name: fn(&str) -> Option<T>) -> Result<T, SkillError> {
    match from_name(value) {
        Some(found) => Ok(found),
        None => refuse(format!("`usage.{key}` is `{value}`, which is not one of HeroAI's values")),
    }
}

impl Skill {
    /// The file's text for this skill. Keys are in a fixed order, so two writes of one skill are
    /// the same bytes.
    pub fn to_json(&self) -> Result<String, SkillError> {
        let mut effect = Map::new();
        if let Some(means) = &self.effect.scale_means {
            effect.insert("scale_means".to_owned(), json!(means));
        }
        if let Some(means) = &self.effect.bonus_scale_means {
            effect.insert("bonus_scale_means".to_owned(), json!(means));
        }
        for (key, sentence) in [
            ("scale_sentence", &self.effect.scale_sentence),
            ("bonus_scale_sentence", &self.effect.bonus_scale_sentence),
            ("duration_sentence", &self.effect.duration_sentence),
        ] {
            if let Some(sentence) = sentence {
                effect.insert(key.to_owned(), json!(sentence));
            }
        }
        if let Some(means) = &self.effect.duration_means {
            effect.insert("duration_means".to_owned(), json!(means));
        }
        for (key, list) in [
            ("causes", &self.effect.causes),
            ("removes", &self.effect.removes),
            ("requires", &self.effect.requires),
            ("prevents", &self.effect.prevents),
            ("area", &self.effect.area),
        ] {
            if !list.is_empty() {
                effect.insert(key.to_owned(), words(list));
            }
        }

        let usage = match &self.usage {
            None => Value::Null,
            Some(usage) => {
                let mut object = Map::new();
                object.insert("SkillType".to_owned(), json!(usage.skill_type.name()));
                object.insert("TargetAllegiance".to_owned(), json!(usage.target_allegiance.name()));
                object.insert("Nature".to_owned(), json!(usage.nature.name()));
                object.insert("Conditions".to_owned(), Value::Object(usage.stated_conditions.clone()));
                for (name, value) in &usage.stated_coordination {
                    object.insert(name.clone(), value.clone());
                }
                Value::Object(object)
            }
        };

        let mut text = Map::new();
        if let Some(description) = &self.text.description {
            text.insert("description".to_owned(), json!(description));
        }
        if let Some(concise) = &self.text.concise {
            text.insert("concise".to_owned(), json!(concise));
        }

        // An object written key by key keeps the order below only because each is its own line.
        let parts = [
            ("id", json!(self.id)),
            ("name", json!(self.name)),
            ("text", Value::Object(text)),
            ("usage", usage),
            ("categories", json!(self.categories)),
            ("does", self.does.as_ref().map(Does::to_json).unwrap_or(Value::Null)),
            ("effect", Value::Object(effect)),
            ("wiki", Value::Object(self.wiki.clone())),
            ("client", client_to_json(&self.client)?),
        ];
        let mut out = String::from("{\n");
        for (index, (key, value)) in parts.iter().enumerate() {
            let body = serde_json::to_string_pretty(value).expect("a value prints");
            let body = body.replace('\n', "\n  ");
            out.push_str(&format!("  \"{key}\": {body}"));
            out.push_str(if index + 1 == parts.len() { "\n" } else { ",\n" });
        }
        out.push_str("}\n");
        Ok(ascii(&out))
    }

    /// Reads one skill file's text, and refuses anything it does not know.
    pub fn from_json(text: &str) -> Result<Self, SkillError> {
        let value: Value = serde_json::from_str(text)
            .map_err(|error| SkillError(format!("the file is not JSON: {error}")))?;
        let Some(object) = value.as_object() else {
            return refuse("the file is not an object");
        };
        for key in object.keys() {
            if !["id", "name", "text", "usage", "categories", "does", "effect", "wiki", "client"]
                .contains(&key.as_str())
            {
                return refuse(format!("the file has no section named `{key}`"));
            }
        }
        let id = match object.get("id").and_then(Value::as_u64) {
            Some(id) if id <= u32::MAX as u64 => id as u32,
            _ => return refuse("`id` is missing or is not a skill id"),
        };
        let Some(name) = object.get("name").and_then(Value::as_str) else {
            return refuse("`name` is missing or is not a word");
        };
        let Some(client) = section(object, "client")? else {
            return refuse("`client` is missing");
        };
        let client = client_from_json(client)?;
        if client.skill_id != id {
            return refuse(format!(
                "`id` is {id} and `client.skill_id` is {}",
                client.skill_id
            ));
        }

        let effect = match section(object, "effect")? {
            None => Effect::default(),
            Some(effect) => {
                for key in effect.keys() {
                    let known = [
                        "scale_means",
                        "bonus_scale_means",
                        "duration_means",
                        "scale_sentence",
                        "bonus_scale_sentence",
                        "duration_sentence",
                        "causes",
                        "removes",
                        "requires",
                        "prevents",
                        "area",
                    ];
                    if !known.contains(&key.as_str()) {
                        return refuse(format!("`effect` has no field named `{key}`"));
                    }
                }
                Effect {
                    scale_means: optional_word(effect, "scale_means")?,
                    bonus_scale_means: optional_word(effect, "bonus_scale_means")?,
                    duration_means: optional_word(effect, "duration_means")?,
                    scale_sentence: optional_word(effect, "scale_sentence")?,
                    bonus_scale_sentence: optional_word(effect, "bonus_scale_sentence")?,
                    duration_sentence: optional_word(effect, "duration_sentence")?,
                    causes: word_list(effect, "causes")?,
                    removes: word_list(effect, "removes")?,
                    requires: word_list(effect, "requires")?,
                    prevents: word_list(effect, "prevents")?,
                    area: word_list(effect, "area")?,
                }
            }
        };

        let usage = match section(object, "usage")? {
            None => None,
            Some(usage) => {
                let word = |key: &str| match usage.get(key).and_then(Value::as_str) {
                    Some(word) => Ok(word),
                    None => refuse(format!("`usage.{key}` is missing or is not a word")),
                };
                let mut coordination = Map::new();
                for (name, value) in usage {
                    if ["SkillType", "TargetAllegiance", "Nature", "Conditions"]
                        .contains(&name.as_str())
                    {
                        continue;
                    }
                    match COORDINATION.iter().find(|(known, _)| known == name) {
                        Some((_, kind)) => check_kind(name, *kind, value)?,
                        None => return refuse(format!("`usage` has no field named `{name}`")),
                    }
                    coordination.insert(name.clone(), value.clone());
                }
                Some(Usage {
                    skill_type: one_of(word("SkillType")?, "SkillType", SkillType::from_name)?,
                    target_allegiance: one_of(
                        word("TargetAllegiance")?,
                        "TargetAllegiance",
                        TargetAllegiance::from_name,
                    )?,
                    nature: one_of(word("Nature")?, "Nature", Nature::from_name)?,
                    stated_conditions: checked_fields(usage, "Conditions", &CONDITIONS)?,
                    stated_coordination: coordination,
                })
            }
        };

        let text = match section(object, "text")? {
            None => Text::default(),
            Some(text) => Text {
                description: optional_word(text, "description")?,
                concise: optional_word(text, "concise")?,
            },
        };

        // Only the shape is checked here; whether a question and its answers exist is the pack's
        // `categories.json`, checked when the catalog loads.
        let mut categories = BTreeMap::new();
        if let Some(stated) = section(object, "categories")? {
            for question in stated.keys() {
                let answers = word_list(stated, question).map_err(|_| {
                    SkillError(format!("`categories.{question}` is not a list of words"))
                })?;
                if answers.is_empty() {
                    return refuse(format!("`categories.{question}` is empty; leave it out"));
                }
                categories.insert(question.clone(), answers);
            }
        }

        let does = match object.get("does") {
            None | Some(Value::Null) => None,
            Some(value) => Some(Does::from_json(value)?),
        };

        let wiki = section(object, "wiki")?.cloned().unwrap_or_default();

        Ok(Self { id, name: name.to_owned(), client, effect, usage, categories, does, text, wiki })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data_stores::skill_table::RECORD_SIZE;

    fn flare() -> Skill {
        let mut bytes = [0u8; RECORD_SIZE];
        for (index, byte) in bytes.iter_mut().enumerate() {
            *byte = (index as u8).wrapping_mul(13);
        }
        let mut client = SkillRecord::decode(&bytes);
        client.skill_id = 194;
        client.activation = 1.0;
        client.aftercast = 0.75;
        client.aoe_range = 156.0;
        client.const_effect = 1.33;
        let mut conditions = Map::new();
        conditions.insert("LessLife".to_owned(), json!(0.65));
        conditions.insert("EnchantmentList".to_owned(), json!([5, 6]));
        Skill {
            id: 194,
            name: "Flare".to_owned(),
            client,
            effect: Effect {
                scale_means: Some("Fire damage".to_owned()),
                causes: vec!["Burning".to_owned()],
                ..Effect::default()
            },
            usage: Some(Usage {
                skill_type: SkillType::Spell,
                target_allegiance: TargetAllegiance::Enemy,
                nature: Nature::Offensive,
                stated_conditions: conditions,
                stated_coordination: Map::new(),
            }),
            text: Text { description: Some("Spell. Fire.".to_owned()), concise: None },
            categories: BTreeMap::from([
                ("aim".to_owned(), vec!["a_foe".to_owned()]),
                ("vitals".to_owned(), vec!["damage".to_owned()]),
            ]),
            does: Some(
                Does::from_json(&serde_json::from_str(crate::skills::does::tests::BLURRED).expect("json"))
                    .expect("the sample reads"),
            ),
            wiki: Map::new(),
        }
    }

    #[test]
    fn a_skill_reads_back_as_it_was_written() {
        let skill = flare();
        let text = skill.to_json().expect("the skill prints");
        let read = Skill::from_json(&text).expect("the skill reads");
        assert_eq!(read, skill);
        assert_eq!(read.client.encode(), skill.client.encode());
        assert_eq!(read.to_json().expect("it prints again"), text);
        assert!(text.contains("\"aftercast\": 0.75"));
        assert!(text.contains("\"const_effect\": 1.33"));
    }

    #[test]
    fn what_heroai_does_not_define_is_refused() {
        let good = flare().to_json().expect("the skill prints");
        for (from, to) in [
            ("\"Nature\": \"Offensive\"", "\"Nature\": \"Sneaky\""),
            ("\"LessLife\": 0.65", "\"LessLife\": true"),
            ("\"LessLife\"", "\"LessLives\""),
            ("\"id\": 194", "\"id\": 195"),
            ("\"scale_means\"", "\"scale_meaning\""),
        ] {
            assert!(good.contains(from), "{from} is in the file");
            assert!(Skill::from_json(&good.replace(from, to)).is_err(), "{to} is refused");
        }
    }

    #[test]
    fn heroais_lists_are_whole() {
        assert_eq!(SkillType::ALL.len(), 29);
        assert_eq!(TargetAllegiance::ALL.len(), 44);
        assert_eq!(Nature::ALL.len(), 28);
        assert_eq!(SkillType::Spell.number(), 5, "the client's own number for a spell");
        assert_eq!(SkillType::Disguise.number(), 29);
        assert_eq!(TargetAllegiance::from_name("Self"), Some(TargetAllegiance::SelfTarget));
        assert_eq!(Nature::from_name("Condi_Cleanse"), Some(Nature::CondiCleanse));
        assert_eq!(Nature::CondiCleanse.name(), "Condi_Cleanse");
        for value in SkillType::ALL {
            assert_eq!(SkillType::from_name(value.name()), Some(*value));
        }
        let mut names: Vec<&str> = CONDITIONS.iter().map(|(name, _)| *name).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), CONDITIONS.len(), "no condition is listed twice");
    }

    /// Every field the file may state has a typed home: each of HeroAI's names sets a field of the
    /// typed record when it is given a value of its kind, and no other name does.
    #[test]
    fn every_stated_field_has_a_typed_home() {
        let sample = |kind: ConditionKind| match kind {
            ConditionKind::Flag => json!(true),
            ConditionKind::Number => json!(7.5),
            ConditionKind::Word => json!("Bow"),
            ConditionKind::Skills => json!([5, 6]),
        };
        for (name, kind) in CONDITIONS {
            let name = if name == "EnemiesInRangeArea" { "EnemiesInRange" } else { name };
            assert!(Conditions::default().set(name, &sample(kind)), "{name} is a typed condition");
        }
        for (name, kind) in COORDINATION {
            assert!(Coordination::default().set(name, &sample(kind)), "{name} is typed");
        }
        assert!(!Conditions::default().set("NoSuchCondition", &json!(true)));
        assert!(!Conditions::default().set("LessLife", &json!("a word")), "a value of the wrong kind");
    }

    #[test]
    fn a_condition_the_file_does_not_state_holds_heroais_default() {
        let usage = flare().usage.expect("Flare has a record");
        let conditions = usage.conditions();
        assert_eq!(conditions.less_life, 0.65, "stated");
        assert_eq!(conditions.enchantment_list, vec![5, 6], "stated");
        assert!(conditions.is_alive, "HeroAI's default is that the target is alive");
        assert!(conditions.targeting_strict, "and that targeting is strict");
        assert_eq!(conditions.enemies_in_range, RANGE_AREA);
        assert!(!conditions.is_out_of_combat);
        assert_eq!(conditions.require_weapon, "");
        assert_eq!(usage.coordination(), Coordination::default());
    }
}

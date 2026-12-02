//! What a skill does, written in the terms of the mechanics model.
//!
//! The model is the reference's (`docs/port/31-mechanics-model.md`, `docs/decisions/0020`): a
//! definition holds effects (`SpellInfo` and its `SpellEffectInfo`, `SpellInfo.h:269-586`), an
//! effect happens at once or puts a lasting effect on a body (`Aura` and its `AuraEffect`,
//! `SpellAuras.h`, `SpellAuraEffects.h`), a lasting effect holds standing changes and ends in
//! stated ways, and a trigger starts an effect (`spell_proc`). Here:
//!
//! | the reference | here |
//! |---|---|
//! | `SpellEffectInfo` - `Effect`, `TargetA`, `BasePoints`, ... | a [`Clause`]: `do`, `to`, `amount`, ... |
//! | an aura and its `AuraEffect` list | a [`Lasting`] and its [`Change`] list |
//! | proc flags | a clause's `when` |
//! | attributes and the conditions table | a skill's [`Rule`] list and a clause's `if` |
//!
//! Every word a skill uses for one of these is a [`Term`]: the name of a term the pack's
//! `terms.json` states (`Terms.rs`), what it carries (`with`), and the words it was read from
//! (`says`). Numbers are [`Part`]s that name the client amount they come from, so a rank scales them
//! as the client does (`Factory.rs`, `value_at_rank`).
//!
//! The form is the skill census's clause form (`docs/evidence/skill-census/BRIEF-clauses.md`), with
//! its phrases replaced by the terms they were merged into (`docs/port/30-skill-census.md`). It
//! describes; nothing here carries a skill out.

use serde_json::{json, Map, Value};

use super::record::SkillError;

fn refuse<T>(reason: impl Into<String>) -> Result<T, SkillError> {
    Err(SkillError(reason.into()))
}

/// One word of the model: a term of the pack's `terms.json`, what it carries, and the words it was
/// read from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Term {
    /// The term's name, as `terms.json` states it.
    pub is: String,
    /// What it carries: the condition applied, the creature summoned, the skill named.
    pub with: Option<String>,
    /// The words it was read from.
    pub says: String,
}

/// Which client amount a number comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    /// The record's scale, by rank.
    Scale,
    /// The record's bonus scale, by rank.
    BonusScale,
    /// The record's duration, by rank.
    Duration,
    /// A number in none of the record's amounts.
    Fixed,
    /// A record amount that is a code, not a number of points or seconds.
    Code,
    /// A number that matches none of these.
    Other,
}

impl Source {
    const ALL: [(Source, &'static str); 6] = [
        (Source::Scale, "scale"),
        (Source::BonusScale, "bonus_scale"),
        (Source::Duration, "duration"),
        (Source::Fixed, "fixed"),
        (Source::Code, "code"),
        (Source::Other, "other"),
    ];

    /// Its name in a file.
    pub fn name(self) -> &'static str {
        Self::ALL.iter().find(|(source, _)| *source == self).map(|(_, name)| *name).expect("listed")
    }

    /// The source a file's name states.
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.iter().find(|(_, known)| *known == name).map(|(source, _)| *source)
    }
}

/// What part of a quantity a number is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PartKind {
    /// The amount itself.
    Base,
    /// An amount for each of something counted.
    PerEach,
    /// The most a counted amount reaches.
    Cap,
    /// The least.
    Minimum,
    /// The most.
    Maximum,
    /// A percentage.
    Percent,
}

impl PartKind {
    const ALL: [(PartKind, &'static str); 6] = [
        (PartKind::Base, "base"),
        (PartKind::PerEach, "per_each"),
        (PartKind::Cap, "cap"),
        (PartKind::Minimum, "minimum"),
        (PartKind::Maximum, "maximum"),
        (PartKind::Percent, "percent"),
    ];

    /// Its name in a file.
    pub fn name(self) -> &'static str {
        Self::ALL.iter().find(|(kind, _)| *kind == self).map(|(_, name)| *name).expect("listed")
    }

    /// The part a file's name states.
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.iter().find(|(_, known)| *known == name).map(|(kind, _)| *kind)
    }
}

/// One number of a quantity.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Part {
    /// What part of the quantity it is.
    pub part: PartKind,
    /// What it measures, or for `per_each`, what is counted.
    pub of: Option<String>,
    /// The number as the page writes it: "5...25", "+20", "50%".
    pub value: String,
    /// The client amount it comes from.
    pub from: Source,
}

/// One thing that happens: the reference's `SpellEffectInfo`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Clause {
    /// Its number within the skill, which `modifies` refers to.
    pub n: u32,
    /// What starts it.
    pub when: Term,
    /// What must hold for it.
    pub conditions: Vec<Term>,
    /// What happens.
    pub does: Term,
    /// Who or where it happens to.
    pub to: Option<Term>,
    /// How much.
    pub amount: Vec<Part>,
    /// For how long.
    pub lasts: Vec<Part>,
    /// The thresholds its start or its conditions name.
    pub thresholds: Vec<Part>,
    /// What its amount is limited to.
    pub applies_to: Option<Term>,
    /// The clause this one changes.
    pub modifies: Option<u32>,
    /// The lasting effect it belongs to, by name.
    pub inside: Option<String>,
    /// Whether its amount replaces a value instead of adding to it.
    pub replaces: bool,
    /// The census reader's note.
    pub note: Option<String>,
    /// The census reader's doubt about the reading.
    pub uncertain: Option<String>,
}

/// One standing change a lasting effect makes while it lasts: the reference's `AuraEffect`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Change {
    /// What it changes.
    pub change: Term,
    /// By how much.
    pub by: Vec<Part>,
    /// What it is limited to.
    pub applies_to: Option<Term>,
    /// What must hold for it.
    pub conditions: Vec<Term>,
    /// Whether it replaces a value instead of adding to it.
    pub replaces: bool,
    /// The thresholds its conditions name.
    pub thresholds: Vec<Part>,
    /// The census reader's note.
    pub note: Option<String>,
}

/// One lasting effect the skill creates: the reference's aura.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lasting {
    /// Its name, which clauses `inside` it refer to.
    pub name: String,
    /// Its kind: condition, hex, enchantment, stance, ...
    pub kind: Term,
    /// Who or where it is on.
    pub on: Vec<Term>,
    /// For how long.
    pub lasts: Vec<Part>,
    /// How many times it can trigger before it ends.
    pub charges: Vec<Part>,
    /// What it keeps count of.
    pub counts: Vec<String>,
    /// Its standing changes.
    pub changes: Vec<Change>,
    /// Every way it ends.
    pub ends: Vec<Term>,
    /// The thresholds its ending names.
    pub thresholds: Vec<Part>,
    /// What renews it.
    pub renews: Option<String>,
    /// What the page says of removing it.
    pub removable: Option<String>,
    /// What the page says of its stacking.
    pub stacking: Option<String>,
    /// Who or what puts it on, when no clause of the skill does.
    pub granted_by: Option<String>,
    /// What changes its size from outside.
    pub changed_by: Vec<String>,
    /// The census reader's note.
    pub note: Option<String>,
}

/// A rule of the skill about its own use: the reference's attributes and cast checks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rule {
    /// The rule.
    pub rule: Term,
    /// What must hold for it.
    pub conditions: Vec<Term>,
    /// Its numbers.
    pub amount: Vec<Part>,
}

/// Which of several skills one page describes this one is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Variant {
    /// Which it is.
    pub is: String,
    /// What decided it.
    pub matched_by: String,
}

/// What a skill does.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Does {
    /// What the skill is: attack skill, hex spell, stance, ...
    pub kind: Option<Term>,
    /// What it is aimed at when used.
    pub aim: Option<Term>,
    /// What using it costs, as stated.
    pub costs: Vec<String>,
    /// Which variant of its page it is.
    pub variant: Option<Variant>,
    /// Conditions on the whole skill: a mode, a region.
    pub applies_when: Vec<Term>,
    /// Its rules about its own use.
    pub rules: Vec<Rule>,
    /// Everything that happens.
    pub clauses: Vec<Clause>,
    /// Everything lasting it creates.
    pub lasting: Vec<Lasting>,
    /// The census reader's notes: `page_disagrees`, `heroai_disagrees`, `ai_usage`, `versions`,
    /// `unused_client_amounts` (lists of sentences) and `unusual` (a sentence).
    pub notes: Map<String, Value>,
}

const NOTE_LISTS: [&str; 5] =
    ["page_disagrees", "heroai_disagrees", "ai_usage", "versions", "unused_client_amounts"];

/// Reads one object's fields, refusing any it was not told of.
struct Fields<'a> {
    at: String,
    object: &'a Map<String, Value>,
}

impl<'a> Fields<'a> {
    fn new(value: &'a Value, at: String, known: &[&str]) -> Result<Self, SkillError> {
        let Some(object) = value.as_object() else {
            return refuse(format!("{at} is not an object"));
        };
        if let Some(key) = object.keys().find(|key| !known.contains(&key.as_str())) {
            return refuse(format!("{at} has no field named `{key}`"));
        }
        Ok(Self { at, object })
    }

    fn word(&self, key: &str) -> Result<String, SkillError> {
        match self.optional_word(key)? {
            Some(word) => Ok(word),
            None => refuse(format!("{}: `{key}` is missing", self.at)),
        }
    }

    fn optional_word(&self, key: &str) -> Result<Option<String>, SkillError> {
        match self.object.get(key) {
            None => Ok(None),
            Some(Value::String(word)) if !word.is_empty() => Ok(Some(word.clone())),
            Some(_) => refuse(format!("{}: `{key}` is not a word", self.at)),
        }
    }

    fn list(&self, key: &str) -> Result<&'a [Value], SkillError> {
        match self.object.get(key) {
            None => Ok(&[]),
            Some(Value::Array(items)) if !items.is_empty() => Ok(items),
            Some(_) => refuse(format!("{}: `{key}` is not a list with something in it", self.at)),
        }
    }

    fn words(&self, key: &str) -> Result<Vec<String>, SkillError> {
        self.list(key)?
            .iter()
            .map(|item| match item.as_str() {
                Some(word) if !word.is_empty() => Ok(word.to_owned()),
                _ => refuse(format!("{}: `{key}` holds something that is not a word", self.at)),
            })
            .collect()
    }

    fn term(&self, key: &str) -> Result<Term, SkillError> {
        match self.optional_term(key)? {
            Some(term) => Ok(term),
            None => refuse(format!("{}: `{key}` is missing", self.at)),
        }
    }

    fn optional_term(&self, key: &str) -> Result<Option<Term>, SkillError> {
        match self.object.get(key) {
            None => Ok(None),
            Some(value) => term_from(value, format!("{}, `{key}`", self.at)).map(Some),
        }
    }

    fn terms(&self, key: &str) -> Result<Vec<Term>, SkillError> {
        let at = format!("{}, `{key}`", self.at);
        self.list(key)?.iter().map(|item| term_from(item, at.clone())).collect()
    }

    fn parts(&self, key: &str) -> Result<Vec<Part>, SkillError> {
        let at = format!("{}, `{key}`", self.at);
        self.list(key)?.iter().map(|item| part_from(item, at.clone())).collect()
    }

    fn flag(&self, key: &str) -> Result<bool, SkillError> {
        match self.object.get(key) {
            None => Ok(false),
            Some(Value::Bool(true)) => Ok(true),
            Some(_) => refuse(format!("{}: `{key}` is stated only as `true`", self.at)),
        }
    }

    fn number(&self, key: &str) -> Result<Option<u32>, SkillError> {
        match self.object.get(key) {
            None => Ok(None),
            Some(value) => match value.as_u64() {
                Some(number) if number <= u32::MAX as u64 => Ok(Some(number as u32)),
                _ => refuse(format!("{}: `{key}` is not a whole number", self.at)),
            },
        }
    }
}

fn term_from(value: &Value, at: String) -> Result<Term, SkillError> {
    let fields = Fields::new(value, at, &["is", "with", "says"])?;
    Ok(Term { is: fields.word("is")?, with: fields.optional_word("with")?, says: fields.word("says")? })
}

fn part_from(value: &Value, at: String) -> Result<Part, SkillError> {
    let fields = Fields::new(value, at.clone(), &["part", "of", "value", "from"])?;
    let part = fields.word("part")?;
    let from = fields.word("from")?;
    Ok(Part {
        part: PartKind::from_name(&part).ok_or_else(|| SkillError(format!("{at}: `{part}` is not a part")))?,
        of: fields.optional_word("of")?,
        value: fields.word("value")?,
        from: Source::from_name(&from)
            .ok_or_else(|| SkillError(format!("{at}: `{from}` is not a client amount")))?,
    })
}

/// An object of the stated fields only: an absent, empty or false field is left out, so a file
/// states only what a skill has.
struct Out(Map<String, Value>);

impl Out {
    fn new() -> Self {
        Self(Map::new())
    }

    fn put(&mut self, key: &str, value: Value) -> &mut Self {
        let empty = match &value {
            Value::Null | Value::Bool(false) => true,
            Value::Array(items) => items.is_empty(),
            Value::Object(fields) => fields.is_empty(),
            Value::String(word) => word.is_empty(),
            _ => false,
        };
        if !empty {
            self.0.insert(key.to_owned(), value);
        }
        self
    }

    fn done(&mut self) -> Value {
        Value::Object(std::mem::take(&mut self.0))
    }
}

fn term_to(term: &Term) -> Value {
    Out::new().put("is", json!(term.is)).put("with", json!(term.with)).put("says", json!(term.says)).done()
}

fn terms_to(terms: &[Term]) -> Value {
    Value::Array(terms.iter().map(term_to).collect())
}

fn parts_to(parts: &[Part]) -> Value {
    Value::Array(
        parts
            .iter()
            .map(|part| {
                Out::new()
                    .put("part", json!(part.part.name()))
                    .put("of", json!(part.of))
                    .put("value", json!(part.value))
                    .put("from", json!(part.from.name()))
                    .done()
            })
            .collect(),
    )
}

impl Does {
    /// The `does` section of a skill file.
    pub fn to_json(&self) -> Value {
        let clauses = self
            .clauses
            .iter()
            .map(|clause| {
                Out::new()
                    .put("n", json!(clause.n))
                    .put("when", term_to(&clause.when))
                    .put("if", terms_to(&clause.conditions))
                    .put("do", term_to(&clause.does))
                    .put("to", clause.to.as_ref().map(term_to).unwrap_or(Value::Null))
                    .put("amount", parts_to(&clause.amount))
                    .put("for", parts_to(&clause.lasts))
                    .put("thresholds", parts_to(&clause.thresholds))
                    .put("applies_to", clause.applies_to.as_ref().map(term_to).unwrap_or(Value::Null))
                    .put("modifies", json!(clause.modifies))
                    .put("inside", json!(clause.inside))
                    .put("replaces", json!(clause.replaces))
                    .put("note", json!(clause.note))
                    .put("uncertain", json!(clause.uncertain))
                    .done()
            })
            .collect();
        let lasting = self
            .lasting
            .iter()
            .map(|lasting| {
                let changes = lasting
                    .changes
                    .iter()
                    .map(|change| {
                        Out::new()
                            .put("change", term_to(&change.change))
                            .put("by", parts_to(&change.by))
                            .put("applies_to", change.applies_to.as_ref().map(term_to).unwrap_or(Value::Null))
                            .put("if", terms_to(&change.conditions))
                            .put("replaces", json!(change.replaces))
                            .put("thresholds", parts_to(&change.thresholds))
                            .put("note", json!(change.note))
                            .done()
                    })
                    .collect();
                Out::new()
                    .put("name", json!(lasting.name))
                    .put("kind", term_to(&lasting.kind))
                    .put("on", terms_to(&lasting.on))
                    .put("for", parts_to(&lasting.lasts))
                    .put("charges", parts_to(&lasting.charges))
                    .put("counts", json!(lasting.counts))
                    .put("changes", Value::Array(changes))
                    .put("ends", terms_to(&lasting.ends))
                    .put("thresholds", parts_to(&lasting.thresholds))
                    .put("renews", json!(lasting.renews))
                    .put("removable", json!(lasting.removable))
                    .put("stacking", json!(lasting.stacking))
                    .put("granted_by", json!(lasting.granted_by))
                    .put("changed_by", json!(lasting.changed_by))
                    .put("note", json!(lasting.note))
                    .done()
            })
            .collect();
        let rules = self
            .rules
            .iter()
            .map(|rule| {
                Out::new()
                    .put("rule", term_to(&rule.rule))
                    .put("if", terms_to(&rule.conditions))
                    .put("amount", parts_to(&rule.amount))
                    .done()
            })
            .collect();
        let variant = self.variant.as_ref().map(|variant| {
            Out::new().put("is", json!(variant.is)).put("matched_by", json!(variant.matched_by)).done()
        });
        Out::new()
            .put("kind", self.kind.as_ref().map(term_to).unwrap_or(Value::Null))
            .put("aim", self.aim.as_ref().map(term_to).unwrap_or(Value::Null))
            .put("costs", json!(self.costs))
            .put("variant", variant.unwrap_or(Value::Null))
            .put("applies_when", terms_to(&self.applies_when))
            .put("rules", Value::Array(rules))
            .put("clauses", Value::Array(clauses))
            .put("lasting", Value::Array(lasting))
            .put("notes", Value::Object(self.notes.clone()))
            .done()
    }

    /// Reads a skill file's `does` section, and refuses anything it does not know. Whether each term
    /// is one the pack states is checked when the catalog loads (`Terms.rs`).
    pub fn from_json(value: &Value) -> Result<Self, SkillError> {
        let top = Fields::new(
            value,
            "`does`".to_owned(),
            &["kind", "aim", "costs", "variant", "applies_when", "rules", "clauses", "lasting", "notes"],
        )?;
        let variant = match top.object.get("variant") {
            None => None,
            Some(value) => {
                let fields = Fields::new(value, "`does.variant`".to_owned(), &["is", "matched_by"])?;
                Some(Variant { is: fields.word("is")?, matched_by: fields.word("matched_by")? })
            }
        };
        let mut rules = Vec::new();
        for (index, value) in top.list("rules")?.iter().enumerate() {
            let fields = Fields::new(value, format!("rule {}", index + 1), &["rule", "if", "amount"])?;
            rules.push(Rule {
                rule: fields.term("rule")?,
                conditions: fields.terms("if")?,
                amount: fields.parts("amount")?,
            });
        }
        let mut lasting = Vec::new();
        for (index, value) in top.list("lasting")?.iter().enumerate() {
            let fields = Fields::new(
                value,
                format!("lasting effect {}", index + 1),
                &[
                    "name", "kind", "on", "for", "charges", "counts", "changes", "ends", "thresholds",
                    "renews", "removable", "stacking", "granted_by", "changed_by", "note",
                ],
            )?;
            let name = fields.word("name")?;
            let mut changes = Vec::new();
            for (number, value) in fields.list("changes")?.iter().enumerate() {
                let change = Fields::new(
                    value,
                    format!("lasting effect `{name}`, change {}", number + 1),
                    &["change", "by", "applies_to", "if", "replaces", "thresholds", "note"],
                )?;
                changes.push(Change {
                    change: change.term("change")?,
                    by: change.parts("by")?,
                    applies_to: change.optional_term("applies_to")?,
                    conditions: change.terms("if")?,
                    replaces: change.flag("replaces")?,
                    thresholds: change.parts("thresholds")?,
                    note: change.optional_word("note")?,
                });
            }
            if lasting.iter().any(|known: &Lasting| known.name == name) {
                return refuse(format!("the lasting effect `{name}` is stated twice"));
            }
            lasting.push(Lasting {
                kind: fields.term("kind")?,
                on: fields.terms("on")?,
                lasts: fields.parts("for")?,
                charges: fields.parts("charges")?,
                counts: fields.words("counts")?,
                changes,
                ends: fields.terms("ends")?,
                thresholds: fields.parts("thresholds")?,
                renews: fields.optional_word("renews")?,
                removable: fields.optional_word("removable")?,
                stacking: fields.optional_word("stacking")?,
                granted_by: fields.optional_word("granted_by")?,
                changed_by: fields.words("changed_by")?,
                note: fields.optional_word("note")?,
                name,
            });
        }
        let mut clauses: Vec<Clause> = Vec::new();
        for (index, value) in top.list("clauses")?.iter().enumerate() {
            let fields = Fields::new(
                value,
                format!("clause {}", index + 1),
                &[
                    "n", "when", "if", "do", "to", "amount", "for", "thresholds", "applies_to",
                    "modifies", "inside", "replaces", "note", "uncertain",
                ],
            )?;
            let Some(n) = fields.number("n")? else {
                return refuse(format!("clause {}: `n` is missing", index + 1));
            };
            if clauses.iter().any(|known| known.n == n) {
                return refuse(format!("clause {n} is stated twice"));
            }
            let inside = fields.optional_word("inside")?;
            if let Some(name) = &inside
                && !lasting.iter().any(|known| &known.name == name)
            {
                return refuse(format!("clause {n} is inside `{name}`, which is not a lasting effect of the skill"));
            }
            clauses.push(Clause {
                n,
                when: fields.term("when")?,
                conditions: fields.terms("if")?,
                does: fields.term("do")?,
                to: fields.optional_term("to")?,
                amount: fields.parts("amount")?,
                lasts: fields.parts("for")?,
                thresholds: fields.parts("thresholds")?,
                applies_to: fields.optional_term("applies_to")?,
                modifies: fields.number("modifies")?,
                inside,
                replaces: fields.flag("replaces")?,
                note: fields.optional_word("note")?,
                uncertain: fields.optional_word("uncertain")?,
            });
        }
        for clause in &clauses {
            if let Some(other) = clause.modifies
                && !clauses.iter().any(|known| known.n == other)
            {
                return refuse(format!("clause {} modifies clause {other}, which the skill does not have", clause.n));
            }
        }
        let mut notes = Map::new();
        if let Some(value) = top.object.get("notes") {
            let mut known: Vec<&str> = NOTE_LISTS.to_vec();
            known.push("unusual");
            let fields = Fields::new(value, "`does.notes`".to_owned(), &known)?;
            for key in NOTE_LISTS {
                let list = fields.words(key)?;
                if !list.is_empty() {
                    notes.insert(key.to_owned(), json!(list));
                }
            }
            if let Some(unusual) = fields.optional_word("unusual")? {
                notes.insert("unusual".to_owned(), json!(unusual));
            }
        }
        Ok(Self {
            kind: top.optional_term("kind")?,
            aim: top.optional_term("aim")?,
            costs: top.words("costs")?,
            variant,
            applies_when: top.terms("applies_when")?,
            rules,
            clauses,
            lasting,
            notes,
        })
    }

    /// Every term the skill uses, with the field of `terms.json` it belongs to.
    pub fn terms(&self) -> Vec<(&'static str, &Term)> {
        let mut all: Vec<(&'static str, &Term)> = Vec::new();
        all.extend(self.kind.iter().map(|term| ("kind", term)));
        all.extend(self.aim.iter().map(|term| ("aim", term)));
        all.extend(self.applies_when.iter().map(|term| ("applies_when", term)));
        for rule in &self.rules {
            all.push(("rule", &rule.rule));
            all.extend(rule.conditions.iter().map(|term| ("if", term)));
        }
        for clause in &self.clauses {
            all.push(("when", &clause.when));
            all.extend(clause.conditions.iter().map(|term| ("if", term)));
            all.push(("do", &clause.does));
            all.extend(clause.to.iter().map(|term| ("to", term)));
            all.extend(clause.applies_to.iter().map(|term| ("applies_to", term)));
        }
        for lasting in &self.lasting {
            all.push(("lasting_kind", &lasting.kind));
            all.extend(lasting.on.iter().map(|term| ("to", term)));
            all.extend(lasting.ends.iter().map(|term| ("ends", term)));
            for change in &lasting.changes {
                all.push(("change", &change.change));
                all.extend(change.applies_to.iter().map(|term| ("applies_to", term)));
                all.extend(change.conditions.iter().map(|term| ("if", term)));
            }
        }
        all
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub(crate) const BLURRED: &str = r#"{
        "kind": { "is": "hex_spell", "says": "hex spell" },
        "aim": { "is": "target_foe", "says": "target foe" },
        "costs": [ "10 Energy" ],
        "clauses": [
          { "n": 1, "when": { "is": "on_use", "says": "on use" },
            "do": { "is": "put_lasting_effect", "with": "Blurred Vision", "says": "put lasting effect: Blurred Vision" },
            "to": { "is": "target_foe_and_area", "says": "target foe and foes adjacent to target" },
            "for": [ { "part": "base", "value": "4...10 seconds", "from": "duration" } ] } ],
        "lasting": [
          { "name": "Blurred Vision", "kind": { "is": "hex", "says": "hex" },
            "on": [ { "is": "target_foe_and_area", "says": "target foe and foes adjacent to target" } ],
            "changes": [ { "change": { "is": "miss_chance", "says": "chance to miss" },
                           "by": [ { "part": "percent", "value": "50%", "from": "fixed" } ],
                           "applies_to": { "is": "attacks", "says": "attacks" } } ],
            "ends": [ { "is": "duration_elapses", "says": "after its duration" } ] } ],
        "notes": { "unusual": "none" } }"#;

    #[test]
    fn what_a_skill_does_reads_back_as_it_was_written() {
        let does = Does::from_json(&serde_json::from_str(BLURRED).expect("json")).expect("it reads");
        assert_eq!(does.clauses[0].does.with.as_deref(), Some("Blurred Vision"));
        assert_eq!(does.clauses[0].lasts[0].from, Source::Duration);
        assert_eq!(does.lasting[0].changes[0].by[0].part, PartKind::Percent);
        assert_eq!(Does::from_json(&does.to_json()).expect("it reads again"), does);
        let fields: Vec<&str> = does.terms().iter().map(|(field, _)| *field).collect();
        assert_eq!(fields, ["kind", "aim", "when", "do", "to", "lasting_kind", "to", "ends", "change", "applies_to"]);
    }

    #[test]
    fn a_broken_section_is_refused() {
        for (from, to) in [
            ("\"costs\"", "\"price\""),
            ("\"from\": \"duration\"", "\"from\": \"rank\""),
            ("\"part\": \"percent\"", "\"part\": \"most\""),
            ("\"n\": 1,", ""),
            ("\"says\": \"on use\"", "\"said\": \"on use\""),
            ("\"n\": 1,", "\"n\": 1, \"modifies\": 9,"),
            ("\"n\": 1,", "\"n\": 1, \"inside\": \"Clear Vision\","),
            ("\"costs\": [ \"10 Energy\" ]", "\"costs\": []"),
        ] {
            assert!(BLURRED.contains(from), "{from} is in the section");
            let value: Value = serde_json::from_str(&BLURRED.replace(from, to)).expect("json");
            assert!(Does::from_json(&value).is_err(), "{to} is refused");
        }
    }
}

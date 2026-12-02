//! The terms a pack's skills are written in: the words of the mechanics model.
//!
//! A pack states them in `terms.json` at the top of its `World/skills/` tree, by field: what a
//! clause does (`do`), what starts it (`when`), what must hold (`if`), who it acts on (`to`), what a
//! lasting effect changes (`change`), how it ends (`ends`), and the rest (`Does.rs`). Each term has
//! a definition, and the element of the reference's model it corresponds to, with how well it fits
//! (`docs/evidence/mechanics-model/mapping.md`). A skill file that names a term the pack's file does
//! not have stops the load.
//!
//! The terms of the Vanilla pack are the groups the skill census merged its phrases into
//! (`docs/port/30-skill-census.md`). Each term is a mechanism the model is to carry out; a mechanism
//! is code, and which terms are carried out is recorded as they are built
//! (`docs/port/31-mechanics-model.md`).

use std::path::Path;

use serde_json::Value;

use super::record::{Skill, SkillError};

/// The name of the file at the top of a pack's skills tree that states the terms.
pub const TERMS_FILE: &str = "terms.json";

/// The fields a skill's `does` section names terms for, in the order the file states them.
pub const FIELDS: [&str; 12] = [
    "kind",
    "aim",
    "applies_when",
    "rule",
    "when",
    "if",
    "do",
    "to",
    "applies_to",
    "lasting_kind",
    "change",
    "ends",
];

/// How well the reference's model expresses a term.
pub const FITS: [&str; 4] = ["same", "close", "partial", "none"];

/// One term.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TermDefinition {
    /// Its name, as a skill file writes it.
    pub name: String,
    /// What it means.
    pub definition: String,
    /// What a use of it may carry, in words.
    pub parameters: Vec<String>,
    /// The elements of the reference's model that express it, with their file and line.
    pub reference: Vec<String>,
    /// How well they express it: one of [`FITS`].
    pub fit: String,
    /// How the game differs from the reference here.
    pub difference: Option<String>,
}

/// Every term of a pack, by field.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Terms {
    fields: Vec<(String, Vec<TermDefinition>)>,
}

fn refuse<T>(reason: impl Into<String>) -> Result<T, SkillError> {
    Err(SkillError(reason.into()))
}

fn words(value: &Value, key: &str, at: &str) -> Result<Vec<String>, SkillError> {
    match value.get(key) {
        None => Ok(Vec::new()),
        Some(Value::Array(items)) => items
            .iter()
            .map(|item| match item.as_str() {
                Some(word) => Ok(word.to_owned()),
                None => refuse(format!("{at}: `{key}` holds something that is not a word")),
            })
            .collect(),
        Some(_) => refuse(format!("{at}: `{key}` is not a list")),
    }
}

fn word(value: &Value, key: &str, at: &str) -> Result<String, SkillError> {
    match value.get(key).and_then(Value::as_str) {
        Some(word) if !word.is_empty() => Ok(word.to_owned()),
        _ => refuse(format!("{at}: `{key}` is missing or is not a word")),
    }
}

impl Terms {
    /// Reads the text of a `terms.json`: `{ "fields": [ { "name", "terms": [ { "name",
    /// "definition", "parameters", "reference", "fit", "difference" } ] } ] }`. Every field of
    /// [`FIELDS`] is stated once, in that order; any other field, a term stated twice, and a fit
    /// not in [`FITS`] are refused.
    pub fn from_json(text: &str) -> Result<Self, SkillError> {
        let value: Value = serde_json::from_str(text)
            .map_err(|error| SkillError(format!("the file is not JSON: {error}")))?;
        let Some(object) = value.as_object() else {
            return refuse("the file is not an object");
        };
        if let Some(key) = object.keys().find(|key| *key != "fields") {
            return refuse(format!("the file has no field named `{key}`"));
        }
        let Some(list) = object.get("fields").and_then(Value::as_array) else {
            return refuse("`fields` is missing or is not a list");
        };
        let stated: Vec<String> =
            list.iter().map(|field| word(field, "name", "a field")).collect::<Result<_, _>>()?;
        if stated != FIELDS {
            return refuse(format!("the fields are {stated:?}; they must be {FIELDS:?}"));
        }
        let mut fields = Vec::new();
        for (entry, name) in list.iter().zip(stated) {
            let at = format!("field `{name}`");
            if let Some(key) = entry.as_object().and_then(|o| o.keys().find(|k| !["name", "terms"].contains(&k.as_str()))) {
                return refuse(format!("{at} has no field named `{key}`"));
            }
            let Some(items) = entry.get("terms").and_then(Value::as_array) else {
                return refuse(format!("{at}: `terms` is missing or is not a list"));
            };
            let mut terms: Vec<TermDefinition> = Vec::new();
            for item in items {
                let Some(fields_of) = item.as_object() else {
                    return refuse(format!("{at}: a term is not an object"));
                };
                let known = ["name", "definition", "parameters", "reference", "fit", "difference"];
                if let Some(key) = fields_of.keys().find(|key| !known.contains(&key.as_str())) {
                    return refuse(format!("{at}: a term has no field named `{key}`"));
                }
                let term_name = word(item, "name", &at)?;
                let at = format!("{at}, term `{term_name}`");
                if terms.iter().any(|known| known.name == term_name) {
                    return refuse(format!("{at} is stated twice"));
                }
                let fit = word(item, "fit", &at)?;
                if !FITS.contains(&fit.as_str()) {
                    return refuse(format!("{at}: `{fit}` is not a fit"));
                }
                terms.push(TermDefinition {
                    definition: word(item, "definition", &at)?,
                    parameters: words(item, "parameters", &at)?,
                    reference: words(item, "reference", &at)?,
                    difference: match item.get("difference") {
                        None => None,
                        Some(_) => Some(word(item, "difference", &at)?),
                    },
                    fit,
                    name: term_name,
                });
            }
            fields.push((name, terms));
        }
        Ok(Self { fields })
    }

    /// Reads a pack's `terms.json` from the top of its skills tree.
    pub fn load(root: &Path) -> Result<Self, SkillError> {
        let path = root.join(TERMS_FILE);
        let text = std::fs::read_to_string(&path)
            .map_err(|error| SkillError(format!("{} does not read: {error}", path.display())))?;
        Self::from_json(&text).map_err(|error| SkillError(format!("{}: {error}", path.display())))
    }

    /// The terms of one field.
    pub fn field(&self, name: &str) -> &[TermDefinition] {
        self.fields.iter().find(|(field, _)| field == name).map(|(_, terms)| terms.as_slice()).unwrap_or(&[])
    }

    /// The term of a field with this name.
    pub fn term(&self, field: &str, name: &str) -> Option<&TermDefinition> {
        self.field(field).iter().find(|term| term.name == name)
    }

    /// Refuses a skill whose `does` names a term this pack does not have.
    pub fn check(&self, skill: &Skill) -> Result<(), SkillError> {
        let Some(does) = &skill.does else { return Ok(()) };
        for (field, term) in does.terms() {
            if self.term(field, &term.is).is_none() {
                return refuse(format!(
                    "skill {} names `{}` as a `{field}` term, which the pack does not have",
                    skill.id, term.is
                ));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn small() -> String {
        let fields: Vec<String> = FIELDS
            .iter()
            .map(|field| {
                let terms = if *field == "do" {
                    r#"[ { "name": "deal_damage", "definition": "the target takes damage", "reference": [ "SPELL_EFFECT_SCHOOL_DAMAGE" ], "fit": "close" } ]"#
                } else {
                    "[]"
                };
                format!(r#"{{ "name": "{field}", "terms": {terms} }}"#)
            })
            .collect();
        format!(r#"{{ "fields": [ {} ] }}"#, fields.join(", "))
    }

    #[test]
    fn a_pack_states_its_terms_by_field() {
        let terms = Terms::from_json(&small()).expect("the file reads");
        assert_eq!(terms.term("do", "deal_damage").map(|term| term.fit.as_str()), Some("close"));
        assert!(terms.term("when", "deal_damage").is_none(), "a term belongs to its field");
    }

    #[test]
    fn a_broken_file_is_refused() {
        let good = small();
        for (from, to) in [
            ("\"fit\": \"close\"", "\"fit\": \"loose\""),
            ("\"name\": \"ends\"", "\"name\": \"endings\""),
            ("\"definition\"", "\"meaning\""),
        ] {
            assert!(good.contains(from), "{from} is in the file");
            assert!(Terms::from_json(&good.replace(from, to)).is_err(), "{to} is refused");
        }
    }
}

//! `kryta-skill-does`: writes what each skill does into its `skill.json`, and the pack's
//! `terms.json`, from the skill census and its mapping onto the mechanics model.
//!
//! ```text
//! kryta-skill-does --skills <World/skills folder> --evidence <docs/evidence>
//! ```
//!
//! What it reads:
//!
//! - `skill-census/clauses/*.json`: every skill with a wiki page, written as clauses
//!   (`skill-census/BRIEF-clauses.md`);
//! - `skill-census/merged/<field>.json`: every phrase of each field, merged by meaning into groups;
//! - `mechanics-model/mapping.json`: each group set against the reference's model.
//!
//! Each group becomes a term of `terms.json`, and each phrase of a skill is written as the term of
//! its group, with the phrase kept beside it. A phrase that is in no group stops the run: every
//! word a skill uses is a term of the pack (`game/src/Skills/Terms.rs`). What a term carries
//! (`with`) is the text after the phrase's colon ("apply condition: Bleeding"), and for damage, its
//! type ("deal fire damage"). A skill the census did not
//! read keeps no `does` section.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use game::skills::catalog::{folder_id, SKILL_FILE};
use game::skills::terms::{FIELDS, TERMS_FILE};
use game::skills::{Change, Clause, Does, Lasting, Part, PartKind, Rule, Skill, Source, Term, Variant};
use serde_json::{json, Map, Value};

/// For each field of `terms.json`, the census's file of groups for it.
const CENSUS_FIELD: [(&str, &str); 12] = [
    ("kind", "kind"),
    ("aim", "targets"),
    ("applies_when", "applies_when"),
    ("rule", "self_rule"),
    ("when", "when"),
    ("if", "if"),
    ("do", "do"),
    ("to", "to"),
    ("applies_to", "applies_to"),
    ("lasting_kind", "lasting_kind"),
    ("change", "change"),
    ("ends", "ends"),
];

const NOTE_LISTS: [&str; 5] =
    ["page_disagrees", "heroai_disagrees", "ai_usage", "versions", "unused_client_amounts"];

struct Arguments {
    skills: PathBuf,
    evidence: PathBuf,
}

fn arguments() -> Result<Arguments, String> {
    let usage = "usage: kryta-skill-does --skills <folder> --evidence <folder>";
    let mut found: BTreeMap<String, PathBuf> = BTreeMap::new();
    let mut list = std::env::args().skip(1);
    while let Some(flag) = list.next() {
        let value = list.next().ok_or(usage)?;
        found.insert(flag, PathBuf::from(value));
    }
    let mut take = |flag: &str| found.remove(flag).ok_or_else(|| format!("{flag} is missing; {usage}"));
    Ok(Arguments { skills: take("--skills")?, evidence: take("--evidence")? })
}

fn read_json(path: &Path) -> Result<Value, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))
}

/// A value as words: a string trimmed, null as nothing, anything else as its JSON.
fn text(value: &Value) -> String {
    match value {
        Value::String(word) => word.trim().to_owned(),
        Value::Null => String::new(),
        other => other.to_string(),
    }
}

fn optional(value: &Value) -> Option<String> {
    Some(text(value)).filter(|word| !word.is_empty())
}

fn list(value: &Value) -> &[Value] {
    value.as_array().map(Vec::as_slice).unwrap_or(&[])
}

fn texts(value: &Value) -> Vec<String> {
    list(value).iter().filter_map(optional).collect()
}

/// The census's groups: for each census field, each phrase's group, and each group's own entry.
struct Groups {
    of_phrase: BTreeMap<String, BTreeMap<String, String>>,
    entries: BTreeMap<String, Vec<Value>>,
}

impl Groups {
    fn read(evidence: &Path) -> Result<Self, String> {
        let mut of_phrase = BTreeMap::new();
        let mut entries = BTreeMap::new();
        for (_, census) in CENSUS_FIELD {
            let path = evidence.join("skill-census/merged").join(format!("{census}.json"));
            let mut phrases = BTreeMap::new();
            let groups = read_json(&path)?["groups"].as_array().cloned().unwrap_or_default();
            for group in &groups {
                for member in list(&group["members"]) {
                    phrases.insert(text(member), text(&group["name"]));
                }
            }
            of_phrase.insert(census.to_owned(), phrases);
            entries.insert(census.to_owned(), groups);
        }
        Ok(Self { of_phrase, entries })
    }

    /// The term a phrase of a census field is written as.
    fn term(&self, census: &str, phrase: &Value, at: &str) -> Result<Term, String> {
        let says = text(phrase);
        let Some(is) = self.of_phrase.get(census).and_then(|of| of.get(&says)) else {
            return Err(format!("{at}: the {census} phrase `{says}` is in no group"));
        };
        let mut with = says.split_once(": ").map(|(_, rest)| rest.trim().to_owned()).filter(|w| !w.is_empty());
        // The damage type is the word between "deal" and "damage" (`merged/do.json`, `deal_damage`).
        if is == "deal_damage" {
            let words: Vec<&str> = says.split(' ').collect();
            if let ["deal" | "take", kind, "damage"] = words.as_slice() {
                with = Some((*kind).to_owned());
            }
        }
        Ok(Term { is: is.clone(), with, says })
    }

    fn optional_term(&self, census: &str, phrase: &Value, at: &str) -> Result<Option<Term>, String> {
        if text(phrase).is_empty() { Ok(None) } else { self.term(census, phrase, at).map(Some) }
    }

    fn terms(&self, census: &str, phrases: &Value, at: &str) -> Result<Vec<Term>, String> {
        list(phrases).iter().filter(|p| !text(p).is_empty()).map(|p| self.term(census, p, at)).collect()
    }
}

fn parts(value: &Value, at: &str) -> Result<Vec<Part>, String> {
    let mut out = Vec::new();
    for part in list(value) {
        let kind = text(&part["part"]).replace(' ', "_");
        let from = match text(&part["from"]).as_str() {
            "bonus" => "bonus_scale".to_owned(),
            other => other.to_owned(),
        };
        out.push(Part {
            part: PartKind::from_name(&kind).ok_or_else(|| format!("{at}: `{kind}` is not a part"))?,
            of: optional(&part["of"]),
            value: text(&part["value"]),
            from: Source::from_name(&from).ok_or_else(|| format!("{at}: `{from}` is not a source"))?,
        });
    }
    Ok(out)
}

fn replaces(value: &Value, at: &str) -> Result<bool, String> {
    match optional(value).as_deref() {
        None => Ok(false),
        Some("replaces") => Ok(true),
        Some(other) => Err(format!("{at}: the mode `{other}` is not `replaces`")),
    }
}

/// One skill of the census, written in terms.
fn does(skill: &Value, groups: &Groups) -> Result<Does, String> {
    let at = format!("skill {}", skill["id"]);
    let at = at.as_str();
    let mut rules = Vec::new();
    for rule in list(&skill["self_rules"]) {
        if rule.is_string() {
            rules.push(Rule { rule: groups.term("self_rule", rule, at)?, conditions: Vec::new(), amount: Vec::new() });
        } else {
            rules.push(Rule {
                rule: groups.term("self_rule", &rule["rule"], at)?,
                conditions: groups.terms("if", &rule["if"], at)?,
                amount: parts(&rule["amount"], at)?,
            });
        }
    }
    let mut lasting = Vec::new();
    for item in list(&skill["lasting"]) {
        let mut changes = Vec::new();
        for change in list(&item["while_active"]) {
            changes.push(Change {
                change: groups.term("change", &change["change"], at)?,
                by: parts(&change["by"], at)?,
                applies_to: groups.optional_term("applies_to", &change["applies_to"], at)?,
                conditions: groups.terms("if", &change["if"], at)?,
                replaces: replaces(&change["mode"], at)?,
                thresholds: parts(&change["thresholds"], at)?,
                note: optional(&change["note"]),
            });
        }
        let mut thresholds = Vec::new();
        for key in ["thresholds", "end_thresholds", "ends_thresholds"] {
            thresholds.extend(parts(&item[key], at)?);
        }
        lasting.push(Lasting {
            name: text(&item["name"]),
            kind: groups.term("lasting_kind", &item["kind"], at)?,
            on: groups.terms("to", &item["on"], at)?,
            lasts: parts(&item["for"], at)?,
            charges: parts(&item["charges"], at)?,
            counts: texts(&item["counts"]),
            changes,
            ends: groups.terms("ends", &item["ends"], at)?,
            thresholds,
            renews: optional(&item["renews"]),
            removable: optional(&item["removable"]),
            stacking: optional(&item["stacking"]),
            granted_by: optional(&item["granted_by"]),
            changed_by: texts(&item["changed_by"]),
            note: optional(&item["note"]),
        });
    }
    let mut clauses = Vec::new();
    for clause in list(&skill["clauses"]) {
        let n = clause["n"].as_u64().and_then(|n| u32::try_from(n).ok()).ok_or(format!("{at}: a clause has no `n`"))?;
        clauses.push(Clause {
            n,
            when: groups.term("when", &clause["when"], at)?,
            conditions: groups.terms("if", &clause["if"], at)?,
            does: groups.term("do", &clause["do"], at)?,
            to: groups.optional_term("to", &clause["to"], at)?,
            amount: parts(&clause["amount"], at)?,
            lasts: parts(&clause["for"], at)?,
            thresholds: parts(&clause["thresholds"], at)?,
            applies_to: groups.optional_term("applies_to", &clause["applies_to"], at)?,
            modifies: clause["modifies_clause"].as_u64().and_then(|n| u32::try_from(n).ok()),
            inside: optional(&clause["inside"]),
            replaces: replaces(&clause["mode"], at)?,
            note: optional(&clause["note"]),
            uncertain: optional(&clause["uncertain"]),
        });
    }
    let variant = match &skill["variant"] {
        Value::Object(_) => Some(Variant { is: text(&skill["variant"]["is"]), matched_by: text(&skill["variant"]["matched_by"]) }),
        _ => None,
    };
    let mut notes = Map::new();
    for key in NOTE_LISTS {
        let items = texts(&skill[key]);
        if !items.is_empty() {
            notes.insert(key.to_owned(), json!(items));
        }
    }
    if let Some(unusual) = optional(&skill["unusual"]) {
        notes.insert("unusual".to_owned(), json!(unusual));
    }
    Ok(Does {
        kind: groups.optional_term("kind", &skill["kind"], at)?,
        aim: groups.optional_term("targets", &skill["targets"], at)?,
        costs: texts(&skill["costs"]),
        variant,
        applies_when: groups.terms("applies_when", &skill["applies_when"], at)?,
        rules,
        clauses,
        lasting,
        notes,
    })
}

/// The pack's `terms.json`: every group, by field, with its place in the reference's model.
fn terms_file(groups: &Groups, evidence: &Path) -> Result<String, String> {
    let mapping = read_json(&evidence.join("mechanics-model/mapping.json"))?;
    let mut placed: BTreeMap<(String, String), &Value> = BTreeMap::new();
    for entry in list(&mapping["groups"]) {
        placed.insert((text(&entry["field"]), text(&entry["group"])), entry);
    }
    let mut fields = Vec::new();
    for (field, census) in CENSUS_FIELD {
        let mut terms = Vec::new();
        for group in &groups.entries[census] {
            let name = text(&group["name"]);
            let Some(place) = placed.get(&(census.to_owned(), name.clone())) else {
                return Err(format!("the {census} group `{name}` is not in mapping.json"));
            };
            let mut term = Map::new();
            term.insert("name".to_owned(), json!(name));
            term.insert("definition".to_owned(), json!(text(&group["definition"])));
            let parameters = texts(&group["parameters"]);
            if !parameters.is_empty() {
                term.insert("parameters".to_owned(), json!(parameters));
            }
            term.insert("reference".to_owned(), json!(texts(&place["reference"])));
            term.insert("fit".to_owned(), json!(text(&place["fit"])));
            if let Some(difference) = optional(&place["difference"]) {
                term.insert("difference".to_owned(), json!(difference));
            }
            terms.push(Value::Object(term));
        }
        fields.push(json!({ "name": field, "terms": terms }));
    }
    assert_eq!(CENSUS_FIELD.map(|(field, _)| field), FIELDS, "the fields are the reader's");
    let body = serde_json::to_string_pretty(&json!({ "fields": fields })).map_err(|e| e.to_string())?;
    Ok(body + "\n")
}

/// Every skill file under the tree, by the id its folder states.
fn skill_files(root: &Path) -> Result<BTreeMap<u32, PathBuf>, String> {
    let mut out = BTreeMap::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(folder) = stack.pop() {
        for entry in std::fs::read_dir(&folder).map_err(|e| format!("{}: {e}", folder.display()))? {
            let path = entry.map_err(|e| e.to_string())?.path();
            if path.is_dir() {
                stack.push(path);
            } else if path.file_name().and_then(|n| n.to_str()) == Some(SKILL_FILE)
                && let Some(id) = folder_id(&folder)
            {
                out.insert(id, path);
            }
        }
    }
    Ok(out)
}

fn run() -> Result<(), String> {
    let arguments = arguments()?;
    let groups = Groups::read(&arguments.evidence)?;
    let terms = terms_file(&groups, &arguments.evidence)?;
    let files = skill_files(&arguments.skills)?;

    let folder = arguments.evidence.join("skill-census/clauses");
    let mut blocks: Vec<PathBuf> = std::fs::read_dir(&folder)
        .map_err(|e| format!("{}: {e}", folder.display()))?
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .collect();
    blocks.sort();
    let mut written = BTreeMap::new();
    for block in blocks {
        for skill in list(&read_json(&block)?["skills"]) {
            let Some(id) = skill["id"].as_u64().and_then(|id| u32::try_from(id).ok()) else { continue };
            written.insert(id, does(skill, &groups)?);
        }
    }

    let (mut changed, mut missing) = (0, Vec::new());
    for (id, stated) in written {
        let Some(path) = files.get(&id) else {
            missing.push(id);
            continue;
        };
        let old = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
        let mut skill = Skill::from_json(&old).map_err(|e| format!("{}: {e}", path.display()))?;
        // The census's own reading is checked by the reader before it is written.
        let checked = Does::from_json(&stated.to_json()).map_err(|e| format!("skill {id}: {e}"))?;
        skill.does = Some(checked);
        let new = skill.to_json().map_err(|e| format!("skill {id}: {e}"))?;
        if new != old {
            std::fs::write(path, new).map_err(|e| format!("{}: {e}", path.display()))?;
            changed += 1;
        }
    }
    std::fs::write(arguments.skills.join(TERMS_FILE), terms).map_err(|e| e.to_string())?;
    println!("{changed} skill files written; terms.json written");
    if !missing.is_empty() {
        println!("{} census skills have no skill file: {missing:?}", missing.len());
    }
    Ok(())
}

fn main() {
    if let Err(error) = run() {
        eprintln!("kryta-skill-does: {error}");
        std::process::exit(1);
    }
}

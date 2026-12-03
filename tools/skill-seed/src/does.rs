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
//! type ("deal fire damage"). A skill the census did not read keeps no `does` section.
//!
//! A skill states only what it is and does (owner, 2026-12-02). What the census read about where and
//! when the world puts a skill in force is the map's setup, as the reference keeps it in
//! `spell_area` apart from the spell, and is not written into the skill: the places, modes, quests,
//! festivals and PvP formats a skill holds in (`applies_when`), which row of a page it is
//! (`variant`), who grants a lasting effect and what changes it from outside (`granted_by`,
//! `changed_by`), the clauses a map's events start or that hold only in a place, mission event or
//! mode, and the rules of where a skill may be had or used and by whom. Those are written, skill by
//! skill, to `skill-census/world-placement.json`, for the map setup to take; their terms are not
//! terms of the pack, so a skill that names one is refused.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use game::skills::catalog::{folder_id, SKILL_FILE};
use game::skills::terms::{FIELDS, TERMS_FILE};
use game::skills::{Change, Clause, Does, Lasting, Part, PartKind, Rule, Skill, Source, Term};
use serde_json::{json, Map, Value};

/// For each field of `terms.json`, the census's file of groups for it.
const CENSUS_FIELD: [(&str, &str); 11] = [
    ("kind", "kind"),
    ("aim", "targets"),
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

/// The terms that are the world's, not the skill's: what starts a clause, what a clause or a change
/// holds in, and the rules of a skill's use.
const WORLD_WHEN: [&str; 3] = ["scripted_event", "shrine_bonus", "blessing_bonus_or_rank"];
const WORLD_IF: [&str; 3] = ["game_mode", "in_location", "during_event"];
const WORLD_RULE: [&str; 5] = ["pve_only", "availability", "acquisition", "codex_restricted", "user_restriction"];

/// Whether a term of a census field is the world's.
fn is_world(census: &str, name: &str) -> bool {
    match census {
        "applies_when" => true,
        "when" => WORLD_WHEN.contains(&name),
        "if" => WORLD_IF.contains(&name),
        "self_rule" => WORLD_RULE.contains(&name),
        _ => false,
    }
}

fn worldly(conditions: &[Term]) -> bool {
    conditions.iter().any(|term| WORLD_IF.contains(&term.is.as_str()))
}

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
        // `applies_when` is read for the world's list only; it is no field of a skill.
        for census in CENSUS_FIELD.iter().map(|(_, census)| *census).chain(["applies_when"]) {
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

/// One skill of the census, written in terms: what the skill does, and what of it is the world's.
fn does(skill: &Value, groups: &Groups) -> Result<(Does, Option<Value>), String> {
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
    // What is the world's is taken out: the rules and clauses it names, a clause that changes one of
    // those, and the standing changes that hold only in a place, event or mode.
    let (world_rules, rules): (Vec<Rule>, Vec<Rule>) =
        rules.into_iter().partition(|rule| WORLD_RULE.contains(&rule.rule.is.as_str()) || worldly(&rule.conditions));
    let (mut world_clauses, mut clauses): (Vec<Clause>, Vec<Clause>) = clauses
        .into_iter()
        .partition(|clause| WORLD_WHEN.contains(&clause.when.is.as_str()) || worldly(&clause.conditions));
    loop {
        let gone: Vec<u32> = world_clauses.iter().map(|clause| clause.n).collect();
        let (more, kept): (Vec<Clause>, Vec<Clause>) =
            clauses.into_iter().partition(|clause| clause.modifies.is_some_and(|n| gone.contains(&n)));
        clauses = kept;
        if more.is_empty() {
            break;
        }
        world_clauses.extend(more);
    }
    let mut world_lasting = Vec::new();
    for (item, census) in lasting.iter_mut().zip(list(&skill["lasting"])) {
        let (moved, kept): (Vec<Change>, Vec<Change>) =
            std::mem::take(&mut item.changes).into_iter().partition(|change| worldly(&change.conditions));
        item.changes = kept;
        let granted_by = optional(&census["granted_by"]);
        let changed_by = texts(&census["changed_by"]);
        if granted_by.is_some() || !changed_by.is_empty() || !moved.is_empty() {
            let changes = Does {
                lasting: vec![Lasting { changes: moved, ..item.clone() }],
                ..Does::default()
            }
            .to_json()["lasting"][0]["changes"]
                .clone();
            let mut entry = Map::new();
            entry.insert("name".to_owned(), json!(item.name));
            for (key, value) in [("granted_by", json!(granted_by)), ("changed_by", json!(changed_by)), ("changes", changes)] {
                if !value.is_null() && value != json!([]) {
                    entry.insert(key.to_owned(), value);
                }
            }
            world_lasting.push(Value::Object(entry));
        }
    }
    let applies_when = groups.terms("applies_when", &skill["applies_when"], at)?;
    let mut world = Does { rules: world_rules, clauses: world_clauses, ..Does::default() }.to_json();
    let place = world.as_object_mut().expect("an object");
    if !applies_when.is_empty() {
        place.insert("applies_when".to_owned(), Value::Array(applies_when.iter().map(|t| json!({ "is": t.is, "says": t.says })).collect()));
    }
    if skill["variant"].is_object() {
        place.insert("variant".to_owned(), skill["variant"].clone());
    }
    if !world_lasting.is_empty() {
        place.insert("lasting".to_owned(), Value::Array(world_lasting));
    }
    let world = if place.is_empty() {
        None
    } else {
        place.insert("id".to_owned(), skill["id"].clone());
        place.insert("name".to_owned(), skill["name"].clone());
        Some(world)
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
    let stated = Does {
        kind: groups.optional_term("kind", &skill["kind"], at)?,
        aim: groups.optional_term("targets", &skill["targets"], at)?,
        costs: texts(&skill["costs"]),
        rules,
        clauses,
        lasting,
        notes,
    };
    Ok((stated, world))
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
            if is_world(census, &name) {
                continue;
            }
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
    let mut world = Vec::new();
    for block in blocks {
        for skill in list(&read_json(&block)?["skills"]) {
            let Some(id) = skill["id"].as_u64().and_then(|id| u32::try_from(id).ok()) else { continue };
            let (stated, placed) = does(skill, &groups)?;
            written.insert(id, stated);
            world.extend(placed);
        }
    }

    let (mut changed, mut missing) = (0, Vec::new());
    for (id, stated) in written {
        let Some(path) = files.get(&id) else {
            missing.push(id);
            continue;
        };
        let old = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
        // The old `does` is replaced whole, so it is not read: it may be in an older form.
        let mut value: Value = serde_json::from_str(&old).map_err(|e| format!("{}: {e}", path.display()))?;
        if let Some(object) = value.as_object_mut() {
            object.remove("does");
        }
        let mut skill = Skill::from_json(&value.to_string()).map_err(|e| format!("{}: {e}", path.display()))?;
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
    let report = json!({
        "about": "What the skill census read about where and when the world puts each skill in force. It is the map setup's, not the skill's, and is not in the skill files (kryta-skill-does, owner 2026-12-02).",
        "skills": world,
    });
    let path = arguments.evidence.join("skill-census/world-placement.json");
    let body = serde_json::to_string_pretty(&report).map_err(|e| e.to_string())? + "\n";
    std::fs::write(&path, body).map_err(|e| format!("{}: {e}", path.display()))?;
    println!("{changed} skill files written; terms.json written; {} skills have a world part", world.len());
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

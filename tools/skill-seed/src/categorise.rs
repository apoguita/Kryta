//! `kryta-skill-categorise`: writes each skill's categories into its `skill.json`, and the pack's
//! `categories.json`, from the skill census.
//!
//! ```text
//! kryta-skill-categorise --skills <World/skills folder> --evidence <docs/evidence/skill-census>
//!                        --scrape <the scrape's pages folder>
//! ```
//!
//! What it reads (`docs/port/30-skill-census.md`):
//!
//! - `clauses/*.json`: every skill with a wiki page, written as clauses;
//! - `merged/<field>.json`: every phrase of each field, merged by meaning into groups;
//! - `categories/categories.json`: the questions, each answer with its rule over the groups;
//! - `direction.tsv`: for every standing change of a lasting effect, whether it helps or hurts
//!   whoever carries it;
//! - the wiki's "List of monster skills" from the scrape of the whole wiki.
//!
//! A skill takes an answer when any of its groups is one the answer's rule lists. A skill on the
//! wiki's list of monster skills takes `origin: monster_or_npc` in place of `bar_skill`, because the
//! list is the wiki's statement that monsters use it. The question `for_its_carrier` is answered
//! from `direction.tsv`. A skill the census did not read keeps no categories, unless the monster
//! list names it.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use game::skills::Skill;
use serde_json::{json, Value};

/// The fields of a skill written as groups, by the field names the rules use.
type Fields = BTreeMap<&'static str, Vec<String>>;

/// The question added to the census's questions, and its answers (`BRIEF-direction.md`).
const FOR_ITS_CARRIER: (&str, &str, [(&str, &str); 5]) = (
    "for_its_carrier",
    "what do the standing changes of its lasting effects do for whoever carries them?",
    [
        ("helps", "at least one standing change leaves its carrier better off"),
        ("hurts", "at least one standing change leaves its carrier worse off"),
        ("mixed", "a standing change states both, or depends on a stated condition"),
        ("neither", "a standing change states no better or worse: appearance, a skill set, a flag"),
        ("unclear", "the words of a standing change do not say which way it goes"),
    ],
);

struct Arguments {
    skills: PathBuf,
    evidence: PathBuf,
    scrape: PathBuf,
}

fn arguments() -> Result<Arguments, String> {
    let usage = "usage: kryta-skill-categorise --skills <folder> --evidence <folder> --scrape <folder>";
    let mut found: BTreeMap<String, PathBuf> = BTreeMap::new();
    let mut list = std::env::args().skip(1);
    while let Some(flag) = list.next() {
        let value = list.next().ok_or(usage)?;
        found.insert(flag, PathBuf::from(value));
    }
    let mut take = |flag: &str| found.remove(flag).ok_or_else(|| format!("{flag} is missing; {usage}"));
    Ok(Arguments { skills: take("--skills")?, evidence: take("--evidence")?, scrape: take("--scrape")? })
}

fn read_json(path: &Path) -> Result<Value, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))
}

fn text(value: &Value) -> String {
    match value {
        Value::String(word) => word.trim().to_owned(),
        Value::Null => String::new(),
        other => other.to_string(),
    }
}

/// For each field, each phrase's group (`merged/<field>.json`).
fn groups(evidence: &Path) -> Result<BTreeMap<String, BTreeMap<String, String>>, String> {
    let mut all = BTreeMap::new();
    let folder = evidence.join("merged");
    for entry in std::fs::read_dir(&folder).map_err(|e| format!("{}: {e}", folder.display()))? {
        let path = entry.map_err(|e| e.to_string())?.path();
        let Some(field) = path.file_stem().and_then(|s| s.to_str()).map(str::to_owned) else { continue };
        let mut of = BTreeMap::new();
        for group in read_json(&path)?["groups"].as_array().into_iter().flatten() {
            let name = text(&group["name"]);
            for member in group["members"].as_array().into_iter().flatten() {
                of.insert(text(member), name.clone());
            }
        }
        all.insert(field, of);
    }
    Ok(all)
}

/// Every skill of the census as its groups, and the direction of each standing change, by skill id.
fn census(evidence: &Path) -> Result<BTreeMap<u32, (Fields, Vec<String>)>, String> {
    let groups = groups(evidence)?;
    let group = |field: &str, phrase: &Value| -> Option<String> {
        let phrase = text(phrase);
        if phrase.is_empty() { None } else { groups.get(field)?.get(&phrase).cloned() }
    };
    let mut direction: BTreeMap<String, String> = BTreeMap::new();
    let path = evidence.join("direction.tsv");
    let tsv = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    for line in tsv.lines().skip(1) {
        let mut cells = line.split('\t');
        if let (Some(row), Some(answer)) = (cells.next(), cells.next()) {
            direction.insert(row.to_owned(), answer.to_owned());
        }
    }

    let mut out = BTreeMap::new();
    let folder = evidence.join("clauses");
    let mut files: Vec<PathBuf> = std::fs::read_dir(&folder)
        .map_err(|e| format!("{}: {e}", folder.display()))?
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .collect();
    files.sort();
    for file in files {
        for skill in read_json(&file)?["skills"].as_array().into_iter().flatten() {
            let Some(id) = skill["id"].as_u64() else { continue };
            let mut fields: Fields = BTreeMap::new();
            let mut put = |field: &'static str, value: Option<String>| {
                if let Some(value) = value {
                    fields.entry(field).or_default().push(value);
                }
            };
            put("kind", group("kind", &skill["kind"]));
            put("targets", group("targets", &skill["targets"]));
            for item in skill["applies_when"].as_array().into_iter().flatten() {
                put("applies_when", group("applies_when", item));
            }
            for rule in skill["self_rules"].as_array().into_iter().flatten() {
                let phrase = if rule.is_string() { rule } else { &rule["rule"] };
                put("self_rules", group("self_rule", phrase));
            }
            for clause in skill["clauses"].as_array().into_iter().flatten() {
                for field in ["do", "when", "to", "applies_to"] {
                    put(field, group(field, &clause[field]));
                }
                for condition in clause["if"].as_array().into_iter().flatten() {
                    put("if", group("if", condition));
                }
            }
            let mut carrier = Vec::new();
            for (li, lasting) in skill["lasting"].as_array().into_iter().flatten().enumerate() {
                put("lasting_kind", group("lasting_kind", &lasting["kind"]));
                for end in lasting["ends"].as_array().into_iter().flatten() {
                    put("ends", group("ends", end));
                }
                for (wi, change) in lasting["while_active"].as_array().into_iter().flatten().enumerate() {
                    put("change", group("change", &change["change"]));
                    put("applies_to", group("applies_to", &change["applies_to"]));
                    for condition in change["if"].as_array().into_iter().flatten() {
                        put("if", group("if", condition));
                    }
                    if let Some(answer) = direction.get(&format!("{id}.{li}.{wi}")) {
                        carrier.push(answer.clone());
                    }
                }
            }
            out.insert(id as u32, (fields, carrier));
        }
    }
    Ok(out)
}

/// The rules: for each question, each answer with the groups that give it.
struct Rule {
    answer: String,
    when_any: Vec<(String, BTreeSet<String>)>,
}

/// Each question's name, with its answers' rules.
type Rules = Vec<(String, Vec<Rule>)>;

fn rules(evidence: &Path) -> Result<(Value, Rules), String> {
    let file = read_json(&evidence.join("categories").join("categories.json"))?;
    let mut out = Vec::new();
    for axis in file["axes"].as_array().into_iter().flatten() {
        let mut answers = Vec::new();
        for value in axis["values"].as_array().into_iter().flatten() {
            let mut when_any = Vec::new();
            for (field, names) in value["when_any"].as_object().into_iter().flatten() {
                // The census wrote the field of a skill's own rules both ways.
                let field = if field == "self_rule" { "self_rules".to_owned() } else { field.clone() };
                let names: BTreeSet<String> = names.as_array().into_iter().flatten().map(text).collect();
                when_any.push((field, names));
            }
            answers.push(Rule { answer: text(&value["name"]), when_any });
        }
        out.push((text(&axis["name"]), answers));
    }
    Ok((file, out))
}

/// A name as it is compared: letters and digits in lower case, `%xx` escapes and `&...;` entities
/// read out first.
fn bare(name: &str) -> String {
    let mut plain = String::new();
    let mut rest = name;
    while let Some(at) = rest.find('&') {
        plain.push_str(&rest[..at]);
        match rest[at..].find(';') {
            Some(end) if end <= 8 => rest = &rest[at + end + 1..],
            _ => {
                plain.push('&');
                rest = &rest[at + 1..];
            }
        }
    }
    plain.push_str(rest);
    let bytes = plain.as_bytes();
    let mut decoded = String::new();
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%'
            && index + 2 < bytes.len()
            && let Ok(byte) = u8::from_str_radix(&plain[index + 1..index + 3], 16)
        {
            decoded.push(byte as char);
            index += 3;
            continue;
        }
        decoded.push(bytes[index] as char);
        index += 1;
    }
    decoded.chars().filter(char::is_ascii_alphanumeric).map(|c| c.to_ascii_lowercase()).collect()
}

/// The pages the wiki's "List of monster skills" links, each row's skill link: its title and its
/// page, both as `bare` names.
fn monster_list(scrape: &Path) -> Result<BTreeSet<String>, String> {
    let path = scrape.join("List_of_monster_skills.html");
    let bytes = std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    let html = String::from_utf8_lossy(&bytes);
    let mut names = BTreeSet::new();
    for row in html.split("<tr data-name=").skip(1) {
        // The row's second header cell holds the link to the skill's page.
        let Some(cell) = row.splitn(3, "<th").nth(2) else { continue };
        let cell = cell.split("</th>").next().unwrap_or_default();
        for (marker, end) in [("href=\"/wiki/", '"'), ("title=\"", '"')] {
            if let Some(at) = cell.find(marker) {
                let value = cell[at + marker.len()..].split(end).next().unwrap_or_default();
                if !value.is_empty() {
                    names.insert(bare(value));
                }
            }
        }
    }
    Ok(names)
}

/// The names a skill's page goes by: the wiki's title, or the file of its page from the scrape.
fn page_names(skill: &Skill) -> Vec<String> {
    let mut names = Vec::new();
    if let Some(title) = skill.wiki.get("page").and_then(Value::as_str) {
        names.push(bare(title));
    }
    if let Some(file) = skill.wiki.get("rendered page").and_then(|page| page.get("page file")).and_then(Value::as_str) {
        names.push(bare(file.trim_end_matches(".html")));
    }
    names
}

fn skill_files(root: &Path) -> Result<Vec<PathBuf>, String> {
    let mut files = Vec::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(folder) = stack.pop() {
        for entry in std::fs::read_dir(&folder).map_err(|e| format!("{}: {e}", folder.display()))? {
            let path = entry.map_err(|e| e.to_string())?.path();
            if path.is_dir() {
                stack.push(path);
            } else if path.file_name().and_then(|n| n.to_str()) == Some(game::skills::catalog::SKILL_FILE) {
                files.push(path);
            }
        }
    }
    files.sort();
    Ok(files)
}

fn run() -> Result<(), String> {
    let arguments = arguments()?;
    let census = census(&arguments.evidence)?;
    let (file, rules) = rules(&arguments.evidence)?;
    let monsters = monster_list(&arguments.scrape)?;
    println!("the census read {} skills; the wiki's list of monster skills links {} names", census.len(), monsters.len());

    // The pack's questions: the census's, then whom a lasting effect is good or bad for.
    let mut questions: Vec<Value> = file["axes"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|axis| {
            json!({
                "name": text(&axis["name"]),
                "question": text(&axis["question"]),
                "answers": axis["values"].as_array().into_iter().flatten()
                    .map(|value| json!({ "name": text(&value["name"]), "definition": text(&value["definition"]) }))
                    .collect::<Vec<_>>(),
            })
        })
        .collect();
    let (name, question, answers) = FOR_ITS_CARRIER;
    questions.push(json!({
        "name": name,
        "question": question,
        "answers": answers.iter().map(|(name, definition)| json!({ "name": name, "definition": definition })).collect::<Vec<_>>(),
    }));
    let pack = serde_json::to_string_pretty(&json!({ "questions": questions })).map_err(|e| e.to_string())? + "\n";
    game::skills::Categories::from_json(&pack).map_err(|e| format!("the questions written are refused: {e}"))?;
    let pack_file = arguments.skills.join(game::skills::categories::CATEGORIES_FILE);
    std::fs::write(&pack_file, &pack).map_err(|e| format!("{}: {e}", pack_file.display()))?;

    let (mut categorised, mut monsters_marked, mut skills) = (0, 0, 0);
    for path in skill_files(&arguments.skills)? {
        let old = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        let mut skill = Skill::from_json(&old).map_err(|e| format!("{}: {e}", path.display()))?;
        skills += 1;
        let mut categories: BTreeMap<String, Vec<String>> = BTreeMap::new();
        if let Some((fields, carrier)) = census.get(&skill.id) {
            for (question, answers) in &rules {
                let given: Vec<String> = answers
                    .iter()
                    .filter(|rule| {
                        rule.when_any.iter().any(|(field, names)| {
                            fields.get(field.as_str()).is_some_and(|groups| groups.iter().any(|g| names.contains(g)))
                        })
                    })
                    .map(|rule| rule.answer.clone())
                    .collect();
                if !given.is_empty() {
                    categories.insert(question.clone(), given);
                }
            }
            let mut answers: Vec<String> = FOR_ITS_CARRIER.2.iter().map(|(name, _)| (*name).to_owned())
                .filter(|name| carrier.contains(name))
                .collect();
            answers.dedup();
            if !answers.is_empty() {
                categories.insert(FOR_ITS_CARRIER.0.to_owned(), answers);
            }
        }
        if page_names(&skill).iter().any(|name| monsters.contains(name)) {
            let origin = categories.entry("origin".to_owned()).or_default();
            origin.retain(|answer| answer != "bar_skill");
            if !origin.iter().any(|answer| answer == "monster_or_npc") {
                origin.push("monster_or_npc".to_owned());
            }
            monsters_marked += 1;
        }
        if !categories.is_empty() {
            categorised += 1;
        }
        if categories != skill.categories {
            skill.categories = categories;
            let body = skill.to_json().map_err(|e| format!("skill {}: {e}", skill.id))?;
            std::fs::write(&path, body).map_err(|e| format!("{}: {e}", path.display()))?;
        }
    }
    println!(
        "{skills} skill files; {categorised} with categories; {monsters_marked} on the wiki's list of monster skills; the questions are in {}",
        pack_file.display()
    );
    Ok(())
}

fn main() {
    if let Err(error) = run() {
        eprintln!("kryta-skill-categorise: {error}");
        std::process::exit(1);
    }
}

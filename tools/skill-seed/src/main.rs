//! `kryta-skill-seed`: writes a flavor's `World/skills/` tree, one folder for each skill.
//!
//! It is an import, run when a source changes, not a part of the server. Each layer of a skill
//! comes from the source that holds it (`docs/port/28-skill-system.md`):
//!
//! - the client's record, from the skill table inside a `Gw.exe` (`--exe`);
//! - the name, from Py4GW Reforged Native's generated table
//!   (`--names`, `src/GW/skillbar/skill_names.cpp`), then the wiki, then `Skill_<id>`;
//! - when a body uses it, from HeroAI's records (`--heroai`,
//!   `Py4GWCoreLib/HeroAI/custom_skill_src/`), field for field as HeroAI writes them;
//! - what it does, its descriptions and everything else its page holds, from the saved wiki pages
//!   (`--wiki`, the folder of raw `batch-*.json` answers, read whole by `wiki.rs`).
//!
//! ```text
//! cargo run -p kryta-skill-seed -- --exe F:\GW\GW1\Gw.exe \
//!   --names C:\Users\Apo\Py4GW_Reforged_Native\src\GW\skillbar\skill_names.cpp \
//!   --heroai C:\Users\Apo\Py4GW_Reforged\Py4GWCoreLib\HeroAI\custom_skill_src \
//!   --wiki research\wiki-skills \
//!   --out config\flavors\Vanilla\World\skills \
//!   --report research\wiki-skills\wiki-against-client.txt
//! ```
//!
//! It writes and overwrites; it deletes nothing. It prints what it could not read from a source,
//! and exits with 1 when it wrote nothing.

mod scrape;
mod wiki;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use game::data_stores::skill_table::{flags, SkillRecord, SkillTable};
use game::skills::catalog::{folder_name, SKILL_FILE};
use game::skills::record::{
    ConditionKind, Effect, Nature, Skill, SkillType, TargetAllegiance, Text, Usage, CONDITIONS,
    COORDINATION,
};
use serde_json::{json, Map, Value};

/// Py4GW's distances, by name (`Py4GWCoreLib/enums_src/GameData_enums.py:5-15`, `class Range`).
/// HeroAI's records name a distance; the file states the number the name stands for.
const RANGES: [(&str, f64); 15] = [
    ("Touch", 144.0),
    ("Adjacent", 166.0),
    ("Nearby", 252.0),
    ("Area", 322.0),
    ("Earshot", 1012.0),
    ("Shortbow", 1012.0),
    ("Spear", 1012.0),
    ("Spellcast", 1248.0),
    ("Hornbow", 1248.0),
    ("Recurve", 1248.0),
    ("Longbow", 1498.0),
    ("Flatbow", 1498.0),
    ("Spirit", 2500.0),
    ("SafeCompass", 4800.0),
    ("Compass", 5000.0),
];

/// The folder a profession's skills are sorted into, by the record's profession byte.
const PROFESSIONS: [&str; 11] = [
    "common",
    "warrior",
    "ranger",
    "monk",
    "necromancer",
    "mesmer",
    "elementalist",
    "assassin",
    "ritualist",
    "paragon",
    "dervish",
];

struct Arguments {
    exe: PathBuf,
    names: Option<PathBuf>,
    heroai: Option<PathBuf>,
    wiki: Option<PathBuf>,
    out: PathBuf,
    /// Where to write every difference between the wiki and the client, one a line.
    report: Option<PathBuf>,
    /// The folder of pages of the scrape of the whole wiki, for the skills `--wiki` does not reach.
    scrape: Option<PathBuf>,
}

fn arguments() -> Result<Arguments, String> {
    let mut exe = None;
    let mut names = None;
    let mut heroai = None;
    let mut wiki = None;
    let mut out = None;
    let mut report = None;
    let mut scrape = None;
    let mut list = std::env::args().skip(1);
    while let Some(flag) = list.next() {
        let value = list.next().ok_or_else(|| format!("{flag} needs a path"))?;
        let slot = match flag.as_str() {
            "--exe" => &mut exe,
            "--names" => &mut names,
            "--heroai" => &mut heroai,
            "--wiki" => &mut wiki,
            "--out" => &mut out,
            "--report" => &mut report,
            "--scrape" => &mut scrape,
            other => return Err(format!("{other} is not an argument of this program")),
        };
        *slot = Some(PathBuf::from(value));
    }
    Ok(Arguments {
        exe: exe.ok_or("--exe names the client file and is required")?,
        names,
        heroai,
        wiki,
        out: out.ok_or("--out names the skills folder and is required")?,
        report,
        scrape,
    })
}

/// The id and name of every `{id, "Name"},` line of Py4GW's generated table.
fn read_names(path: &Path) -> Result<BTreeMap<u32, String>, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut names = BTreeMap::new();
    for line in text.lines() {
        let Some(body) = line.trim().strip_prefix('{') else { continue };
        let Some((id, rest)) = body.split_once(',') else { continue };
        let Ok(id) = id.trim().parse::<u32>() else { continue };
        let Some(name) = rest.split('"').nth(1) else { continue };
        names.entry(id).or_insert_with(|| name.to_owned());
    }
    Ok(names)
}

/// One value of a HeroAI record line, or why it was not read.
fn heroai_value(
    field: &str,
    kind: ConditionKind,
    text: &str,
    ids: &BTreeMap<String, u32>,
) -> Result<Value, String> {
    let skill_id = |call: &str| -> Result<u32, String> {
        let name = call.split('"').nth(1).ok_or_else(|| format!("{call} names no skill"))?;
        ids.get(name).copied().ok_or_else(|| format!("no skill is named {name}"))
    };
    match kind {
        ConditionKind::Flag => match text {
            "True" => Ok(json!(true)),
            "False" => Ok(json!(false)),
            other => Err(format!("{field} = {other} is not True or False")),
        },
        ConditionKind::Word => Ok(json!(text.trim_matches('"'))),
        ConditionKind::Skills => {
            let inner = text.trim_start_matches('[').trim_end_matches(']');
            let mut list = Vec::new();
            for item in inner.split(',').map(str::trim).filter(|item| !item.is_empty()) {
                list.push(match item.parse::<u32>() {
                    Ok(id) => id,
                    Err(_) => skill_id(item)?,
                });
            }
            Ok(json!(list))
        }
        ConditionKind::Number => {
            if let Some(name) = text.strip_prefix("Range.").and_then(|r| r.strip_suffix(".value")) {
                return RANGES
                    .iter()
                    .find(|(known, _)| *known == name)
                    .map(|(_, distance)| json!(distance))
                    .ok_or_else(|| format!("{field} = {text} names no distance"));
            }
            if let Ok(whole) = text.parse::<i64>() {
                return Ok(json!(whole));
            }
            text.parse::<f64>()
                .map(|number| json!(number))
                .map_err(|_| format!("{field} = {text} is not a number"))
        }
    }
}

/// HeroAI's records, by skill id, and the lines that were not read.
fn read_heroai(
    folder: &Path,
    names: &BTreeMap<u32, String>,
) -> Result<(BTreeMap<u32, Usage>, Vec<String>), String> {
    let ids: BTreeMap<String, u32> =
        names.iter().map(|(id, name)| (name.clone(), *id)).collect();
    let mut records = BTreeMap::new();
    let mut unread = Vec::new();
    let mut files: Vec<PathBuf> = std::fs::read_dir(folder)
        .map_err(|e| format!("{}: {e}", folder.display()))?
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|path| path.extension().and_then(|kind| kind.to_str()) == Some("py"))
        .collect();
    files.sort();

    for file in files {
        let text = std::fs::read_to_string(&file).map_err(|e| format!("{}: {e}", file.display()))?;
        let label = file.file_name().and_then(|n| n.to_str()).unwrap_or("?").to_owned();
        // HeroAI's defaults for the three words (`skill_types.py:105-108`).
        let fresh = || Usage {
            skill_type: SkillType::Skill,
            target_allegiance: TargetAllegiance::Enemy,
            nature: Nature::Offensive,
            stated_conditions: Map::new(),
            stated_coordination: Map::new(),
        };
        let mut current = fresh();
        let mut current_id: Option<u32> = None;
        for (number, line) in text.lines().enumerate() {
            let line = line.split(" #").next().unwrap_or("").trim();
            let place = format!("{label}:{}", number + 1);
            if line == "skill = CustomSkill()" {
                current = fresh();
                current_id = None;
                continue;
            }
            if line == "skill_data[skill.SkillID] = skill" {
                match current_id {
                    Some(id) => {
                        records.insert(id, current.clone());
                    }
                    None => unread.push(format!("{place}: a record with no skill id")),
                }
                continue;
            }
            let Some(assignment) = line.strip_prefix("skill.") else { continue };
            let Some((field, value)) = assignment.split_once('=') else { continue };
            let (field, value) = (field.trim(), value.trim());
            // `SkillType.Spell.value` is the member `Spell` of HeroAI's `SkillType`.
            let member = |prefix: &str| -> Result<&str, String> {
                value
                    .strip_prefix(prefix)
                    .and_then(|rest| rest.strip_suffix(".value"))
                    .ok_or_else(|| format!("{field} = {value} is not a {prefix} value"))
            };
            let unknown = || format!("{field} = {value} is not one of HeroAI's values");
            let outcome: Result<(), String> = match field {
                "SkillID" => {
                    let (call, fallback) = match value.split_once(" or ") {
                        Some((call, fallback)) => (call, fallback.trim().parse::<u32>().ok()),
                        None => (value, None),
                    };
                    let name = call.split('"').nth(1).unwrap_or("");
                    // A record may state the id as a number (`skill.SkillID = 1417`).
                    let stated = call.trim().parse::<u32>().ok();
                    match stated.or(ids.get(name).copied()).filter(|id| *id != 0).or(fallback) {
                        Some(id) => {
                            current_id = Some(id);
                            Ok(())
                        }
                        None => Err(format!("no skill is named {name}")),
                    }
                }
                "SkillType" => member("SkillType.")
                    .and_then(|name| SkillType::from_name(name).ok_or_else(unknown))
                    .map(|v| current.skill_type = v),
                "TargetAllegiance" => member("Skilltarget.")
                    .and_then(|name| TargetAllegiance::from_name(name).ok_or_else(unknown))
                    .map(|v| current.target_allegiance = v),
                "Nature" => member("SkillNature.")
                    .and_then(|name| Nature::from_name(name).ok_or_else(unknown))
                    .map(|v| current.nature = v),
                other => {
                    if let Some(name) = other.strip_prefix("Conditions.") {
                        match CONDITIONS.iter().find(|(known, _)| *known == name) {
                            Some((_, kind)) => heroai_value(name, *kind, value, &ids)
                                .map(|v| drop(current.stated_conditions.insert(name.to_owned(), v))),
                            None => Err(format!("HeroAI has no condition named {name}")),
                        }
                    } else {
                        match COORDINATION.iter().find(|(known, _)| *known == other) {
                            Some((_, kind)) => heroai_value(other, *kind, value, &ids)
                                .map(|v| drop(current.stated_coordination.insert(other.to_owned(), v))),
                            None => Err(format!("HeroAI's record has no field named {other}")),
                        }
                    }
                }
            };
            if let Err(reason) = outcome {
                unread.push(format!("{place}: {reason}"));
            }
        }
    }
    Ok((records, unread))
}

/// A name with only its letters and digits, in lower case: how a wiki page's name and a name from
/// Py4GW's list are compared.
fn bare(name: &str) -> String {
    name.chars().filter(char::is_ascii_alphanumeric).map(|c| c.to_ascii_lowercase()).collect()
}

/// What `read_wiki` answers: the record for each skill id, the records with no id, the pages read.
type WikiRead = (BTreeMap<u32, Value>, Vec<Value>, usize);

/// The wiki's record for each skill id, the records that state no id, and how many pages were read.
/// A page of the game as it is today wins over one of a skill that was removed or never shipped.
fn read_wiki(folder: &Path) -> Result<WikiRead, String> {
    let (records, pages) = wiki::read(folder)?;
    let mut by_id: BTreeMap<u32, Value> = BTreeMap::new();
    let mut without_id = Vec::new();
    for record in records {
        let ids: Vec<u32> = record
            .get("ids")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|id| id.as_u64().and_then(|id| u32::try_from(id).ok()))
            .collect();
        if ids.is_empty() {
            without_id.push(record);
            continue;
        }
        let current = record.get("status").and_then(Value::as_str) == Some("current");
        for id in ids {
            let held_is_current = by_id
                .get(&id)
                .is_some_and(|held| held.get("status").and_then(Value::as_str) == Some("current"));
            if !by_id.contains_key(&id) || (current && !held_is_current) {
                by_id.insert(id, record.clone());
            }
        }
    }
    Ok((by_id, without_id, pages))
}

fn wiki_words(page: &Value, key: &str) -> Vec<String> {
    page.get(key)
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|word| word.as_str().map(str::to_owned))
        .collect()
}

/// What the wiki says the skill does. An amount of the wiki's number table is tied to the client's
/// scale, bonus scale or duration when its two ends are that slot's two ends.
fn effect_from_wiki(page: &Value, record: &SkillRecord) -> Effect {
    let mut effect = Effect {
        causes: wiki_words(page, "causes"),
        removes: wiki_words(page, "removes"),
        requires: wiki_words(page, "requires"),
        prevents: wiki_words(page, "prevents"),
        area: wiki_words(page, "aoe"),
        ..Effect::default()
    };
    let slots = [
        (record.scale0, record.scale15, 2u32),
        (record.bonus_scale0, record.bonus_scale15, 4),
        (record.duration0, record.duration15, 1),
    ];
    let mut means: [Option<String>; 3] = [None, None, None];
    let tables = page.get("progression").and_then(Value::as_array).into_iter().flatten();
    for row in tables.flat_map(|table| table.get("rows").and_then(Value::as_array).into_iter().flatten()) {
        // A row's two ends are its lowest and its highest rank, whatever the table's ranks are: 0
        // and 15 for an attribute, 0 and 10 or 12 for a title.
        let mut ranked: Vec<(u32, u32)> = row
            .get("values")
            .and_then(Value::as_object)
            .into_iter()
            .flatten()
            .filter_map(|(rank, value)| {
                Some((rank.trim().parse().ok()?, value.as_str()?.trim().parse().ok()?))
            })
            .collect();
        ranked.sort_unstable();
        // The client's own two ends are rank 0 and rank 15; a table that goes past 15 is read at 15.
        let at = |rank: u32| ranked.iter().find(|(found, _)| *found == rank);
        let ends = match (at(0), at(15)) {
            (Some(low), Some(high)) => (Some(low), Some(high)),
            _ => (ranked.first(), ranked.last()),
        };
        let (Some((_, low)), Some((_, high)), Some(name)) =
            (ends.0, ends.1, row.get("name").and_then(Value::as_str))
        else {
            continue;
        };
        for (index, (slot_low, slot_high, bit)) in slots.iter().enumerate() {
            let used = record.skill_arguments & bit != 0 || slot_low == slot_high;
            if means[index].is_none() && used && (slot_low, slot_high) == (low, high) {
                means[index] = Some(name.to_owned());
                break;
            }
        }
    }

    // An amount no row names is looked for in the description: its range as the wiki writes one
    // ("20...65"), or its one number when it does not grow. The sentence is kept only when exactly
    // one sentence states it, and it is kept as a sentence, not as a label.
    let text = page
        .get("concise description")
        .and_then(Value::as_str)
        .or_else(|| page.get("description").and_then(Value::as_str))
        .unwrap_or("");
    let mut sentences: [Option<String>; 3] = [None, None, None];
    for (index, (slot_low, slot_high, _)) in slots.iter().enumerate() {
        if means[index].is_some() || (*slot_low == 0 && *slot_high == 0) {
            continue;
        }
        if index == 2 && (*slot_low >= 0x10000 || *slot_high >= 0x10000) {
            continue;
        }
        let wanted = if slot_low == slot_high {
            slot_low.to_string()
        } else {
            format!("{slot_low}...{slot_high}")
        };
        let holding: Vec<&str> = split_sentences(text)
            .into_iter()
            .filter(|sentence| states_number(sentence, &wanted))
            .collect();
        if let [only] = holding.as_slice() {
            sentences[index] = Some((*only).to_owned());
        }
    }

    let [scale, bonus, duration] = means;
    effect.scale_means = scale;
    effect.bonus_scale_means = bonus;
    effect.duration_means = duration;
    let [scale, bonus, duration] = sentences;
    effect.scale_sentence = scale;
    effect.bonus_scale_sentence = bonus;
    effect.duration_sentence = duration;
    effect
}

/// A description cut into its sentences, at each full stop that is not inside a number or a range.
fn split_sentences(text: &str) -> Vec<&str> {
    let bytes = text.as_bytes();
    let mut sentences = Vec::new();
    let mut start = 0;
    for (index, byte) in bytes.iter().enumerate() {
        let ends = *byte == b'.'
            && bytes.get(index + 1).is_none_or(|next| *next == b' ')
            && bytes.get(index.wrapping_sub(1)).is_none_or(|before| *before != b'.');
        if ends {
            let sentence = text[start..=index].trim();
            if !sentence.is_empty() {
                sentences.push(sentence);
            }
            start = index + 1;
        }
    }
    let rest = text[start..].trim();
    if !rest.is_empty() {
        sentences.push(rest);
    }
    sentences
}

/// Whether a sentence states this number or range as a whole: not as part of a longer number.
fn states_number(sentence: &str, wanted: &str) -> bool {
    let bytes = sentence.as_bytes();
    sentence.match_indices(wanted).any(|(at, _)| {
        let before = at.checked_sub(1).and_then(|index| bytes.get(index));
        let after = bytes.get(at + wanted.len());
        let digit_or_dot = |byte: Option<&u8>| byte.is_some_and(|b| b.is_ascii_digit() || *b == b'.');
        !digit_or_dot(before) && !after.is_some_and(|b| b.is_ascii_digit())
    })
}

/// What the wiki states about a skill, for the file's `wiki` section: everything the page's record
/// holds that is not empty. Nothing is chosen and nothing is left out.
fn wiki_section(page: &Value) -> Map<String, Value> {
    let mut section = Map::new();
    for (field, value) in page.as_object().into_iter().flatten() {
        let empty = value.is_null()
            || value.as_str().is_some_and(str::is_empty)
            || value.as_array().is_some_and(Vec::is_empty)
            || value.as_object().is_some_and(Map::is_empty);
        if !empty {
            section.insert(field.clone(), value.clone());
        }
    }
    section
}

/// Where the wiki and the client's record state different numbers for one skill.
fn disagreements(id: u32, name: &str, page: &Value, record: &SkillRecord) -> Vec<String> {
    let mut found = Vec::new();
    let number = |key: &str| page.get(key).and_then(Value::as_f64);
    let mut compare = |what: &str, wiki: Option<f64>, client: f64| {
        if let Some(wiki) = wiki
            && (wiki - client).abs() > 0.001
        {
            found.push(format!("{id} {name}: {what} is {wiki} on the wiki and {client} in the client"));
        }
    };
    compare("energy", number("energy"), f64::from(record.energy()));
    compare("activation", number("activation"), f64::from(record.activation));
    compare("recharge", number("recharge"), f64::from(record.recharge));
    // The wiki counts adrenaline in strikes and the client in units of 25 a strike.
    compare("adrenaline", number("adrenaline"), (f64::from(record.adrenaline) / 25.0).ceil());
    compare("sacrifice", number("sacrifice"), f64::from(record.health_cost));
    found
}

fn run() -> Result<usize, String> {
    let arguments = arguments()?;
    let image = std::fs::read(&arguments.exe).map_err(|e| format!("{}: {e}", arguments.exe.display()))?;
    let table = SkillTable::read(&image).map_err(|e| e.to_string())?;
    println!(
        "{}: {} skill records at file offset {:#x}",
        arguments.exe.display(),
        table.records.len(),
        table.location.file_offset
    );

    let names = match &arguments.names {
        Some(path) => read_names(path)?,
        None => BTreeMap::new(),
    };
    let (usages, unread) = match &arguments.heroai {
        Some(folder) => read_heroai(folder, &names)?,
        None => (BTreeMap::new(), Vec::new()),
    };
    let (mut wiki, without_id, pages) = match &arguments.wiki {
        Some(folder) => read_wiki(folder)?,
        None => (BTreeMap::new(), Vec::new(), 0),
    };
    // A wiki record that states no id is given to the skill of the same name that has no page of
    // its own, when exactly one such skill exists.
    let mut unpaged: BTreeMap<String, Vec<u32>> = BTreeMap::new();
    for (id, name) in names.iter().filter(|(id, _)| !wiki.contains_key(*id)) {
        unpaged.entry(bare(name)).or_default().push(*id);
    }
    let mut homeless: Vec<String> = Vec::new();
    let mut placed_by_name = 0usize;
    for record in without_id {
        let name = record.get("name").and_then(Value::as_str).unwrap_or("").to_owned();
        match unpaged.get(&bare(&name)).map(Vec::as_slice) {
            Some([id]) if !wiki.contains_key(id) => {
                wiki.insert(*id, record);
                placed_by_name += 1;
            }
            _ => homeless.push(name),
        }
    }
    println!(
        "names: {}; HeroAI records: {}; wiki pages read: {pages}; skills with a wiki record: {} ({placed_by_name} placed by name); wiki records with no skill to go to: {}",
        names.len(),
        usages.len(),
        wiki.len(),
        homeless.len()
    );
    for line in &unread {
        println!("not read from HeroAI: {line}");
    }

    let scrape = match &arguments.scrape {
        Some(folder) => {
            let read = scrape::Scrape::read(folder)?;
            println!("scrape of the whole wiki: {} pages carry a skill id on their image", read.pages_with_an_id());
            Some(read)
        }
        None => None,
    };
    let (mut from_scrape, mut not_found) = (0usize, Vec::<String>::new());

    let (mut written, mut with_usage, mut with_wiki) = (0usize, 0usize, 0usize);
    let (mut scale_named, mut bonus_named, mut duration_named) = (0usize, 0usize, 0usize);
    let (mut sentences, mut differing) = (0usize, 0usize);
    let mut differences: Vec<String> = Vec::new();
    let mut usage_without_row = usages.keys().filter(|id| **id as usize >= table.records.len()).count();
    for record in &table.records {
        let id = record.skill_id;
        let page = wiki.get(&id);
        let name = names
            .get(&id)
            .cloned()
            .or_else(|| {
                page.and_then(|page| page.get("name").and_then(Value::as_str))
                    .map(|name| name.replace(' ', "_"))
            })
            .unwrap_or_else(|| format!("Skill_{id}"));
        let effect = page.map(|page| effect_from_wiki(page, record)).unwrap_or_default();
        let text = Text {
            description: page
                .and_then(|page| page.get("description").and_then(Value::as_str))
                .map(str::to_owned),
            concise: page
                .and_then(|page| page.get("concise description").and_then(Value::as_str))
                .map(str::to_owned),
        };
        let usage = usages.get(&id).cloned();
        with_usage += usize::from(usage.is_some());
        with_wiki += usize::from(page.is_some());
        scale_named += usize::from(effect.scale_means.is_some());
        bonus_named += usize::from(effect.bonus_scale_means.is_some());
        duration_named += usize::from(effect.duration_means.is_some());

        let playable = record.skill_equip_type == 1 && record.special & flags::PVP_ONLY == 0;
        let profession = PROFESSIONS
            .get(record.profession as usize)
            .map(|name| (*name).to_owned())
            .unwrap_or_else(|| format!("profession_{}", record.profession));
        let folder = arguments
            .out
            .join(if playable { "playable" } else { "other" })
            .join(profession)
            .join(folder_name(id, &name));
        if let Some(page) = page {
            let found = disagreements(id, &name, page, record);
            differing += usize::from(!found.is_empty());
            differences.extend(found);
        }
        sentences += usize::from(
            effect.scale_sentence.is_some()
                || effect.bonus_scale_sentence.is_some()
                || effect.duration_sentence.is_some(),
        );
        let mut wiki = page.map(wiki_section).unwrap_or_default();
        // A skill the wiki's skill pages in source form do not reach is looked for in the scrape of
        // the whole wiki, by its id and then by its name, and its page is kept whole as text.
        if page.is_none()
            && let Some(scrape) = &scrape
        {
            match scrape.find(id, &name) {
                Some((file, how)) => {
                    wiki.insert("rendered page".to_owned(), scrape.page(&file)?);
                    wiki.insert("found by".to_owned(), json!(how));
                    from_scrape += 1;
                }
                None => not_found.push(format!("{id} {name} (icon {})", record.icon_file_id)),
            }
        }
        // A skill's categories and what it does are written by `kryta-skill-categorise` and
        // `kryta-skill-does`, not from these sources, so a skill written again keeps the ones its
        // file already has.
        let file = folder.join(SKILL_FILE);
        let old = std::fs::read_to_string(&file).ok().and_then(|text| Skill::from_json(&text).ok());
        let (categories, does) = old.map(|old| (old.categories, old.does)).unwrap_or_default();
        let skill = Skill { id, name, client: *record, effect, usage, categories, does, text, wiki };
        let body = skill.to_json().map_err(|e| format!("skill {id}: {e}"))?;
        std::fs::create_dir_all(&folder).map_err(|e| format!("{}: {e}", folder.display()))?;
        std::fs::write(&file, body).map_err(|e| format!("{}: {e}", file.display()))?;
        written += 1;
    }
    usage_without_row += unread.len();
    println!("wrote {written} skills under {}", arguments.out.display());
    println!("with HeroAI's record: {with_usage}; with a wiki page: {with_wiki}; with a page from the scrape of the whole wiki: {from_scrape}; with no page found: {}", not_found.len());
    println!(
        "amounts the wiki names: scale {scale_named}, bonus scale {bonus_named}, duration {duration_named}"
    );
    println!("HeroAI lines or records that found no home: {usage_without_row}");
    println!("skills with an amount found only in a sentence of the description: {sentences}");
    println!(
        "skills where the wiki and the client state different numbers: {differing} ({} differences)",
        differences.len()
    );
    if let Some(path) = &arguments.report {
        differences.push(String::new());
        differences.push(format!("wiki records with no skill to go to: {}", homeless.len()));
        differences.extend(homeless.iter().map(|name| format!("  {name}")));
        differences.push(String::new());
        differences.push(format!("skills whose page was not found by this tool: {}", not_found.len()));
        differences.extend(not_found.iter().map(|line| format!("  {line}")));
        std::fs::write(path, differences.join("\n") + "\n").map_err(|e| format!("{}: {e}", path.display()))?;
        println!("the differences are listed in {}", path.display());
    } else {
        for line in differences.iter().take(20) {
            println!("  {line}");
        }
    }
    Ok(written)
}

fn main() {
    match run() {
        Ok(written) if written > 0 => {}
        Ok(_) => {
            eprintln!("kryta-skill-seed: nothing was written");
            std::process::exit(1);
        }
        Err(reason) => {
            eprintln!("kryta-skill-seed: {reason}");
            std::process::exit(1);
        }
    }
}

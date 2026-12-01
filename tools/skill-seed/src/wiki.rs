//! Reads the saved Guild Wars Wiki skill pages, whole.
//!
//! The pages are the raw answers of the wiki's own query interface, saved as
//! `research/wiki-skills/batch-*.json` (`docs/port/28-skill-system.md`, "The wiki data"). This reads
//! them directly and leaves nothing of a page out (owner, 2026-12-01: "do not ignore data from the
//! wiki"):
//!
//! - every field of the skill form, whatever its name, in `fields`;
//! - every number table, whether the page writes it with one of the progression templates or as a
//!   table by hand, with every rank column, in `progression`;
//! - every section of the page - notes, anomalies, hero usage, acquisition, related skills, trivia
//!   and any other - in `sections`;
//! - older forms of the skill kept on the page, in `older forms`;
//! - the page's own text exactly as the wiki holds it, in `source`, and the text of its "Skill
//!   history" page in `history source`, so that what this reader does not understand is still there.
//!
//! The reading of the skill form follows the reader it replaces (`tools/parse-wiki-skills.py`, the
//! session of 2026-11-30), which read the form and four of the progression templates and nothing
//! else.

use std::collections::BTreeMap;
use std::path::Path;

use serde_json::{json, Map, Value};

/// Misspelt field names found on the wiki, with the name that was meant.
const FIELD_FIXES: [(&str, &str); 10] = [
    ("casues2", "causes2"),
    ("cause1", "causes1"),
    ("remvoes1", "removes1"),
    ("remove1", "removes1"),
    ("targert", "target"),
    ("reqyires2", "requires2"),
    ("reacharge", "recharge"),
    ("requires", "requires1"),
    ("check-health", "checks-health"),
    ("concise", "concise description"),
];

const LIST_FIELDS: [&str; 7] = ["causes", "removes", "requires", "prevents", "special", "aoe", "campaign"];
const NUMBER_FIELDS: [&str; 7] = ["energy", "activation", "recharge", "adrenaline", "sacrifice", "upkeep", "overcast"];

/// One use of a template: where it starts and ends in the text, its name in lower case, its body.
struct Template {
    start: usize,
    end: usize,
    name: String,
    body: String,
}

/// Every template in the text whose name starts with `prefix`, nested ones included.
fn templates(text: &str, prefix: &str) -> Vec<Template> {
    let bytes = text.as_bytes();
    let mut found = Vec::new();
    let mut at = 0;
    while let Some(offset) = text[at..].find("{{") {
        let start = at + offset;
        let name_start = start + 2;
        let name_end = text[name_start..]
            .find(['|', '}', '\n'])
            .map_or(text.len(), |end| name_start + end);
        let name = text[name_start..name_end].trim().to_lowercase();
        at = name_start;
        if !name.starts_with(prefix) {
            continue;
        }
        let mut depth = 2usize;
        let mut position = name_start;
        while position < bytes.len() && depth > 0 {
            if text[position..].starts_with("{{") {
                depth += 2;
                position += 2;
            } else if text[position..].starts_with("}}") {
                depth -= 2;
                position += 2;
            } else {
                position += text[position..].chars().next().map_or(1, char::len_utf8);
            }
        }
        let body_end = position.saturating_sub(2).max(name_end);
        found.push(Template { start, end: position, name, body: text[name_end..body_end].to_owned() });
    }
    found
}

/// A template's body split on its top-level bars into `name = value` pairs, names in lower case.
fn split_fields(body: &str) -> Vec<(String, String)> {
    let mut parts = Vec::new();
    let mut current = String::new();
    let mut depth = 0i32;
    let mut rest = body;
    while let Some(first) = rest.chars().next() {
        if rest.starts_with("{{") || rest.starts_with("[[") {
            depth += 1;
            current.push_str(&rest[..2]);
            rest = &rest[2..];
        } else if rest.starts_with("}}") || rest.starts_with("]]") {
            depth -= 1;
            current.push_str(&rest[..2]);
            rest = &rest[2..];
        } else if first == '|' && depth == 0 {
            parts.push(std::mem::take(&mut current));
            rest = &rest[1..];
        } else {
            current.push(first);
            rest = &rest[first.len_utf8()..];
        }
    }
    parts.push(current);
    parts
        .iter()
        .filter_map(|part| part.split_once('='))
        .map(|(name, value)| (name.trim().to_lowercase(), value.trim().to_owned()))
        .collect()
}

fn strip_comments(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(start) = rest.find("<!--") {
        out.push_str(&rest[..start]);
        match rest[start..].find("-->") {
            Some(end) => rest = &rest[start + end + 3..],
            None => return out,
        }
    }
    out.push_str(rest);
    out
}

/// What one innermost template reads as: a scaling number `{{gr|a|b}}` is `a...b`, a fraction is
/// itself, greyed text is its text, and any other template is nothing.
fn template_words(inner: &str) -> String {
    let mut parts = inner.split('|').map(str::trim);
    let name = parts.next().unwrap_or("").to_lowercase();
    let arguments: Vec<&str> = parts.collect();
    match name.as_str() {
        "gr" | "gr2" => match arguments.as_slice() {
            [] => String::new(),
            [only] => (*only).to_owned(),
            [low, high, ..] => format!("{low}...{high}"),
        },
        "1/4" | "1/2" | "3/4" | "3/2" => name,
        "gray" => arguments.first().map_or(String::new(), |text| (*text).to_owned()),
        _ => String::new(),
    }
}

/// The words of a piece of wiki text, with its markup removed.
pub fn plain(text: &str) -> String {
    let mut text = strip_comments(text);
    // Templates, innermost first.
    while let Some(end) = text.find("}}") {
        let Some(start) = text[..end].rfind("{{") else { break };
        let words = template_words(&text[start + 2..end]);
        text.replace_range(start..end + 2, &words);
    }
    // Links: the label when there is one, else the target.
    while let Some(end) = text.find("]]") {
        let Some(start) = text[..end].rfind("[[") else { break };
        let inner = &text[start + 2..end];
        let label = inner.rsplit('|').next().unwrap_or(inner).to_owned();
        text.replace_range(start..end + 2, &label);
    }
    // Tags.
    while let Some(start) = text.find('<') {
        match text[start..].find('>') {
            Some(end) => text.replace_range(start..start + end + 1, ""),
            None => break,
        }
    }
    let text = text.replace("'''", "").replace("''", "");
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// A cost or a time: a number where the wiki gives one, else its words.
fn number(value: &str) -> Value {
    let cleaned = strip_comments(value);
    let cleaned = cleaned.trim();
    let fraction = cleaned.strip_prefix("{{").and_then(|rest| rest.strip_suffix("}}")).map(str::trim);
    match fraction {
        Some("1/4") => return json!(0.25),
        Some("1/2") => return json!(0.5),
        Some("3/4") => return json!(0.75),
        Some("3/2") => return json!(1.5),
        _ => {}
    }
    let words = plain(cleaned);
    if words.is_empty() {
        Value::Null
    } else if let Ok(whole) = words.parse::<i64>() {
        json!(whole)
    } else if let Ok(decimal) = words.parse::<f64>() {
        json!(decimal)
    } else {
        json!(words)
    }
}

/// `stem`, `stem1`, `stem2` ... as a list of their words, in number order.
fn numbered(fields: &BTreeMap<String, String>, stem: &str) -> Vec<String> {
    let mut keyed: Vec<(u32, String)> = fields
        .iter()
        .filter_map(|(key, value)| {
            let tail = key.strip_prefix(stem)?;
            let order = if tail.is_empty() { 0 } else { tail.parse().ok()? };
            Some((order, plain(value)))
        })
        .filter(|(_, words)| !words.is_empty())
        .collect();
    keyed.sort();
    keyed.into_iter().map(|(_, words)| words).collect()
}

/// One progression template as a table: its rows, each with every rank it states.
fn progression_template(template: &Template) -> Value {
    let mut rows: BTreeMap<String, (String, Map<String, Value>)> = BTreeMap::new();
    let mut table = Map::new();
    table.insert("template".to_owned(), json!(template.name));
    for (key, value) in split_fields(&template.body) {
        let words = plain(&value);
        if let Some(row) = key.strip_suffix(" name").filter(|row| row.starts_with("var")) {
            rows.entry(row.to_owned()).or_default().0 = words;
        } else if let Some((row, rank)) = key.split_once(" at").filter(|(row, _)| row.starts_with("var")) {
            rows.entry(row.to_owned()).or_default().1.insert(rank.to_owned(), json!(words));
        } else if key.starts_with("varx") {
            rows.entry(key).or_default().1.insert("raw".to_owned(), json!(words));
        } else if !words.is_empty() {
            table.insert(key, json!(words));
        }
    }
    let rows: Vec<Value> = rows
        .into_iter()
        .map(|(key, (name, values))| json!({ "name": name, "values": values, "key": key }))
        .collect();
    table.insert("rows".to_owned(), Value::Array(rows));
    Value::Object(table)
}

/// The cells of one table line: `| a || b || c`.
fn cells(line: &str) -> Vec<String> {
    line.trim_start_matches(['|', '!']).split("||").map(plain).collect()
}

/// Every number table a page writes by hand: a wiki table whose heading is "Progression". The first
/// row names what the ranks are of and lists them; each row after it is a name and its values.
fn progression_tables(text: &str) -> Vec<Value> {
    let mut tables = Vec::new();
    let mut rest = text;
    while let Some(start) = rest.find("{|") {
        let end = rest[start..].find("|}").map_or(rest.len(), |end| start + end);
        let block = &rest[start..end];
        rest = &rest[end..];
        if !block.contains("'''Progression'''") {
            if rest.len() < 2 {
                break;
            }
            rest = &rest[2..];
            continue;
        }
        let mut ranks: Vec<String> = Vec::new();
        let mut scaled_on = String::new();
        let mut rows = Vec::new();
        let mut heading: Option<String> = None;
        for line in block.lines().map(str::trim) {
            if let Some(name) = line.strip_prefix('!') {
                heading = Some(plain(name));
            } else if line.starts_with('|') && !line.starts_with("|-") && !line.contains("Progression") {
                let Some(name) = heading.take() else { continue };
                let values = cells(line);
                if ranks.is_empty() {
                    scaled_on = name;
                    ranks = values;
                } else {
                    let by_rank: Map<String, Value> =
                        ranks.iter().cloned().zip(values.into_iter().map(Value::String)).collect();
                    rows.push(json!({ "name": name, "values": by_rank, "key": "table" }));
                }
            }
        }
        tables.push(json!({ "template": "table written by hand", "scaled on": scaled_on, "rows": rows }));
        if rest.len() < 2 {
            break;
        }
        rest = &rest[2..];
    }
    tables
}

/// The page cut at its headings: each heading with the lines under it, markup removed.
fn sections(text: &str) -> Map<String, Value> {
    let mut found = Map::new();
    let mut heading: Option<String> = None;
    let mut lines: Vec<String> = Vec::new();
    let mut close = |heading: &mut Option<String>, lines: &mut Vec<String>| {
        if let Some(name) = heading.take() {
            let mut key = name.clone();
            let mut again = 2;
            while found.contains_key(&key) {
                key = format!("{name} ({again})");
                again += 1;
            }
            found.insert(key, json!(std::mem::take(lines)));
        }
        lines.clear();
    };
    for line in strip_comments(text).lines() {
        let trimmed = line.trim();
        let is_heading = trimmed.starts_with("==") && trimmed.ends_with("==") && trimmed.len() > 4;
        if is_heading {
            close(&mut heading, &mut lines);
            heading = Some(plain(trimmed.trim_matches('=')));
        } else if heading.is_some() {
            let words = plain(trimmed);
            if !words.is_empty() {
                lines.push(words);
            }
        }
    }
    close(&mut heading, &mut lines);
    found
}

/// Every field of one skill form, by its name with misspellings put right, as the wiki wrote it.
fn form_fields(template: &Template) -> BTreeMap<String, String> {
    let mut fields = BTreeMap::new();
    for (key, value) in split_fields(&template.body) {
        let key = FIELD_FIXES
            .iter()
            .find(|(wrong, _)| *wrong == key)
            .map_or(key.clone(), |(_, right)| (*right).to_owned());
        fields.insert(key, value);
    }
    fields
}

fn words_of(fields: &BTreeMap<String, String>) -> Map<String, Value> {
    fields
        .iter()
        .map(|(key, value)| (key.clone(), json!(plain(value))))
        .filter(|(_, words)| words.as_str().is_some_and(|words| !words.is_empty()))
        .collect()
}

/// The scaling numbers of a description, in order, with their arguments.
fn scalings(text: &str) -> Vec<Value> {
    let text = strip_comments(text);
    ["gr", "gr2"]
        .iter()
        .flat_map(|name| templates(&text, name))
        .filter(|template| template.name == "gr" || template.name == "gr2")
        .map(|template| {
            let arguments: Vec<&str> = template.body.split('|').skip(1).map(str::trim).collect();
            (template.start, json!({ "template": template.name, "arguments": arguments }))
        })
        .collect::<BTreeMap<usize, Value>>()
        .into_values()
        .collect()
}

/// Every skill a page states, each as one object, with everything the page holds.
fn page_records(title: &str, text: &str, history: Option<&str>) -> Vec<Value> {
    let forms = templates(text, "skill infobox");
    let progressions = templates(text, "skill progression");
    let lowered = text.to_lowercase();
    let page_status = if lowered.contains("{{unimplemented content") {
        "unimplemented"
    } else if lowered.contains("{{historical content") {
        "historical"
    } else {
        "current"
    };
    let fields: Vec<BTreeMap<String, String>> = forms.iter().map(form_fields).collect();
    let marked_old: Vec<bool> = fields
        .iter()
        .map(|fields| fields.get("categorize").is_some_and(|value| plain(value).eq_ignore_ascii_case("n")))
        .collect();
    let only_old = !forms.is_empty() && marked_old.iter().all(|old| *old);
    let is_kept = |index: usize| !marked_old[index] || (only_old && index == 0);
    let older: Vec<Value> = (0..forms.len())
        .filter(|index| !is_kept(*index))
        .map(|index| Value::Object(words_of(&fields[index])))
        .collect();
    let page_sections = sections(text);
    let by_hand = progression_tables(text);

    let mut records = Vec::new();
    for index in (0..forms.len()).filter(|index| is_kept(*index)) {
        let form = &fields[index];
        let next_start = forms.get(index + 1).map_or(text.len(), |next| next.start);
        let mut tables: Vec<Value> = progressions
            .iter()
            .filter(|table| forms[index].end <= table.start && table.start < next_start)
            .map(progression_template)
            .collect();
        tables.extend(by_hand.iter().cloned());

        let id_text = form.get("id").map(|text| strip_comments(text)).unwrap_or_default();
        let ids: Vec<u32> = id_text
            .split(|c: char| !c.is_ascii_digit())
            .filter_map(|digits| digits.parse().ok())
            .collect();
        let word = |key: &str| form.get(key).map(|value| plain(value)).filter(|words| !words.is_empty());
        let status = if marked_old[index] && page_status == "current" { "unmarked" } else { page_status };

        let mut record = Map::new();
        record.insert("page".to_owned(), json!(title));
        record.insert("status".to_owned(), json!(status));
        record.insert("ids".to_owned(), json!(ids));
        record.insert("name".to_owned(), json!(word("name").unwrap_or_else(|| title.to_owned())));
        for key in ["profession", "attribute", "type", "target", "range"] {
            record.insert(key.to_owned(), json!(word(key)));
        }
        for key in NUMBER_FIELDS {
            record.insert(key.to_owned(), form.get(key).map_or(Value::Null, |value| number(value)));
        }
        for key in LIST_FIELDS {
            record.insert(key.to_owned(), json!(numbered(form, key)));
        }
        let description = form.get("description").cloned().unwrap_or_default();
        record.insert("description".to_owned(), json!(plain(&description)));
        record.insert(
            "concise description".to_owned(),
            json!(form.get("concise description").map(|value| plain(value)).unwrap_or_default()),
        );
        record.insert("scalings".to_owned(), json!(scalings(&description)));
        record.insert("progression".to_owned(), json!(tables));
        record.insert("fields".to_owned(), Value::Object(words_of(form)));
        record.insert("sections".to_owned(), Value::Object(page_sections.clone()));
        record.insert("older forms".to_owned(), json!(older));
        record.insert("source".to_owned(), json!(text));
        record.insert("history source".to_owned(), json!(history));
        records.push(Value::Object(record));
    }
    records
}

/// Every skill of every saved page, and how many pages were read.
pub fn read(folder: &Path) -> Result<(Vec<Value>, usize), String> {
    let mut files: Vec<_> = std::fs::read_dir(folder)
        .map_err(|e| format!("{}: {e}", folder.display()))?
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|path| {
            path.file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.starts_with("batch-") && name.ends_with(".json"))
        })
        .collect();
    files.sort();
    let mut pages: BTreeMap<String, String> = BTreeMap::new();
    for file in &files {
        let text = std::fs::read_to_string(file).map_err(|e| format!("{}: {e}", file.display()))?;
        let answer: Value = serde_json::from_str(&text).map_err(|e| format!("{}: {e}", file.display()))?;
        let listed = answer
            .get("query")
            .and_then(|query| query.get("pages"))
            .and_then(Value::as_array)
            .ok_or_else(|| format!("{}: no list of pages", file.display()))?;
        for page in listed {
            let title = page.get("title").and_then(Value::as_str);
            let content = page
                .get("revisions")
                .and_then(|revisions| revisions.get(0))
                .and_then(|revision| revision.get("slots"))
                .and_then(|slots| slots.get("main"))
                .and_then(|main| main.get("content"))
                .and_then(Value::as_str);
            if let (Some(title), Some(content)) = (title, content) {
                pages.insert(title.to_owned(), content.to_owned());
            }
        }
    }
    let mut records = Vec::new();
    for (title, text) in pages.iter().filter(|(title, _)| !title.ends_with("/Skill history")) {
        let history = pages.get(&format!("{title}/Skill history")).map(String::as_str);
        records.extend(page_records(title, text, history));
    }
    Ok((records, pages.len()))
}

#[cfg(test)]
mod tests {
    use super::*;

    const PAGE: &str = "__NOTOC__\n{{Skill infobox\n| id = 1335\n| name = Wastrel's Demise\n| type = Hex Spell\n| energy = 5\n| activation = {{1/4}}\n| recharge = 4\n| description = [[Hex Spell]]. Foes take {{gr|1|10}} [[damage]].\n| aoe = adjacent\n| odd field = kept\n}}\n\n{| style=\"x\"\n|- style=\"y\"\n| colspan=\"23\" |'''Progression'''\n|- colspan=\"23\"\n![[Domination Magic]]\n|'''0'''||1||'''15'''\n|-\n! [[Damage]]\n|'''1'''|| 2 || '''10'''\n|-\n! Maximum damage\n|'''15'''|| 30 || '''150'''\n|}\n\n== Notes ==\n* The bonus damage begins ''after'' the first pulse.\n* {{anomaly|Reapplying keeps the bonus.}}\n\n== Hero Usage ==\n* Heroes ''will'' use this on [[caster]]s.\n";

    #[test]
    fn a_page_is_read_whole() {
        let records = page_records("Wastrel's Demise", PAGE, Some("old text"));
        assert_eq!(records.len(), 1);
        let record = &records[0];
        assert_eq!(record["ids"], json!([1335]));
        assert_eq!(record["activation"], json!(0.25));
        assert_eq!(record["description"], json!("Hex Spell. Foes take 1...10 damage."));
        assert_eq!(record["aoe"], json!(["adjacent"]));
        assert_eq!(record["fields"]["odd field"], json!("kept"), "a field with no known name is kept");

        // The table the page writes by hand, with every rank.
        let table = &record["progression"][0];
        assert_eq!(table["scaled on"], json!("Domination Magic"));
        assert_eq!(table["rows"][0]["name"], json!("Damage"));
        assert_eq!(table["rows"][0]["values"], json!({ "0": "1", "1": "2", "15": "10" }));
        assert_eq!(table["rows"][1]["values"]["15"], json!("150"));

        // Every section, and the page itself.
        assert_eq!(record["sections"]["Notes"][0], json!("* The bonus damage begins after the first pulse."));
        assert_eq!(record["sections"]["Hero Usage"][0], json!("* Heroes will use this on casters."));
        assert_eq!(record["source"], json!(PAGE));
        assert_eq!(record["history source"], json!("old text"));
    }

    #[test]
    fn a_progression_template_keeps_every_rank_and_its_own_name() {
        let text = "{{Skill infobox|id=1|name=X}}\n{{Skill progression factored\n| attribute = Fire Magic\n| var1 name = Damage\n| var1 at0 = 5\n| var1 at15 = 50\n| var1 at21 = 68\n}}";
        let records = page_records("X", text, None);
        let table = &records[0]["progression"][0];
        assert_eq!(table["template"], json!("skill progression factored"));
        assert_eq!(table["attribute"], json!("Fire Magic"));
        assert_eq!(table["rows"][0]["values"], json!({ "0": "5", "15": "50", "21": "68" }));
    }

    #[test]
    fn an_older_form_on_the_page_is_kept_beside_the_current_one() {
        let text = "{{Skill infobox|id=7|name=New|energy=5}}\n== Original ==\n{{Skill infobox|id=7|name=Old|energy=10|categorize=n}}";
        let records = page_records("New", text, None);
        assert_eq!(records.len(), 1);
        assert_eq!(records[0]["energy"], json!(5));
        assert_eq!(records[0]["older forms"][0]["energy"], json!("10"));
    }
}

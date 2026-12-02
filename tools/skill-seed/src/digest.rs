//! `kryta-skill-digest`: writes the skills of a flavor as blocks of plain text, a few dozen skills to
//! a block, for a census of what the game's skills do (`docs/port/29-mechanics-inventory.md`).
//!
//! A skill's file holds its whole wiki page, which is too much to read 3,499 times over. A digest
//! holds what says what a skill does and when: its record's type, target, costs, timings and
//! amounts; HeroAI's record; and from its wiki page the type, target, range, both descriptions, the
//! number table's rows, the causes, removes, requires, prevents, special and area lists, every other
//! field of its form, and every section but "Acquisition" and "Related skills", which say where a
//! skill is bought and what it resembles. Nothing is taken out of the skill files.
//!
//! ```text
//! cargo run -p kryta-skill-seed --bin kryta-skill-digest -- \
//!   config\flavors\Vanilla\World\skills research\skill-census\blocks 40
//! ```
//!
//! It writes `block-NNN.md` for the skills that have a wiki record, `no-wiki.md` for the ones that
//! have none, and `index.txt` naming each block with the ids it holds.

use std::fmt::Write as _;
use std::path::Path;

use game::skills::factory::{cast_kind, CastKind};
use game::skills::{Catalog, Skill};
use serde_json::Value;

/// The sections of a wiki page a digest leaves out.
const LEFT_OUT: [&str; 3] = ["Acquisition", "Related skills", "Related articles"];

/// The wiki fields a digest writes on lines of their own, so they are not repeated under "other".
const SHOWN: [&str; 8] =
    ["name", "id", "description", "concise description", "type", "target", "range", "image"];

fn words(value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),
        Value::Array(items) => items.iter().map(words).collect::<Vec<_>>().join("; "),
        Value::Null => String::new(),
        other => other.to_string(),
    }
}

fn digest(skill: &Skill) -> String {
    let record = &skill.client;
    let mut out = String::new();
    let _ = writeln!(out, "### {} {}", skill.id, skill.name.replace('_', " "));
    let kind = match cast_kind(record) {
        CastKind::Instant => "instant",
        CastKind::Attack => "attack",
        CastKind::Activated => "activated",
    };
    let _ = writeln!(
        out,
        "- client record: type {} ({kind}), target code {}, profession {}, attribute {}, energy {}, adrenaline {} units, sacrifice {}%, activation {}s, aftercast {}s, recharge {}s, area radius {}, flags {:#x}, chain step {}, must follow {:#x}, weapon mask {:#x}",
        record.skill_type,
        record.target,
        record.profession,
        record.attribute,
        record.energy(),
        record.adrenaline,
        record.health_cost,
        record.activation,
        record.aftercast,
        record.recharge,
        record.aoe_range,
        record.special,
        record.combo,
        record.combo_req,
        record.weapon_req,
    );
    let _ = writeln!(
        out,
        "- client amounts (rank 0 / rank 15; used-bits {}): scale {}/{}, bonus scale {}/{}, duration {}/{}",
        record.skill_arguments,
        record.scale0,
        record.scale15,
        record.bonus_scale0,
        record.bonus_scale15,
        record.duration0,
        record.duration15,
    );
    if let Some(usage) = &skill.usage {
        let stated: Vec<String> = usage
            .stated_conditions
            .iter()
            .map(|(name, value)| format!("{name}={value}"))
            .collect();
        let _ = writeln!(
            out,
            "- HeroAI: {} / {} / {}{}",
            usage.skill_type.name(),
            usage.target_allegiance.name(),
            usage.nature.name(),
            if stated.is_empty() { String::new() } else { format!(" / {}", stated.join(", ")) }
        );
    }
    let wiki = &skill.wiki;
    for (label, key) in [("wiki type", "type"), ("wiki target", "target"), ("wiki range", "range")] {
        if let Some(value) = wiki.get(key) {
            let _ = writeln!(out, "- {label}: {}", words(value));
        }
    }
    if let Some(text) = &skill.text.description {
        let _ = writeln!(out, "- description: {text}");
    }
    if let Some(text) = &skill.text.concise {
        let _ = writeln!(out, "- concise: {text}");
    }
    for table in wiki.get("progression").and_then(Value::as_array).into_iter().flatten() {
        for row in table.get("rows").and_then(Value::as_array).into_iter().flatten() {
            let values = row.get("values").and_then(Value::as_object);
            let at = |rank: &str| values.and_then(|v| v.get(rank)).map(words).unwrap_or_default();
            let _ = writeln!(
                out,
                "- number table: {} = {} at rank 0, {} at rank 15",
                row.get("name").map(words).unwrap_or_default(),
                at("0"),
                at("15"),
            );
        }
    }
    for key in ["causes", "removes", "requires", "prevents", "special", "aoe"] {
        if let Some(value) = wiki.get(key) {
            let _ = writeln!(out, "- {key}: {}", words(value));
        }
    }
    let listed = ["causes", "removes", "requires", "prevents", "special", "aoe", "campaign"];
    for (field, value) in wiki.get("fields").and_then(Value::as_object).into_iter().flatten() {
        let numbered = listed.iter().any(|stem| field.trim_end_matches(char::is_numeric) == *stem);
        if !SHOWN.contains(&field.as_str()) && !numbered {
            let _ = writeln!(out, "- field {field}: {}", words(value));
        }
    }
    for (title, lines) in wiki.get("sections").and_then(Value::as_object).into_iter().flatten() {
        if LEFT_OUT.iter().any(|left| title.starts_with(left)) {
            continue;
        }
        let _ = writeln!(out, "- section \"{title}\":");
        for line in lines.as_array().into_iter().flatten() {
            let _ = writeln!(out, "  {}", words(line));
        }
    }
    // A page found in the scrape of the whole wiki is kept as text: its infobox, its text before the
    // first heading, and its sections.
    if let Some(page) = wiki.get("rendered page") {
        let _ = writeln!(
            out,
            "- wiki page (rendered): {}, found by {}",
            page.get("page file").map(words).unwrap_or_default(),
            wiki.get("found by").map(words).unwrap_or_default()
        );
        for (label, key) in [("infobox", "infobox"), ("text", "text")] {
            let lines = page.get(key).and_then(Value::as_array);
            if lines.is_some_and(|lines| !lines.is_empty()) {
                let _ = writeln!(out, "- page {label}:");
                for line in lines.into_iter().flatten() {
                    let _ = writeln!(out, "  {}", words(line));
                }
            }
        }
        for (title, lines) in page.get("sections").and_then(Value::as_object).into_iter().flatten() {
            if LEFT_OUT.iter().any(|left| title.starts_with(left)) {
                continue;
            }
            let _ = writeln!(out, "- page section \"{title}\":");
            for line in lines.as_array().into_iter().flatten() {
                let _ = writeln!(out, "  {}", words(line));
            }
        }
    }
    out.push('\n');
    out
}

fn run() -> Result<(), String> {
    let mut arguments = std::env::args().skip(1);
    let usage = "usage: kryta-skill-digest <skills folder> <output folder> <skills to a block>";
    let skills = arguments.next().ok_or(usage)?;
    let out = arguments.next().ok_or(usage)?;
    let size: usize = arguments.next().and_then(|n| n.parse().ok()).filter(|n| *n > 0).ok_or(usage)?;
    let catalog = Catalog::load(Path::new(&skills)).map_err(|error| error.to_string())?;
    let out = Path::new(&out);
    std::fs::create_dir_all(out).map_err(|error| format!("{}: {error}", out.display()))?;

    // Skills with the wiki's skill page in source form keep the blocks they had (`block-NNN.md`);
    // skills whose page came from the scrape of the whole wiki go in blocks of their own
    // (`extra-NNN.md`), so the first blocks' numbering does not move.
    let (with_wiki, without): (Vec<&Skill>, Vec<&Skill>) =
        catalog.iter().partition(|skill| !skill.wiki.is_empty());
    let (extra, with_wiki): (Vec<&Skill>, Vec<&Skill>) =
        with_wiki.into_iter().partition(|skill| skill.wiki.contains_key("rendered page"));
    let mut index = String::new();
    for (prefix, skills) in [("block", &with_wiki), ("extra", &extra)] {
        for (number, block) in skills.chunks(size).enumerate() {
            let name = format!("{prefix}-{:03}.md", number + 1);
            let mut text =
                format!("# Skills, {prefix} {} of {}\n\n", number + 1, skills.len().div_ceil(size));
            for skill in block {
                text.push_str(&digest(skill));
            }
            std::fs::write(out.join(&name), ascii(&text)).map_err(|error| format!("{name}: {error}"))?;
            let ids: Vec<String> = block.iter().map(|skill| skill.id.to_string()).collect();
            let _ = writeln!(index, "{name} {}", ids.join(","));
        }
    }
    println!(
        "{} skills whose page came from the scrape of the whole wiki, in {} extra blocks",
        extra.len(),
        extra.len().div_ceil(size)
    );
    let mut text = String::from("# Skills with no wiki record: the client's record only\n\n");
    for skill in &without {
        text.push_str(&digest(skill));
    }
    std::fs::write(out.join("no-wiki.md"), ascii(&text)).map_err(|error| format!("no-wiki.md: {error}"))?;
    std::fs::write(out.join("index.txt"), index).map_err(|error| format!("index.txt: {error}"))?;
    println!(
        "{} skills: {} with a wiki record in {} blocks of up to {size}; {} with none in no-wiki.md",
        catalog.len(),
        with_wiki.len(),
        with_wiki.len().div_ceil(size),
        without.len()
    );
    Ok(())
}

/// The text with every character outside ASCII written as `\u{...}`, so a digest is an ASCII file.
fn ascii(text: &str) -> String {
    text.chars()
        .map(|c| if c.is_ascii() { c.to_string() } else { format!("\\u{{{:x}}}", c as u32) })
        .collect()
}

fn main() {
    if let Err(reason) = run() {
        eprintln!("kryta-skill-digest: {reason}");
        std::process::exit(1);
    }
}

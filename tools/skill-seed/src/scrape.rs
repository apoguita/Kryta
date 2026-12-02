//! Reads pages of the scrape of the whole Guild Wars Wiki, for the skills the wiki's skill pages
//! in source form do not reach.
//!
//! The scrape (`docs/research-sources.md`, "A scrape of the whole Guild Wars Wiki", commit
//! `3991eaee3c83`) holds every page as the HTML a reader sees, one file for each page named by its
//! title. A skill whose page uses another form than the skill form - an environment effect, a
//! bounty, a hunt, a blessing, a form, a disguise - is on it, and so is the one page several rows of
//! the client's table share ("Skale Hunt1" to "Skale Hunt5").
//!
//! A page is found by the skill's id, which a skill page carries as the title of its image
//! (`class="image" title="1296"`), and failing that by the skill's name, with the qualifiers the
//! client's names add and the wiki's titles do not. A page is read whole into text: its infobox row
//! by row, the text before its first heading, and every section, each table row kept as one line
//! with its cells apart. Nothing of the page's content is chosen out.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde_json::{json, Map, Value};

/// Every page of the scrape, by its id and by its name.
pub struct Scrape {
    folder: PathBuf,
    by_id: BTreeMap<u32, Vec<String>>,
    by_name: BTreeMap<String, String>,
    by_name_without_qualifier: BTreeMap<String, String>,
}

/// A name as it is compared: its letters and digits only, in lower case, with `%xx` escapes read.
fn bare(name: &str) -> String {
    let mut decoded = String::new();
    let bytes = name.as_bytes();
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%'
            && index + 2 < bytes.len()
            && let Ok(byte) = u8::from_str_radix(&name[index + 1..index + 3], 16)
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

/// Words the client's names put in front of a skill's name.
const PREFIXES: [&str; 2] = ["UNUSED ", "REMOVE "];

/// The words the client's names add to a skill's name and the wiki's page titles do not, tried
/// in turn.
const QUALIFIERS: [&str; 16] = [
    " Celestial Summoning",
    " Health Trigger",
    " environment effect",
    " monster skill",
    " monster",
    " blessing",
    " skill",
    " PvP",
    " disguise",
    " Costume Brawl disguise",
    " effect",
    " NPC",
    " hard mode",
    " beta version",
    " kurzick",
    " luxon",
];

impl Scrape {
    /// Reads the scrape's folder of pages: the name of every page, and the skill id each page's
    /// image carries.
    pub fn read(folder: &Path) -> Result<Self, String> {
        let mut by_id: BTreeMap<u32, Vec<String>> = BTreeMap::new();
        let mut by_name = BTreeMap::new();
        let mut by_name_without_qualifier = BTreeMap::new();
        let entries = std::fs::read_dir(folder).map_err(|e| format!("{}: {e}", folder.display()))?;
        let mut files: Vec<String> = entries
            .filter_map(|entry| entry.ok()?.file_name().into_string().ok())
            .filter(|name| name.ends_with(".html"))
            .collect();
        files.sort();
        for file in &files {
            let title = file.trim_end_matches(".html");
            by_name.entry(bare(title)).or_insert_with(|| file.clone());
            if let Some((plain, _)) = title.split_once("_(") {
                by_name_without_qualifier.entry(bare(plain)).or_insert_with(|| file.clone());
            }
            let bytes = std::fs::read(folder.join(file)).map_err(|e| format!("{file}: {e}"))?;
            let text = String::from_utf8_lossy(&bytes);
            for id in image_ids(&text) {
                let pages = by_id.entry(id).or_default();
                if !pages.contains(file) {
                    pages.push(file.clone());
                }
            }
        }
        Ok(Self { folder: folder.to_path_buf(), by_id, by_name, by_name_without_qualifier })
    }

    /// How many pages carry a skill id on their image.
    pub fn pages_with_an_id(&self) -> usize {
        self.by_id.len()
    }

    /// The page of a skill, and how it was found: by its id, else by its name.
    pub fn find(&self, id: u32, name: &str) -> Option<(String, &'static str)> {
        if let Some(pages) = self.by_id.get(&id) {
            // A page about the skill itself is named like it; a page that only shows its picture
            // (a list, a quest) is not. Prefer the one named like it, else the only one.
            let wanted = bare(name);
            let named = pages.iter().find(|page| bare(page.trim_end_matches(".html")) == wanted);
            match (named, pages.as_slice()) {
                (Some(page), _) => return Some((page.clone(), "id and name")),
                (None, [only]) => return Some((only.clone(), "id")),
                _ => {}
            }
        }
        if name.starts_with("Skill_") || name.starts_with("Skill ") {
            return None;
        }
        let spoken = name.replace('_', " ");
        let mut tries = vec![spoken.clone()];
        // Words the client's names put in front: an old version kept unused, a row marked for
        // removal.
        for prefix in PREFIXES {
            if let Some(stem) = spoken.strip_prefix(prefix) {
                tries.push(stem.to_owned());
            }
        }
        let stems: Vec<String> = tries.clone();
        for stem in &stems {
            for qualifier in QUALIFIERS {
                if let Some(shorter) = stem.strip_suffix(qualifier) {
                    tries.push(shorter.to_owned());
                }
            }
            // "Urn of Saint Viktor Level 1" is the page "Urn of Saint Viktor".
            if let Some((before, after)) = stem.rsplit_once(" Level ")
                && after.chars().all(|c| c.is_ascii_digit())
            {
                tries.push(before.to_owned());
            }
        }
        let numbered: Vec<String> = tries
            .iter()
            .map(|t| t.trim_end_matches(|c: char| c.is_ascii_digit()).trim_end().to_owned())
            .collect();
        tries.extend(numbered);
        for attempt in &tries {
            let key = bare(attempt);
            if key.is_empty() {
                continue;
            }
            if let Some(page) = self.by_name.get(&key) {
                return Some((page.clone(), "name"));
            }
            if let Some(page) = self.by_name_without_qualifier.get(&key) {
                return Some((page.clone(), "name"));
            }
        }
        // One page can stand for a family of rows the client names one by one: "Henchman Form
        // Pudash" is on the page "Henchman Form", "Combat Costume Assassin" on "Combat Costume",
        // "Disguised when using ..." on "Disguised". The name is shortened a word at a time from
        // its end. A page of one word is taken only when the word after it starts in lower case,
        // because a single word such as "Shield" names something else.
        // A joining word ("Shield of Iron") does not make the first word a page of its own.
        const JOINING: [&str; 11] = ["of", "the", "and", "a", "an", "to", "in", "on", "at", "for", "with"];
        let words: Vec<&str> = spoken.split_whitespace().collect();
        for keep in (1..words.len()).rev() {
            let next_is_lower = words[keep].chars().next().is_some_and(char::is_lowercase)
                && !JOINING.contains(&words[keep]);
            if keep == 1 && !next_is_lower {
                continue;
            }
            if let Some(page) = self.by_name.get(&bare(&words[..keep].join(" "))) {
                return Some((page.clone(), "the first words of its name"));
            }
        }
        None
    }

    /// One page read whole into text.
    pub fn page(&self, file: &str) -> Result<Value, String> {
        let bytes = std::fs::read(self.folder.join(file)).map_err(|e| format!("{file}: {e}"))?;
        Ok(read_page(file, &String::from_utf8_lossy(&bytes)))
    }
}

/// The skill ids a page's images carry: `class="image" title="1296"`.
fn image_ids(text: &str) -> Vec<u32> {
    let marker = "class=\"image\" title=\"";
    let mut ids = Vec::new();
    let mut rest = text;
    while let Some(at) = rest.find(marker) {
        rest = &rest[at + marker.len()..];
        let digits: String = rest.chars().take_while(char::is_ascii_digit).collect();
        if !digits.is_empty()
            && rest[digits.len()..].starts_with('"')
            && let Ok(id) = digits.parse()
        {
            ids.push(id);
        }
    }
    ids
}

fn entities(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find('&') {
        out.push_str(&rest[..at]);
        rest = &rest[at..];
        let Some(end) = rest.find(';').filter(|end| *end <= 10) else {
            out.push('&');
            rest = &rest[1..];
            continue;
        };
        let name = &rest[1..end];
        let decoded = match name {
            "amp" => Some('&'),
            "lt" => Some('<'),
            "gt" => Some('>'),
            "quot" => Some('"'),
            "apos" => Some('\''),
            "nbsp" => Some(' '),
            _ => name
                .strip_prefix("#x")
                .and_then(|hex| u32::from_str_radix(hex, 16).ok())
                .or_else(|| name.strip_prefix('#').and_then(|dec| dec.parse().ok()))
                .and_then(char::from_u32),
        };
        match decoded {
            Some(c) => {
                out.push(if c == '\u{a0}' { ' ' } else { c });
                rest = &rest[end + 1..];
            }
            None => {
                out.push('&');
                rest = &rest[1..];
            }
        }
    }
    out.push_str(rest);
    out
}

/// Where the text being read is going.
#[derive(PartialEq)]
enum Place {
    Infobox,
    Body,
}

/// A rendered page as text: its infobox, its text before the first heading, its sections.
fn read_page(file: &str, html: &str) -> Value {
    // The page's own content starts after the tag that names it.
    let start = html
        .find("id=\"mw-content-text\"")
        .and_then(|at| html[at..].find('>').map(|close| at + close + 1))
        .unwrap_or(0);
    let end = ["class=\"printfooter\"", "id=\"catlinks\""]
        .iter()
        .filter_map(|marker| html[start..].find(marker).map(|at| start + at))
        .min()
        .unwrap_or(html.len());
    let content = &html[start..end];

    let mut infobox: Vec<String> = Vec::new();
    let mut intro: Vec<String> = Vec::new();
    let mut sections: Vec<(String, Vec<String>)> = Vec::new();
    let mut line = String::new();
    let mut cells_in_row = 0usize;
    let mut skip_depth = 0usize;
    let mut skip_tag = String::new();
    let mut heading: Option<String> = None;
    let mut place = Place::Body;
    let mut infobox_tables = 0usize;
    let mut seen_infobox = false;

    let flush = |line: &mut String,
                 place: &Place,
                 infobox: &mut Vec<String>,
                 intro: &mut Vec<String>,
                 sections: &mut Vec<(String, Vec<String>)>| {
        let text = line.split_whitespace().collect::<Vec<_>>().join(" ");
        let text = text.trim_matches(|c: char| c == '|' || c.is_whitespace()).to_owned();
        line.clear();
        if text.is_empty() || text == "[edit]" {
            return;
        }
        if *place == Place::Infobox {
            infobox.push(text);
        } else if let Some((_, lines)) = sections.last_mut() {
            lines.push(text);
        } else {
            intro.push(text);
        }
    };

    let mut rest = content;
    while !rest.is_empty() {
        if let Some(comment) = rest.strip_prefix("<!--") {
            rest = comment.find("-->").map_or("", |at| &comment[at + 3..]);
            continue;
        }
        let Some(open) = rest.find('<') else {
            if skip_depth == 0 {
                line.push_str(&entities(rest));
            }
            break;
        };
        if skip_depth == 0 {
            let text = entities(&rest[..open]);
            match heading.as_mut() {
                Some(words) => words.push_str(&text),
                None => line.push_str(&text),
            }
        }
        rest = &rest[open..];
        let Some(close) = rest.find('>') else { break };
        let tag = &rest[1..close];
        rest = &rest[close + 1..];
        let closing = tag.starts_with('/');
        let name: String = tag
            .trim_start_matches('/')
            .chars()
            .take_while(char::is_ascii_alphanumeric)
            .collect::<String>()
            .to_ascii_lowercase();

        if skip_depth > 0 {
            if name == skip_tag && !tag.ends_with('/') {
                if closing {
                    skip_depth -= 1;
                } else {
                    skip_depth += 1;
                }
            }
            continue;
        }
        if !closing
            && (name == "script"
                || name == "style"
                || (name == "span" && tag.contains("mw-editsection"))
                || (name == "div" && tag.contains("toc")))
        {
            skip_depth = 1;
            skip_tag = name;
            continue;
        }

        match (name.as_str(), closing) {
            ("h1" | "h2" | "h3" | "h4" | "h5" | "h6", false) => {
                flush(&mut line, &place, &mut infobox, &mut intro, &mut sections);
                heading = Some(String::new());
            }
            ("h1" | "h2" | "h3" | "h4" | "h5" | "h6", true) => {
                if let Some(words) = heading.take() {
                    let title = words.split_whitespace().collect::<Vec<_>>().join(" ");
                    let title = title.trim_end_matches("[edit]").trim().to_owned();
                    let mut key = title.clone();
                    let mut again = 2;
                    while sections.iter().any(|(existing, _)| *existing == key) {
                        key = format!("{title} ({again})");
                        again += 1;
                    }
                    sections.push((key, Vec::new()));
                }
            }
            ("table", false) => {
                flush(&mut line, &place, &mut infobox, &mut intro, &mut sections);
                if place == Place::Infobox {
                    infobox_tables += 1;
                } else if !seen_infobox && sections.is_empty() && tag.contains("infobox") {
                    place = Place::Infobox;
                    seen_infobox = true;
                    infobox_tables = 1;
                }
            }
            ("table", true) => {
                flush(&mut line, &place, &mut infobox, &mut intro, &mut sections);
                if place == Place::Infobox {
                    infobox_tables -= 1;
                    if infobox_tables == 0 {
                        place = Place::Body;
                    }
                }
            }
            ("tr", false) => {
                flush(&mut line, &place, &mut infobox, &mut intro, &mut sections);
                cells_in_row = 0;
            }
            ("td" | "th", false) => {
                if cells_in_row > 0 {
                    line.push_str(" | ");
                }
                cells_in_row += 1;
            }
            ("li", false) => {
                flush(&mut line, &place, &mut infobox, &mut intro, &mut sections);
                line.push_str("* ");
            }
            ("br", _) | ("p" | "div" | "dd" | "dt" | "ul" | "ol" | "tr" | "li" | "dl", true) => {
                flush(&mut line, &place, &mut infobox, &mut intro, &mut sections);
            }
            ("img", false) => {
                // An image says nothing of what a skill does, but an icon's caption can name it.
                if let Some(alt) = tag.split("alt=\"").nth(1).and_then(|a| a.split('"').next())
                    && alt.chars().all(|c| c.is_ascii_digit())
                    && !alt.is_empty()
                {
                    line.push_str(&format!(" [image of skill {alt}] "));
                }
            }
            _ => {}
        }
    }
    flush(&mut line, &place, &mut infobox, &mut intro, &mut sections);

    let mut by_title = Map::new();
    for (title, lines) in sections {
        by_title.insert(title, json!(lines));
    }
    json!({
        "page file": file,
        "infobox": infobox,
        "text": intro,
        "sections": by_title,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const PAGE: &str = r#"<html><div id="mw-content-text"><div class="mw-parser-output"><table class="bounty-infobox"><tbody><tr><th colspan="2">Skale Hunt
</th></tr><tr><td colspan="2"><a href="/wiki/File:Skale_Hunt.jpg" class="image" title="2007"><img alt="2007" src="x" /></a></td></tr>
<tr><td><b>Species</b></td><td><a href="/wiki/Skale">Skale</a></td></tr></tbody></table>
<p>Intro &amp; more.</p>
<h2><span class="mw-headline" id="Description">Description</span><span class="mw-editsection">[<a>edit</a>]</span></h2>
<p><i>Blessing. You gain double XP from <b>1..4</b>&#160;skale.</i></p>
<h2><span class="mw-headline">Notes</span></h2><ul><li>First note.</li><li>Second <a>note</a>.</li></ul>
<!-- a comment --><div class="printfooter">Retrieved</div></div></html>"#;

    #[test]
    fn a_page_is_read_into_its_infobox_its_text_and_its_sections() {
        let page = read_page("Skale_Hunt.html", PAGE);
        assert_eq!(page["infobox"], json!(["Skale Hunt", "[image of skill 2007]", "Species | Skale"]));
        assert_eq!(page["text"], json!(["Intro & more."]));
        assert_eq!(page["sections"]["Description"], json!(["Blessing. You gain double XP from 1..4 skale."]));
        assert_eq!(page["sections"]["Notes"], json!(["* First note.", "* Second note."]));
        assert_eq!(image_ids(PAGE), vec![2007]);
    }

    #[test]
    fn a_name_is_compared_by_its_letters_and_digits() {
        assert_eq!(bare("Wastrel%27s_Demise"), "wastrelsdemise");
        assert_eq!(bare("\"Aim True!\""), "aimtrue");
    }
}

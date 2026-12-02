//! Every skill a world runs with, read once from the flavor's `World/skills/` tree.
//!
//! The reference reads its spell store once at `SetInitialWorldSettings` and holds it in memory
//! (`src/server/game/Spells/SpellMgr.cpp`, `LoadSpellInfoStore`); this is that pass, from files.
//!
//! The tree's layout is this tree's own (`docs/decisions/0019-a-skill-is-a-folder.md`): one folder
//! for each skill, named `<id>-<name>`, holding `skill.json`. The folders above it are for people
//! and are not read: a skill is found wherever its folder sits, so a pack can sort its skills as it
//! likes and a user's own skill is one more folder.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use super::categories::Categories;
use super::terms::Terms;
use super::record::{Skill, SkillError};

/// The name of the file a skill's folder holds.
pub const SKILL_FILE: &str = "skill.json";

/// Every skill of a world, by id, and the questions they are categorised by.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Catalog {
    skills: BTreeMap<u32, Skill>,
    categories: Categories,
    terms: Terms,
}

/// The id a skill's folder states: the digits before the first `-` of its name.
pub fn folder_id(folder: &Path) -> Option<u32> {
    let name = folder.file_name()?.to_str()?;
    name.split('-').next()?.parse().ok()
}

/// The folder name of a skill: its id and its name, with anything a file system dislikes replaced.
pub fn folder_name(id: u32, name: &str) -> String {
    let safe: String = name
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '_' { c } else { '_' })
        .collect();
    format!("{id}-{safe}")
}

impl Catalog {
    /// Reads the pack's `categories.json` and every `skill.json` under `root`. A missing or broken
    /// `categories.json`, a file that does not read, a folder whose name states another id than its
    /// file, an id stated twice, and a skill naming a question or answer the pack does not have each
    /// stop the load.
    pub fn load(root: &Path) -> Result<Self, SkillError> {
        let categories = Categories::load(root)?;
        let terms = Terms::load(root)?;
        let mut skills = BTreeMap::new();
        let mut homes: BTreeMap<u32, PathBuf> = BTreeMap::new();
        let mut stack = vec![root.to_path_buf()];
        while let Some(folder) = stack.pop() {
            let entries = std::fs::read_dir(&folder).map_err(|error| {
                SkillError(format!("{} does not list: {error}", folder.display()))
            })?;
            for entry in entries {
                let path = entry
                    .map_err(|error| {
                        SkillError(format!("{} does not list: {error}", folder.display()))
                    })?
                    .path();
                if path.is_dir() {
                    stack.push(path);
                    continue;
                }
                if path.file_name().and_then(|name| name.to_str()) != Some(SKILL_FILE) {
                    continue;
                }
                let text = std::fs::read_to_string(&path).map_err(|error| {
                    SkillError(format!("{} does not read: {error}", path.display()))
                })?;
                let skill = Skill::from_json(&text)
                    .and_then(|skill| categories.check(&skill).map(|()| skill))
                    .and_then(|skill| terms.check(&skill).map(|()| skill))
                    .map_err(|error| SkillError(format!("{}: {error}", path.display())))?;
                if folder_id(&folder) != Some(skill.id) {
                    return Err(SkillError(format!(
                        "{} states skill {}, and its folder's name does not start with that id",
                        path.display(),
                        skill.id
                    )));
                }
                if let Some(first) = homes.insert(skill.id, path.clone()) {
                    return Err(SkillError(format!(
                        "skill {} is stated twice: {} and {}",
                        skill.id,
                        first.display(),
                        path.display()
                    )));
                }
                skills.insert(skill.id, skill);
            }
        }
        Ok(Self { skills, categories, terms })
    }

    /// A catalog of the skills given, with no questions, for a test or a tool.
    pub fn of(skills: impl IntoIterator<Item = Skill>) -> Self {
        Self {
            skills: skills.into_iter().map(|skill| (skill.id, skill)).collect(),
            categories: Categories::default(),
            terms: Terms::default(),
        }
    }

    /// The questions the pack's skills are categorised by.
    pub fn categories(&self) -> &Categories {
        &self.categories
    }

    /// The terms the pack's skills are written in.
    pub fn terms(&self) -> &Terms {
        &self.terms
    }

    /// The skill with this id.
    pub fn get(&self, id: u32) -> Option<&Skill> {
        self.skills.get(&id)
    }

    /// How many skills the catalog holds.
    pub fn len(&self) -> usize {
        self.skills.len()
    }

    /// Whether the catalog holds no skill.
    pub fn is_empty(&self) -> bool {
        self.skills.is_empty()
    }

    /// Every skill, in id order.
    pub fn iter(&self) -> impl Iterator<Item = &Skill> {
        self.skills.values()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_folders_name_states_its_skill() {
        assert_eq!(folder_name(194, "Flare"), "194-Flare");
        assert_eq!(folder_name(868, "\"Aim True!\""), "868-_Aim_True__");
        assert_eq!(folder_id(Path::new("a/b/194-Flare")), Some(194));
        assert_eq!(folder_id(Path::new("a/b/Flare")), None);
    }

    /// The pack this tree ships: every skill of the client it was generated from reads, and each
    /// states the record it was generated with.
    #[test]
    fn the_vanilla_skills_read() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../config/flavors/Vanilla/World/skills");
        let catalog = Catalog::load(&root).expect("the vanilla skills read");
        assert!(catalog.len() >= 3000, "the pack holds the game's skills: {}", catalog.len());
        let flare = catalog.get(194).expect("Flare is in the pack");
        assert_eq!(flare.name, "Flare");
        assert_eq!(flare.client.skill_type, 5);
        assert_eq!((flare.client.scale0, flare.client.scale15), (20, 65));
        let usage = flare.usage.as_ref().expect("HeroAI has a record for Flare");
        assert_eq!(usage.nature, crate::skills::record::Nature::Offensive);
        assert_eq!(usage.target_allegiance, crate::skills::record::TargetAllegiance::Enemy);
        assert!(usage.conditions().is_alive, "an unstated condition holds its default");
        for skill in catalog.iter() {
            assert_eq!(skill.client.skill_id, skill.id);
        }
        let categorised = catalog.iter().filter(|skill| !skill.categories.is_empty()).count();
        assert!(categorised >= 3000, "the census categorised the skills with a page: {categorised}");
        assert!(flare.categories.get("vitals").is_some_and(|answers| answers.iter().any(|a| a == "damage")));
        let does = catalog.iter().filter(|skill| skill.does.is_some()).count();
        assert!(does >= 3000, "the census wrote what the skills with a page do: {does}");
        let flare_does = flare.does.as_ref().expect("Flare says what it does");
        let damage = flare_does.clauses.iter().find(|clause| clause.does.is == "deal_damage").expect("Flare deals damage");
        assert_eq!(damage.does.with.as_deref(), Some("fire"));
        assert_eq!(damage.amount[0].from, crate::skills::Source::Scale);
        assert!(catalog.terms().term("do", "deal_damage").is_some());
    }
}

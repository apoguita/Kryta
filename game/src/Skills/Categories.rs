//! The questions a pack's skills are categorised by, and the answers each question allows.
//!
//! A pack states them in `categories.json` at the top of its `World/skills/` tree. Each question
//! ("what does the user aim it at?") has a name and a list of answers, each with a definition, and a
//! skill file names, for each question it answers, one or more of those answers. A pack may add its
//! own questions and answers; a skill file that names a question or an answer the pack's file does
//! not have stops the load.
//!
//! The questions and answers of the Vanilla pack were found in the skill census
//! (`docs/port/30-skill-census.md`, "The categories the data holds"). The reference has no
//! counterpart: AzerothCore's spells carry flags, not categories.

use std::collections::BTreeMap;
use std::path::Path;

use serde_json::Value;

use super::record::{Skill, SkillError};

/// The name of the file at the top of a pack's skills tree that states the questions.
pub const CATEGORIES_FILE: &str = "categories.json";

/// One answer a question allows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Answer {
    /// Its name, as a skill file writes it.
    pub name: String,
    /// What it means.
    pub definition: String,
}

/// One question.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Question {
    /// Its name, as a skill file writes it.
    pub name: String,
    /// The question in words.
    pub question: String,
    /// The answers it allows.
    pub answers: Vec<Answer>,
}

/// Every question of a pack, in the order its file states them.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Categories {
    questions: Vec<Question>,
}

fn refuse<T>(reason: impl Into<String>) -> Result<T, SkillError> {
    Err(SkillError(reason.into()))
}

fn word<'a>(value: &'a Value, key: &str, at: &str) -> Result<&'a str, SkillError> {
    match value.get(key).and_then(Value::as_str) {
        Some(word) if !word.is_empty() => Ok(word),
        _ => refuse(format!("{at}: `{key}` is missing or is not a word")),
    }
}

impl Categories {
    /// Reads the text of a `categories.json`: `{ "questions": [ { "name", "question", "answers":
    /// [ { "name", "definition" } ] } ] }`. Any other field, a name stated twice, and a question with
    /// no answer are refused.
    pub fn from_json(text: &str) -> Result<Self, SkillError> {
        let value: Value = serde_json::from_str(text)
            .map_err(|error| SkillError(format!("the file is not JSON: {error}")))?;
        let Some(object) = value.as_object() else {
            return refuse("the file is not an object");
        };
        if let Some(key) = object.keys().find(|key| *key != "questions") {
            return refuse(format!("the file has no field named `{key}`"));
        }
        let Some(list) = object.get("questions").and_then(Value::as_array) else {
            return refuse("`questions` is missing or is not a list");
        };
        let mut questions: Vec<Question> = Vec::new();
        for (index, entry) in list.iter().enumerate() {
            let at = format!("question {}", index + 1);
            let Some(fields) = entry.as_object() else {
                return refuse(format!("{at} is not an object"));
            };
            if let Some(key) = fields.keys().find(|key| !["name", "question", "answers"].contains(&key.as_str())) {
                return refuse(format!("{at} has no field named `{key}`"));
            }
            let name = word(entry, "name", &at)?;
            if questions.iter().any(|known| known.name == name) {
                return refuse(format!("the question `{name}` is stated twice"));
            }
            let at = format!("question `{name}`");
            let question = word(entry, "question", &at)?;
            let Some(stated) = entry.get("answers").and_then(Value::as_array) else {
                return refuse(format!("{at}: `answers` is missing or is not a list"));
            };
            if stated.is_empty() {
                return refuse(format!("{at} allows no answer"));
            }
            let mut answers: Vec<Answer> = Vec::new();
            for answer in stated {
                let Some(fields) = answer.as_object() else {
                    return refuse(format!("{at}: an answer is not an object"));
                };
                if let Some(key) = fields.keys().find(|key| !["name", "definition"].contains(&key.as_str())) {
                    return refuse(format!("{at}: an answer has no field named `{key}`"));
                }
                let answer_name = word(answer, "name", &at)?;
                if answers.iter().any(|known| known.name == answer_name) {
                    return refuse(format!("{at}: the answer `{answer_name}` is stated twice"));
                }
                answers.push(Answer {
                    name: answer_name.to_owned(),
                    definition: word(answer, "definition", &format!("{at}, `{answer_name}`"))?.to_owned(),
                });
            }
            questions.push(Question { name: name.to_owned(), question: question.to_owned(), answers });
        }
        Ok(Self { questions })
    }

    /// Reads a pack's `categories.json` from the top of its skills tree.
    pub fn load(root: &Path) -> Result<Self, SkillError> {
        let path = root.join(CATEGORIES_FILE);
        let text = std::fs::read_to_string(&path)
            .map_err(|error| SkillError(format!("{} does not read: {error}", path.display())))?;
        Self::from_json(&text).map_err(|error| SkillError(format!("{}: {error}", path.display())))
    }

    /// Every question, in the file's order.
    pub fn questions(&self) -> &[Question] {
        &self.questions
    }

    /// The question with this name.
    pub fn question(&self, name: &str) -> Option<&Question> {
        self.questions.iter().find(|question| question.name == name)
    }

    /// Refuses a skill that names a question or an answer this pack does not have.
    pub fn check(&self, skill: &Skill) -> Result<(), SkillError> {
        for (name, answers) in &skill.categories {
            let Some(question) = self.question(name) else {
                return refuse(format!("skill {} answers `{name}`, which is not a question of the pack", skill.id));
            };
            for answer in answers {
                if !question.answers.iter().any(|known| &known.name == answer) {
                    return refuse(format!(
                        "skill {} answers `{name}` with `{answer}`, which that question does not allow",
                        skill.id
                    ));
                }
            }
        }
        Ok(())
    }

    /// For each question, for each answer, how many of these skills give it.
    pub fn counts<'a>(&self, skills: impl IntoIterator<Item = &'a Skill>) -> BTreeMap<(String, String), usize> {
        let mut counts = BTreeMap::new();
        for skill in skills {
            for (question, answers) in &skill.categories {
                for answer in answers {
                    *counts.entry((question.clone(), answer.clone())).or_insert(0) += 1;
                }
            }
        }
        counts
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SMALL: &str = r#"{ "questions": [
        { "name": "aim", "question": "what does the user aim it at?",
          "answers": [ { "name": "a_foe", "definition": "a foe" }, { "name": "self", "definition": "the user" } ] } ] }"#;

    #[test]
    fn a_pack_states_its_questions_and_their_answers() {
        let categories = Categories::from_json(SMALL).expect("the file reads");
        assert_eq!(categories.questions().len(), 1);
        let aim = categories.question("aim").expect("aim is a question");
        assert_eq!(aim.answers.iter().map(|answer| answer.name.as_str()).collect::<Vec<_>>(), ["a_foe", "self"]);
    }

    #[test]
    fn a_broken_file_is_refused() {
        for (from, to) in [
            ("\"questions\"", "\"question_list\""),
            ("\"name\": \"self\"", "\"name\": \"a_foe\""),
            ("\"definition\": \"a foe\"", "\"definition\": \"a foe\", \"colour\": \"red\""),
            ("\"question\": \"what does the user aim it at?\",", ""),
        ] {
            assert!(SMALL.contains(from), "{from} is in the file");
            assert!(Categories::from_json(&SMALL.replace(from, to)).is_err(), "{to} is refused");
        }
    }

    /// The Vanilla pack's questions read. That its skills name only what they allow is checked by
    /// the catalog's load (`Catalog.rs`, `the_vanilla_skills_read`).
    #[test]
    fn the_vanilla_categories_read() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../config/flavors/Vanilla/World/skills");
        let categories = Categories::load(&root).expect("the vanilla categories read");
        assert!(categories.question("origin").is_some());
        assert!(categories.question("for_its_carrier").is_some());
    }
}

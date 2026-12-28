use crate::store;
use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

const MOST_TURNS: usize = 40;
const MOST_FACTS: usize = 100;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    User,
    Assistant,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Turn {
    pub role: Role,
    pub content: String,
}

impl Turn {
    pub fn new(role: Role, content: impl Into<String>) -> Self {
        Self { role, content: content.into() }
    }
}

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Saved {
    facts: Vec<String>,
    turns: Vec<Turn>,
}

pub struct Memory {
    path: PathBuf,
    saved: Saved,
}

impl Memory {
    pub fn open(path: PathBuf) -> Result<Self> {
        Ok(Self { saved: store::load(&path)?, path })
    }

    pub fn facts(&self) -> &[String] {
        &self.saved.facts
    }

    pub fn turns(&self) -> &[Turn] {
        &self.saved.turns
    }

    pub fn keep(
        &mut self,
        turns: impl IntoIterator<Item = Turn>,
        facts: impl IntoIterator<Item = String>,
    ) -> Result<()> {
        store::update(&self.path, &mut self.saved, |saved| {
            saved.turns.extend(turns);
            for fact in facts {
                if !saved.facts.contains(&fact) {
                    saved.facts.push(fact);
                }
            }
            trim(&mut saved.turns, MOST_TURNS);
            trim(&mut saved.facts, MOST_FACTS);
        })
    }
}

pub fn trim<T>(items: &mut Vec<T>, most: usize) {
    items.drain(..items.len().saturating_sub(most));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_recent_turns_are_kept() {
        let folder = tempfile::tempdir().unwrap();
        let mut memory = Memory::open(folder.path().join("memory.json")).unwrap();
        memory.keep((0..90).map(|n| Turn::new(Role::User, n.to_string())), []).unwrap();
        assert_eq!((memory.turns().len(), memory.turns()[39].content.as_str()), (40, "89"));
    }
}

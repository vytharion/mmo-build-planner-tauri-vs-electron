//! JSON loader. The shipped binary bakes `data/items.json` and
//! `data/sets.json` in via `include_str!` so the desktop wrapper does
//! NO network calls at startup. For development you can also load from
//! disk via `BuildDatabase::load`.

use std::collections::HashMap;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::{Item, Stat};

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct SetTier {
    pub pieces: u8,
    pub bonus: Vec<(Stat, i32)>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct SetDef {
    pub id: String,
    pub name: String,
    pub tiers: Vec<SetTier>,
}

#[derive(Debug, Clone)]
pub struct BuildDatabase {
    pub items: HashMap<String, Item>,
    pub sets: HashMap<String, SetDef>,
}

const BUNDLED_ITEMS: &str = include_str!("../data/items.json");
const BUNDLED_SETS: &str = include_str!("../data/sets.json");

impl BuildDatabase {
    pub fn bundled() -> Result<Self, serde_json::Error> {
        let items_vec: Vec<Item> = serde_json::from_str(BUNDLED_ITEMS)?;
        let sets_vec: Vec<SetDef> = serde_json::from_str(BUNDLED_SETS)?;
        Ok(Self::from_vecs(items_vec, sets_vec))
    }

    pub fn load(items_path: &Path, sets_path: &Path) -> Result<Self, LoadError> {
        let items_raw = std::fs::read_to_string(items_path).map_err(LoadError::Io)?;
        let sets_raw = std::fs::read_to_string(sets_path).map_err(LoadError::Io)?;
        let items_vec: Vec<Item> = serde_json::from_str(&items_raw).map_err(LoadError::Parse)?;
        let sets_vec: Vec<SetDef> = serde_json::from_str(&sets_raw).map_err(LoadError::Parse)?;
        Ok(Self::from_vecs(items_vec, sets_vec))
    }

    fn from_vecs(items_vec: Vec<Item>, sets_vec: Vec<SetDef>) -> Self {
        let items = items_vec.into_iter().map(|i| (i.id.clone(), i)).collect();
        let sets = sets_vec.into_iter().map(|s| (s.id.clone(), s)).collect();
        Self { items, sets }
    }
}

#[derive(Debug)]
pub enum LoadError {
    Io(std::io::Error),
    Parse(serde_json::Error),
}

impl std::fmt::Display for LoadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LoadError::Io(e) => write!(f, "io: {}", e),
            LoadError::Parse(e) => write!(f, "parse: {}", e),
        }
    }
}

impl std::error::Error for LoadError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bundled_database_parses_without_error() {
        let db = BuildDatabase::bundled().expect("bundled data must parse");
        assert!(db.items.len() >= 10, "shipped item count >= 10");
        assert!(db.sets.contains_key("emberforge"));
        assert!(db.sets.contains_key("tidecaller"));
    }

    #[test]
    fn every_item_set_id_resolves_in_sets_table() {
        let db = BuildDatabase::bundled().expect("bundled data must parse");
        for item in db.items.values() {
            if let Some(sid) = &item.set_id {
                assert!(
                    db.sets.contains_key(sid),
                    "item {} references unknown set {}",
                    item.id,
                    sid
                );
            }
        }
    }
}

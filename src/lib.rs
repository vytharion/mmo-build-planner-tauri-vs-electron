//! Core domain types for a generic MMO build planner.
//!
//! Three concrete primitives carry the whole calculator:
//! - `Stat`: every effect a piece of gear contributes (attack, crit, etc.)
//! - `Slot`: equip slots — the build is a fixed-size map of slot -> item.
//! - `Item`: a row from the public item table.

use serde::{Deserialize, Serialize};

pub mod data;
pub mod calc;

pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Stat {
    Attack,
    Defense,
    Hp,
    CritRate,
    CritDamage,
    ElementFire,
    ElementWater,
    ResistFire,
    ResistWater,
    Speed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Ord, PartialOrd, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Slot {
    Head,
    Chest,
    Hands,
    Legs,
    Feet,
    Weapon,
    Offhand,
    Accessory,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Item {
    pub id: String,
    pub name: String,
    pub slot: Slot,
    pub rolls: Vec<(Stat, i32)>,
    #[serde(default)]
    pub set_id: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn item_round_trip_via_json() {
        let raw = r#"{
            "id": "test_helm",
            "name": "Test Helm",
            "slot": "head",
            "rolls": [["attack", 50], ["crit_rate", 5]],
            "set_id": "test_set"
        }"#;
        let item: Item = serde_json::from_str(raw).expect("parse");
        assert_eq!(item.id, "test_helm");
        assert_eq!(item.slot, Slot::Head);
        assert_eq!(item.rolls.len(), 2);
        assert_eq!(item.rolls[0], (Stat::Attack, 50));
        assert_eq!(item.set_id.as_deref(), Some("test_set"));
    }

    #[test]
    fn set_id_is_optional() {
        let raw = r#"{
            "id": "loose_ring",
            "name": "Loose Ring",
            "slot": "accessory",
            "rolls": [["hp", 200]]
        }"#;
        let item: Item = serde_json::from_str(raw).expect("parse");
        assert!(item.set_id.is_none());
    }
}

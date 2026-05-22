//! Pure calculation engine. No I/O, no globals — every input arrives
//! as an argument and every output is returned. Trivially testable.
//!
//! Pipeline (one function per stage):
//! 1. `sum_item_rolls` — flatten the equipped items into per-stat totals.
//! 2. `applied_set_bonuses` — for every set referenced by the build,
//!    pick the highest tier whose `pieces` threshold is met and add it.
//! 3. `derive_damage` — convert the merged stat totals into a single
//!    damage-per-hit estimate using a published-style coefficient table.

use std::collections::HashMap;

use crate::{Item, Slot, Stat};
use crate::data::BuildDatabase;

#[derive(Debug, Clone)]
pub struct EquippedBuild<'a> {
    pub slots: HashMap<Slot, &'a Item>,
}

impl<'a> EquippedBuild<'a> {
    pub fn new() -> Self {
        Self { slots: HashMap::new() }
    }

    pub fn equip(&mut self, item: &'a Item) {
        self.slots.insert(item.slot, item);
    }
}

impl<'a> Default for EquippedBuild<'a> {
    fn default() -> Self {
        Self::new()
    }
}

pub fn sum_item_rolls(build: &EquippedBuild<'_>) -> HashMap<Stat, i32> {
    let mut totals: HashMap<Stat, i32> = HashMap::new();
    for item in build.slots.values() {
        for (stat, value) in &item.rolls {
            *totals.entry(*stat).or_insert(0) += value;
        }
    }
    totals
}

pub fn applied_set_bonuses(build: &EquippedBuild<'_>, db: &BuildDatabase) -> HashMap<Stat, i32> {
    let mut counts: HashMap<&str, u8> = HashMap::new();
    for item in build.slots.values() {
        if let Some(sid) = item.set_id.as_deref() {
            *counts.entry(sid).or_insert(0) += 1;
        }
    }

    let mut totals: HashMap<Stat, i32> = HashMap::new();
    for (sid, n) in counts {
        let Some(set_def) = db.sets.get(sid) else {
            continue;
        };
        for tier in &set_def.tiers {
            if n >= tier.pieces {
                for (stat, value) in &tier.bonus {
                    *totals.entry(*stat).or_insert(0) += value;
                }
            }
        }
    }
    totals
}

pub fn merge_totals(a: HashMap<Stat, i32>, b: HashMap<Stat, i32>) -> HashMap<Stat, i32> {
    let mut out = a;
    for (stat, value) in b {
        *out.entry(stat).or_insert(0) += value;
    }
    out
}

#[derive(Debug, Clone, Copy)]
pub struct DamageProfile {
    pub base: f64,
    pub crit_chance: f64,
    pub crit_multiplier: f64,
}

pub fn derive_damage(totals: &HashMap<Stat, i32>) -> DamageProfile {
    let attack = *totals.get(&Stat::Attack).unwrap_or(&0) as f64;
    let fire = *totals.get(&Stat::ElementFire).unwrap_or(&0) as f64;
    let water = *totals.get(&Stat::ElementWater).unwrap_or(&0) as f64;
    let crit_rate_pct = *totals.get(&Stat::CritRate).unwrap_or(&0) as f64;
    let crit_dmg_pct = *totals.get(&Stat::CritDamage).unwrap_or(&0) as f64;

    let element_bonus = (fire.max(water)) * 0.6;
    let base = attack + element_bonus;
    let crit_chance = (crit_rate_pct / 100.0).clamp(0.0, 1.0);
    let crit_multiplier = 1.5 + (crit_dmg_pct / 100.0);

    DamageProfile { base, crit_chance, crit_multiplier }
}

impl DamageProfile {
    pub fn expected_dps(&self) -> f64 {
        self.base * (1.0 + self.crit_chance * (self.crit_multiplier - 1.0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture_db() -> BuildDatabase {
        BuildDatabase::bundled().expect("bundled data")
    }

    #[test]
    fn empty_build_yields_zero_dps() {
        let build = EquippedBuild::new();
        let raw = sum_item_rolls(&build);
        let bonuses = applied_set_bonuses(&build, &fixture_db());
        let totals = merge_totals(raw, bonuses);
        let dmg = derive_damage(&totals);
        assert_eq!(dmg.base, 0.0);
        assert_eq!(dmg.expected_dps(), 0.0);
    }

    #[test]
    fn four_piece_emberforge_unlocks_attack_bonus() {
        let db = fixture_db();
        let mut build = EquippedBuild::new();
        for id in ["ember_circlet", "ember_robe", "ember_gloves", "ember_pants"] {
            build.equip(db.items.get(id).expect(id));
        }
        let bonuses = applied_set_bonuses(&build, &db);
        let attack_bonus = *bonuses.get(&Stat::Attack).unwrap_or(&0);
        assert_eq!(attack_bonus, 100, "4-piece emberforge should add +100 attack");
        let fire_bonus = *bonuses.get(&Stat::ElementFire).unwrap_or(&0);
        assert_eq!(fire_bonus, 40, "and stack the 2-piece +40 fire on top");
    }

    #[test]
    fn three_pieces_only_grants_two_piece_tier() {
        let db = fixture_db();
        let mut build = EquippedBuild::new();
        for id in ["ember_circlet", "ember_robe", "ember_gloves"] {
            build.equip(db.items.get(id).expect(id));
        }
        let bonuses = applied_set_bonuses(&build, &db);
        assert_eq!(*bonuses.get(&Stat::Attack).unwrap_or(&0), 0);
        assert_eq!(*bonuses.get(&Stat::ElementFire).unwrap_or(&0), 40);
    }

    #[test]
    fn dps_increases_with_more_crit() {
        let mut low = HashMap::new();
        low.insert(Stat::Attack, 500);
        low.insert(Stat::CritRate, 5);
        let mut high = low.clone();
        high.insert(Stat::CritRate, 50);
        let dps_low = derive_damage(&low).expected_dps();
        let dps_high = derive_damage(&high).expected_dps();
        assert!(dps_high > dps_low * 1.1, "50% crit must beat 5% crit by >10%");
    }
}

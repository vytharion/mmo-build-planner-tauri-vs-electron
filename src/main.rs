//! CLI driver. Reads a build description from JSON, looks up the items
//! in the bundled database, runs the calc pipeline, prints a summary.
//!
//! Same shape the Tauri command handler will use — drop the
//! `read_to_string` line and replace `args().nth(1)` with a string
//! argument from `#[tauri::command]`.

use std::collections::BTreeMap;
use std::process::ExitCode;

use mmo_build_planner::calc::{
    applied_set_bonuses, derive_damage, merge_totals, sum_item_rolls, EquippedBuild,
};
use mmo_build_planner::data::BuildDatabase;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct BuildSpec {
    name: String,
    items: Vec<String>,
}

fn main() -> ExitCode {
    let path = match std::env::args().nth(1) {
        Some(p) => p,
        None => {
            eprintln!("usage: planner-cli <path-to-build.json>");
            return ExitCode::from(2);
        }
    };

    let raw = match std::fs::read_to_string(&path) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("read {}: {}", path, e);
            return ExitCode::from(1);
        }
    };

    let spec: BuildSpec = match serde_json::from_str(&raw) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("parse {}: {}", path, e);
            return ExitCode::from(1);
        }
    };

    let db = match BuildDatabase::bundled() {
        Ok(d) => d,
        Err(e) => {
            eprintln!("bundled data corrupt: {}", e);
            return ExitCode::from(1);
        }
    };

    let mut build = EquippedBuild::new();
    for item_id in &spec.items {
        match db.items.get(item_id) {
            Some(it) => build.equip(it),
            None => {
                eprintln!("unknown item id: {}", item_id);
                return ExitCode::from(1);
            }
        }
    }

    let raw_totals = sum_item_rolls(&build);
    let set_totals = applied_set_bonuses(&build, &db);
    let final_totals = merge_totals(raw_totals.clone(), set_totals.clone());
    let damage = derive_damage(&final_totals);

    println!("=== Build: {} ===", spec.name);
    println!("equipped: {} items", build.slots.len());
    println!();
    println!("-- raw stat rolls --");
    print_sorted(&raw_totals);
    println!();
    println!("-- set bonuses --");
    print_sorted(&set_totals);
    println!();
    println!("-- final totals --");
    print_sorted(&final_totals);
    println!();
    println!("-- derived damage --");
    println!("base hit        : {:.1}", damage.base);
    println!("crit chance     : {:.1}%", damage.crit_chance * 100.0);
    println!("crit multiplier : {:.2}x", damage.crit_multiplier);
    println!("expected dps    : {:.1}", damage.expected_dps());

    ExitCode::SUCCESS
}

fn print_sorted(totals: &std::collections::HashMap<mmo_build_planner::Stat, i32>) {
    let sorted: BTreeMap<String, i32> = totals
        .iter()
        .map(|(s, v)| (format!("{:?}", s), *v))
        .collect();
    if sorted.is_empty() {
        println!("  (none)");
        return;
    }
    for (k, v) in sorted {
        println!("  {:<14} {}", k, v);
    }
}

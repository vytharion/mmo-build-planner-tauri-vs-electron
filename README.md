# MMO Build Planner — Tauri Desktop

A single-file desktop build planner for an MMO theory-craft workflow. The
core is a small Rust library that loads public stat tables from JSON and
computes derived totals (raw stats, set bonuses, final damage). The
desktop wrapper is Tauri v2, producing a ~3 MB native binary instead of
the 100 MB+ that a comparable Electron build ships.

This repository is the companion code for the article:
https://jx.nicedx.com/mmo-build-planner-tauri-vs-electron/

## Layout

- `src/lib.rs` — public types (`Stat`, `Slot`, `Item`, `Build`).
- `src/data.rs` — JSON loader, `BuildDatabase::load(path)`.
- `src/calc.rs` — pure calculation engine, no I/O.
- `src/main.rs` — CLI binary that takes a build JSON and prints derived
  stats. Use this to validate calculations before wrapping in Tauri.
- `data/items.json` — public item table (15 example rows).
- `data/sets.json` — public set-bonus table (3 example sets).
- `tauri/tauri.conf.json` — illustrative Tauri v2 config for the desktop
  wrapper (the wrapper itself is built by `cargo create-tauri-app` and
  imports the core library from this crate).

## Build

```
cargo build --release
cargo test --release
cargo run --release --bin planner-cli -- examples/sample_build.json
```

No network calls, no telemetry. The stat tables are static JSON shipped
inside the binary at compile time via `include_str!`.

## Why a planner, not an automation tool

This repository is a calculator. It does not touch the game client, read
game memory, or send keystrokes. Theory-craft calculators are the
publisher-permitted scope for MMO companion tools.

## License

MIT. The stat values in `data/*.json` are illustrative round numbers; if
you adapt this to a specific game, replace them with publicly-published
class manuals or wiki data.

# Tauri wrapper notes

The files in this directory illustrate how to wrap the core crate
(`mmo_build_planner` at the repository root) in a Tauri v2 desktop
shell. They are **not** part of the workspace build — `cargo build` at
the repo root ignores this folder. Treat them as a recipe.

## How the wrapper is structured

1. Run `cargo create-tauri-app mmo-build-planner-desktop` in a sibling
   directory.
2. In `mmo-build-planner-desktop/src-tauri/Cargo.toml` add:

   ```toml
   [dependencies]
   mmo_build_planner = { path = "../mmo-build-planner-tauri-vs-electron" }
   ```

3. Replace the generated `src-tauri/src/lib.rs` with the body of
   `wrapper_lib.rs.example` from this directory.
4. Copy `tauri.conf.json` over the generated one (or merge keys).

## Why "external calculator" not "game integration"

This wrapper has **no** screen capture, **no** input synthesis, **no**
process attachment, **no** network calls. The desktop window is just a
form that calls `calc_build` and renders a stat table. That is the
publisher-permitted scope for MMO companion tools and is what keeps the
app out of the same conversation as exploits or automation.

## Why Tauri instead of Electron

Tauri uses the host OS's native webview (WebKit on macOS, WebView2 on
Windows, WebKitGTK on Linux) instead of bundling Chromium. The desktop
build of this calculator lands around 3 MB on macOS and Windows. A
comparable Electron build of the same UI ships ~120 MB because it
embeds the entire browser runtime. For a calculator that doesn't need a
browser-specific feature, Tauri is the smaller honest choice.

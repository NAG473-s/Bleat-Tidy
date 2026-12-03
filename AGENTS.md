# AGENTS.md

Bleat & Tidy is a small 3D lawn-mowing game for **Windows desktop**: a sheep mows the meadow, a goat clears the brambles that block the second half. Rust 1.100 (edition 2024), Bevy 0.20.1, models built with Blender. Stay on the newest stable Rust and Bevy when upgrading. See README.md for gameplay and controls.

## Ground rules

- **Language:** code, comments, identifiers and commit messages in English. Replies to the user in German. Player-facing text (in-game UI, README.md, zeichnen.md) stays German.
- **Platform:** Windows desktop. The web/WASM build was removed on purpose: don't add `webgl2`, canvas settings or browser code paths back. The Linux `x11` feature stays for now.
- **Art:** never draw, generate or model art yourself. Anything that needs drawings or Blender gets a placeholder (an existing asset or a plain shape), and the real asset is ordered in [zeichnen.md](zeichnen.md): what it's for, the current placeholder, the file and specs to deliver, how to build it in. Blender is not installed on the dev machine.
- **Git:** commit finished work and push it straight to `main`, no feature branches or pull requests. Build and test before pushing. Commits go out in the user's name only (the author of the existing commits): no `Co-Authored-By` lines, no session ids or other agent trailers.

## Commands

| What | Command |
| --- | --- |
| Run while developing (logs and panics show in the terminal) | `cargo run` |
| Play at full speed | `cargo run --release --locked` |
| Tests | `cargo test --locked` |
| Lint and format | `cargo clippy --locked` and `cargo fmt` |
| Player zip in `dist\` | `.\scripts\package.ps1` |
| Rebuild the exe icon from a square PNG | `python art/make_icon.py art/icon.png` |

The first build compiles Bevy and takes a few minutes; run long builds in the background. `Cargo.lock` is committed and the README uses `--locked`, so update the lock file whenever dependencies or Bevy features change.

## Layout

- `src/garden.rs`: all game rules as plain data without rendering (animals, grass grid, brambles, walls, pathfinding, win condition) plus the unit tests.
- `src/main.rs`: app setup, input (keyboard, click/touch to walk), the per-frame game loop, sounds.
- `src/meadow.rs`: 3D scene (camera, light, models, procedural animation, clippings).
- `src/hud.rs`: UI bars, pause and finish dialog, colour palette.
- `src/icon.rs` + `build.rs`: Windows only. build.rs embeds `art/icon.ico` and the product name into the exe, icon.rs shows it in the title bar and taskbar.
- `assets/`: loaded at runtime from the folder next to the exe.
- `art/`: Blender source, generator scripts, icon.

## Things to know

- **Level geometry exists twice.** Collision data in `garden.rs` (`solid_prop`, `in_flowerbed`, `BERRIES`, wall constants, spawn points) must match the Blender scene by hand. When one changes, update the other, or order the Blender side in zeichnen.md.
- **Keep rules testable.** New game rules go into `garden.rs` with a unit test that drives `Garden::tick`, no Bevy app needed.
- **Game state** currently lives in bool fields on the `Garden` resource (`paused`, `finished`, `coop`). Menus and more screens should move this to Bevy `States`.
- **Bevy features are opt-in** (`default-features = false`). Add only the features you need. The direct `winit` dependency must stay on the version Bevy uses.
- **No console window in any build** (`windows_subsystem = "windows"`, debug included). Started from a terminal with `cargo run`, logs and panics still print there. Started by double-click, they are lost.
- **Build profiles:** `dev` (no debug info), `release` (opt-level 2, quick to build), `dist` (LTO, for players, used by package.ps1). The C runtime is linked statically via `.cargo/config.toml`.
- Keep README.md in sync when controls, commands or requirements change.

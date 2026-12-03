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
| Start in a given garden | `cargo run -- --garden 3` |
| Play at full speed | `cargo run --release --locked` |
| Tests | `cargo test --locked` |
| Steam smoke test (the Steam client must be running) | `cargo test --locked -- --ignored steam` |
| Lint and format | `cargo clippy --locked` and `cargo fmt` |
| Rebuild the exe icon from a square PNG | `python art/make_icon.py art/icon.png` |

The first build compiles Bevy and takes a few minutes; run long builds in the background. `Cargo.lock` is committed and the README uses `--locked`, so update the lock file whenever dependencies or Bevy features change.

## Layout

- `src/level.rs`: the five gardens as plain data (walls, props, flowers, tall grass, weeds, sprinklers, goal, par time, tips).
- `src/garden.rs`: all game rules without rendering (animals, grass grid, weeds, obstacles, pathfinding, finishing, stars) plus the unit tests, including `every_garden_is_playable`.
- `src/main.rs`: app setup, input (keyboard, click/touch to walk), the per-frame game loop, sounds.
- `src/meadow.rs`: 3D scene. `build_level` rebuilds the garden whenever `Garden::level` changes: the Blender model for `Look::Model`, placeholder shapes for `Look::Shapes`.
- `src/hud.rs`: UI bars, pause and finish dialog, colour palette. Buttons are `ui_widgets::Button`; clicks arrive as `Activate` events and land in `hud::Clicked`.
- `src/net.rs`: online protocol, plain data with tests: host/guest messages, the garden snapshot, the byte format.
- `src/online.rs`: Steam (steamworks crate): friends-only lobby, invites, peer-to-peer messages, the online session state.
- `src/icon.rs` + `build.rs`: Windows only. build.rs embeds `art/icon.ico` and the product name into the exe, icon.rs shows it in the title bar and taskbar.
- `assets/`: loaded at runtime from the folder next to the exe.
- `art/`: Blender source, generator scripts, icon.

## Things to know

- **Gardens are data in `level.rs`, and it is the source of truth.** A garden with a Blender model must match it by hand; when a model is ordered, zeichnen.md points to the level entry. New gardens start as `Look::Shapes` placeholders. `every_garden_is_playable` checks every garden (animals start free, the goat reaches every weed, the sheep every lawn cell), so run the tests after any layout change.
- **Finishing:** reaching the goal (weeds gone, `goal` percent mown) shows "Fertig"; the player ends the garden with Enter or keeps mowing. Mowing everything ends it by itself. Stars: done, `time <= par`, clean (`CLEAN_PERCENT` and no flower eaten).
- **Keep rules testable.** New game rules go into `garden.rs` with a unit test that drives `Garden::tick`, no Bevy app needed.
- **Game state** currently lives in bool fields on the `Garden` resource (`paused`, `finished`, `coop`). Menus and more screens should move this to Bevy `States`.
- **Bevy features are opt-in** (`default-features = false`). Add only the features you need. The direct `winit` dependency must stay on the version Bevy uses.
- **No console window in any build** (`windows_subsystem = "windows"`, debug included). Started from a terminal with `cargo run`, logs and panics still print there. Started by double-click, they are lost.
- **The game is run with `cargo run`**, there is no packaged release on purpose. Profiles: `dev` (no debug info) and `release` (opt-level 2). The C runtime is linked statically via `.cargo/config.toml`.
- **Online co-op is host-authoritative.** The host runs `Garden::tick` and plays the sheep. The guest never ticks: it sends its goat input and commands (`net::ToHost`) and mirrors the host's `net::Snapshot`, ~60 per second. Effects on the guest come from what changed between snapshots. Garden state that players can see must be in the snapshot (level, time, bites per cell, weeds, flags); the guest follows the host into another garden. Bump `net::VERSION` whenever the byte format changes.
- **Steam starts before Bevy** (`online::Steam::init` at the top of `main`), otherwise the overlay and its invite dialog can't hook the window. Without Steam the game runs offline and hides the invite button. `STEAM_APP_ID` is Valve's test app 480 until the game has its own. `cargo run` finds `steam_api64.dll` on its own; an exe started any other way needs the DLL next to it.
- **Frame order** in main.rs: `online::pump` (Steam callbacks, incoming messages) → `actions` → `point_to_walk` → `play` → `online::flush` (outgoing messages) → animation and HUD.
- Keep README.md in sync when controls, commands or requirements change.

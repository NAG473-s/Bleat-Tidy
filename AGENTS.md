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
| Start in a given garden, skipping the menus | `cargo run -- --garden 3` |
| Open every garden for testing (not saved) | `cargo run -- --unlock-all` |
| Time bot: measure every garden, suggest par times (no window) | `cargo run --release -- --bot` |
| Play at full speed | `cargo run --release --locked` |
| Tests | `cargo test --locked` |
| Steam smoke test (the Steam client must be running) | `cargo test --locked -- --ignored steam` |
| Lint and format | `cargo clippy --locked` and `cargo fmt` |
| Rebuild the exe icon from a square PNG | `python art/make_icon.py art/icon.png` |

The first build compiles Bevy and takes a few minutes; run long builds in the background. `Cargo.lock` is committed and the README uses `--locked`, so update the lock file whenever dependencies or Bevy features change.

## Layout

- `src/level.rs` holds each garden’s world (`World::Village`, `World::Alm`, `World::Kueste` or `World::Winter`), model, title, goal, par time and tips. The winter models include the original markers from `assets/gardens/` and the Winterhof’s `Fest` cinematic anchor. The coastal models include the original markers from `assets/gardens/` and the Hallig’s `Kai` cinematic anchor. `src/layout.rs` reads the pasture size (`Weide`), walls and streams, props, plants, sprinklers and starts from named empty nodes in the garden GLB.
- `src/garden.rs`: all game rules without rendering (animals, cows, grass grid, weeds, obstacles, pathfinding, finishing, stars) plus the unit tests, including `every_garden_is_playable`. Cows walk their marker rounds, graze at each waypoint, push animals aside, run from a close goat and trample flowers; waypoints with no room for a cow are dropped. `leftover` lists the last tufts from 90 % on. Hay bales block both animals; the goat's button (`goat_action`) rings the bell, pushes a bale it stands at and looks at one cell, or jumps. The bell calls every cow whose way to the `Stall` marker is clear (they walk there and count as `stabled`). Föhn gusts come from the time like sprinklers (`gust`) and push the animals unless `sheltered`. On the coast, tidal creeks (`Wall::tidal`) block only at `high_tide`, seaweed stops the sheep like thistles (`WeedKind::stops_sheep`), sitting gull flocks keep the sheep off their spot until the goat comes close, and in winter `Cell::snow` keeps the sheep from mowing until the goat has walked there (it scrapes within `SCRAPE`), a snowfall covers the unmown cells of the snow areas again except near trees, the sheep slides straight over `Eis` until it leaves it or bumps into something (routes keep it off the ice), and snowballs are bales that take the snow under them along; koogs stay flooded until the goat opens the sluice (`GoatAction::Open`, `drained`). `route_to` walks; `leaping_route` and `jump_ahead` let the goat plan over walls and narrow streams it can jump.
- `src/main.rs`: app setup, input (keyboard, gamepads, click or hold to walk), the per-frame game loop, sounds.
- `src/bot.rs`: the time bot. It plays a garden through `Garden::tick` and the routes like a player (goat: sluice, nearest weed, jumping where it must, bales, bell, and in co-op the gulls near the sheep; then scraping snow, solo in turns with the sheep; sheep to the nearest unmown cell free of snow, leaving a blocked patch alone for a while), solo and in co-op, and reports goal and 95 % times. `the_bot_finishes_every_garden` keeps every garden winnable; `human_time` (37 s × √(pasture area / village area) + 0.84 × bot solo, fitted to the user's runs; the bot eats flowers, so it measures a run without the clean star) and `PAR_MARGIN` (1.15) turn its solo time into the par suggestion; the `par` values in level.rs come from it. New gardens get their par from the bot, then a real run checks it.
- `src/prompts.rs`: key and gamepad icons (Kenney's Input Prompts, CC0, in `assets/ui/prompts`) that follow the device used last.
- `src/loading.rs`: the loading screen and the `loading::ready` run condition.
- `src/music.rs`: the village, menu, Alm, coast and winter music in `assets/audio/`, their crossfade and volume, and the ambience loops for streams, cowbells, föhn, surf, the rising tide and sheep sliding on ice.
- `src/meadow.rs`: 3D scene. `build_level` rebuilds the garden whenever `Garden::level` changes: the Blender model for `Look::Model`, placeholder shapes for `Look::Shapes`, plants from the world's `Flora`, and the world's backdrop (linen tabletop, mountain scenery, tidal flats or the snow-covered village) and sky. `CameraRig` follows the selected animal on pastures bigger than the screen and stops at the fence; local co-op frames both, Q or LB held shows the whole pasture. The village gardens fit at zoom 1 and keep the camera still.
- `src/snow.rs` fits four sides of each authored snow cap to its neighbours, paints the continuous surface and places the goat’s hoofprints as it uncovers grass.
- `src/menu.rs`: the `Screen` state (Title, Gardens, Settings, Credits, Playing) and the menu screens. Menu UI carries `DespawnOnExit`; the garden stays visible behind it.
- `src/map.rs`: the garden map on the Gardens screen, one page per world (`MapPage`, tabs, Page Up/Down, LB/RB): stops at `SPOTS` along a dotted path, round medallions (the middle of each `assets/ui/gardenN.png`), the sheep marker at the next garden, and the info strip. Pictures not delivered yet are left out (plain ground, plain discs). Illustrations: `assets/ui/map.png`, `assets/ui/map_alm.png`, `assets/ui/map_kueste.png`, `assets/ui/map_winter.png`.
- `src/progress.rs`: the save file (`%APPDATA%\Bleat & Tidy\spielstand.txt`, plain German text): stars and best time per garden, volume, fullscreen; unlocking, recording finished gardens, applying settings.
- `src/hud.rs`: UI bars, pause and finish dialog, colour palette and the shared button and text helpers the menus use. Buttons are `ui_widgets::Button`; clicks arrive as `Activate` events and land in `hud::Clicked`.
- `src/net.rs`: online protocol, plain data with tests: host/guest messages, the garden snapshot, the byte format.
- `src/online.rs`: Steam (steamworks crate): friends-only lobby, invites, peer-to-peer messages, the online session state.
- `src/icon.rs` + `build.rs`: Windows only. build.rs embeds `art/icon.ico` and the product name into the exe, icon.rs shows it in the title bar and taskbar.
- `assets/`: loaded at runtime from the folder next to the exe.
- `art/`: Blender source, generator scripts, icon.

## Things to know

- Garden geometry and gameplay markers live in the same Blender collection. Export saved edits with `art/export_models.py`. The generator scripts seed the original marker positions from `assets/gardens/`. New gardens can start as `Look::Shapes` with a marker-only file. Run `every_garden_is_playable` after layout changes to check the start points, weeds and lawn cells.
- **Finishing:** reaching the goal (weeds gone, `goal` percent mown) shows "Fertig"; the player ends the garden with Enter or keeps mowing. Mowing everything ends it by itself. Stars: done, `time <= par`, clean (`CLEAN_PERCENT` and no flower eaten).
- **Keep rules testable.** New game rules go into `garden.rs` with a unit test that drives `Garden::tick`, no Bevy app needed.
- **Screens are Bevy states** (`menu::Screen`). `actions`, `point_to_walk` and `play` run only in `Screen::Playing`; Steam, the scene and the HUD run always. Leaving the game pauses the garden. An online guest is held in `Playing`, the host picks gardens. In-game pause and finish stay bool fields on `Garden`, because they travel to the guest in snapshots.
- **One click list for everything:** all buttons are `hud::Action` buttons and land in `hud::Clicked`; `actions` drains it while playing, `menu::navigate` in the menus. Menu keys are in `menu::key_actions`.
- **Focus navigation:** menu and dialog buttons carry `AutoDirectionalNavigation`; the first button of a menu has `AutoFocus`, `hud::overlay_focus` focuses the pause/finish dialog. `menu::steer_focus` moves the focus with arrows, d-pad and stick and turns gamepad A/B into clicks; Enter/Space reach the focused button through `ui_widgets`. HUD bar buttons are mouse-only on purpose, so the focus never jumps there.
- **Gamepads:** `pad_animal` decides who a pad steers (solo: the selected animal; co-op: pad 1 sheep, pad 2 goat, a single pad the goat). Buttons: A trick, X switch, Y finish, Start pause, Select co-op, LB held overview; LB/RB turn the map pages.
- **Edge pointers:** `hud::edge_pointers` puts an animal's portrait with an arrow on the screen edge while it is off screen; clicking it selects that animal. A third bubble points to the nearest of the last tufts when none is in view (they glow golden from `meadow::light_leftovers`). They are mouse-only and kept out of `refresh`'s button colouring.
- **Feel:** mown cells show a feathered stripe and regional stubble in the direction of the last bite (`Cell::cut_heading`, in eighths of a turn, shared with the guest). Tufts sway in `meadow::animate`. A finished garden starts `meadow::Celebration`: the crew follows routes to the picnic marker, guests arrive and the camera moves in before the result card appears. The finish dialog waits `CHEER_SECONDS`. Screen changes fade through `menu`'s curtain, which ignores picking so clicks pass.
- **Volumes:** effects are scaled per sound in `sound()` by `Progress::volume`, the music sink follows `Progress::music`; the HUD's sound switch mutes both. `GlobalVolume` is left at 1.
- **Loading:** `loading::check` waits until no `Mesh3d`, material or `ImageNode` asset is still loading and the render world's `PipelineCache` has had nothing to compile for 10 frames, at start and after every garden change. Game input, menus and the garden clock wait for `loading::ready`.
- **Bevy features are opt-in** (`default-features = false`). Add only the features you need. The direct `winit` dependency must stay on the version Bevy uses. The Almabtrieb, Hallig trawler and winter gathering are animated glTF scenes. They need `gltf_animation` and `reflect_auto_register` (scene spawning copies components by reflection and panics on unregistered types).
- **No console window in any build** (`windows_subsystem = "windows"`, debug included). Started from a terminal with `cargo run`, logs and panics still print there. Started by double-click, they are lost.
- **The game is run with `cargo run`**, there is no packaged release on purpose. Profiles: `dev` (no debug info) and `release` (opt-level 2). The C runtime is linked statically via `.cargo/config.toml`.
- **Online co-op is host-authoritative.** The host runs `Garden::tick` and plays the sheep. The guest never ticks: it sends its goat input and commands (`net::ToHost`) and mirrors the host's `net::Snapshot`, ~60 per second. Effects on the guest come from what changed between snapshots. Garden state that players can see must be in the snapshot (level, time, bites or cut heading per cell, weeds, cows, bales, push and ring counters, gull flocks, the snow cover per cell, flags with the open sluice); the guest follows the host into another garden. Bump `net::VERSION` whenever the byte format changes.
- **Steam starts before Bevy** (`online::Steam::init` at the top of `main`), otherwise the overlay and its invite dialog can't hook the window. Without Steam the game runs offline and hides the invite button. `STEAM_APP_ID` is Valve's test app 480 until the game has its own. `cargo run` finds `steam_api64.dll` on its own; an exe started any other way needs the DLL next to it.
- **Frame order** in main.rs: `online::pump` (Steam callbacks, incoming messages) → `menu::steer_focus` → `actions` → `point_to_walk` → `play` → `online::flush` (outgoing messages) → `build_level` → animation → camera (`follow_camera`, `picnic_camera`) → HUD and edge pointers → `overlay_focus`.
- Keep README.md in sync when controls, commands or requirements change.

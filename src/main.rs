// The game never opens a console window on Windows, not even in debug builds.
#![windows_subsystem = "windows"]

mod bot;
mod crew;
mod daylight;
mod garden;
mod grazing;
mod hud;
#[cfg(windows)]
mod icon;
mod layout;
mod level;
mod loading;
mod map;
mod meadow;
mod menu;
mod music;
mod net;
mod online;
mod progress;
mod prompts;
mod snow;
mod summer;
mod visitors;
mod water;

use bevy::{
    audio::Volume, input_focus::directional_navigation::DirectionalNavigationPlugin,
    picking::hover::Hovered, prelude::*, ui::Pressed, ui_widgets::Button, window::PrimaryWindow,
};
use garden::{Garden, Kind};
use menu::Screen;

fn main() {
    // `cargo run --release -- --bot` measures every garden and prints a table, no window.
    if std::env::args().any(|a| a == "--bot") {
        bot::print_report();
        return;
    }
    // Steam has to start before the renderer, see online::Steam::init.
    let steam = online::Steam::init();
    let args: Vec<String> = std::env::args().collect();
    let start = start_garden(args.iter().cloned());
    let progress = progress::Progress {
        unlock_all: args.iter().any(|a| a == "--unlock-all"),
        ..progress::Progress::load()
    };
    let mut app = App::new();
    app.insert_resource(Garden::new(start.unwrap_or_else(|| progress.next_garden())))
        .insert_resource(progress)
        .init_resource::<WalkOrder>()
        .init_resource::<hud::Clicked>()
        .init_resource::<prompts::Device>()
        .init_resource::<meadow::Celebration>()
        .init_resource::<meadow::CameraRig>()
        .add_plugins(
            DefaultPlugins
                .set(AssetPlugin {
                    meta_check: bevy::asset::AssetMetaCheck::Never,
                    ..default()
                })
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "Bleat & Tidy".into(),
                        resolution: (1200, 760).into(),
                        ..default()
                    }),
                    ..default()
                }),
        )
        .init_resource::<hud::StarIcons>()
        // --garden goes straight into the game, otherwise the title screen comes first.
        .insert_state(if start.is_some() {
            Screen::Playing
        } else {
            Screen::Title
        })
        .add_plugins((
            DirectionalNavigationPlugin,
            MaterialPlugin::<daylight::GrassMaterial>::default(),
            MaterialPlugin::<water::WaterLight>::default(),
            MaterialPlugin::<snow::SnowMaterial>::default(),
        ))
        .add_observer(hud::on_activate)
        .add_systems(
            Startup,
            (
                meadow::setup,
                snow::setup,
                summer::setup,
                hud::setup,
                music::start,
            ),
        )
        .add_systems(
            Update,
            (
                online::pump,
                menu::steer_focus.run_if(loading::ready),
                (actions, point_to_walk, play)
                    .run_if(in_state(Screen::Playing))
                    .run_if(loading::ready),
                online::flush,
                meadow::build_level,
                meadow::celebrate,
                meadow::stripes,
                meadow::move_water,
                meadow::animate,
                (
                    meadow::move_animals,
                    meadow::move_cows,
                    meadow::move_lambs,
                    meadow::browse_plants.after(meadow::move_animals),
                ),
                (
                    meadow::roll_bales,
                    meadow::start_procession,
                    meadow::fly_gulls,
                    snow::cover,
                    visitors::animate,
                    meadow::snow_flurry,
                    meadow::spring_weather,
                    summer::animate,
                ),
                meadow::light_leftovers,
                meadow::follow_camera,
                (
                    meadow::picnic_camera,
                    meadow::welcome_guests,
                    meadow::spray_jets,
                ),
                hud::refresh,
                hud::edge_pointers,
                hud::overlay_focus,
            )
                .chain(),
        )
        .add_systems(
            Update,
            (
                meadow::clippings,
                (meadow::attach_candles, daylight::illuminate)
                    .chain()
                    .after(meadow::celebrate),
                water::animate.after(meadow::build_level),
                hud::scale,
                progress::record_finish,
                progress::fullscreen_key,
                progress::apply_settings,
                (prompts::detect, prompts::show).chain(),
                music::follow_settings,
            ),
        );
    menu::install(&mut app);
    map::install(&mut app);
    loading::install(&mut app);
    online::install(&mut app, steam);
    #[cfg(windows)]
    app.add_systems(Update, icon::set_window_icon);
    app.run();
}

/// `cargo run -- --garden 3` starts right in the third garden, handy for trying one out.
fn start_garden(args: impl IntoIterator<Item = String>) -> Option<usize> {
    let mut args = args.into_iter();
    args.find(|a| a == "--garden")?;
    let number = args
        .next()
        .and_then(|n| n.parse::<usize>().ok())
        .unwrap_or(1);
    Some(number.clamp(1, level::levels().len()) - 1)
}

/// Gamepads in the order they were connected.
fn pads<'a>(gamepads: &'a Query<(Entity, &Gamepad)>) -> Vec<&'a Gamepad> {
    let mut list: Vec<_> = gamepads.iter().collect();
    list.sort_by_key(|(entity, _)| *entity);
    list.into_iter().map(|(_, pad)| pad).collect()
}

/// Left stick and d-pad as a walking direction. Pushing the stick halfway walks at half speed.
fn pad_direction(pad: &Gamepad) -> Vec2 {
    let v = pad.left_stick() + pad.dpad();
    Vec2::new(v.x, -v.y).clamp_length_max(1.)
}

/// In co-op the first gamepad steers the sheep and the second the goat. A single gamepad takes
/// the goat, since the keyboard keeps WASD for the sheep. Otherwise every pad steers the
/// selected animal.
fn pad_animal(index: usize, count: usize, coop: bool, active: Kind) -> Kind {
    match (coop, count, index) {
        (false, ..) => active,
        (true, 1, _) => Kind::Goat,
        (true, _, 0) => Kind::Sheep,
        _ => Kind::Goat,
    }
}

#[derive(Resource, Default)]
struct WalkOrder {
    animal: Option<Kind>,
    points: Vec<Vec2>,
}

impl WalkOrder {
    fn clear(&mut self) {
        self.points.clear();
        self.animal = None;
    }
}

#[derive(Resource)]
struct Sounds {
    grass: Handle<AudioSource>,
    berries: Handle<AudioSource>,
    finish: Handle<AudioSource>,
    bleat: Handle<AudioSource>,
    moo: Handle<AudioSource>,
    gulls: Handle<AudioSource>,
    sluice: Handle<AudioSource>,
    roll: Handle<AudioSource>,
    snowball: Handle<AudioSource>,
    scrape: Handle<AudioSource>,
    snowfall: Handle<AudioSource>,
    bell: Handle<AudioSource>,
}

fn sound(commands: &mut Commands, clip: &Handle<AudioSource>, volume: f32) {
    commands.spawn((
        AudioPlayer::new(clip.clone()),
        PlaybackSettings::DESPAWN.with_volume(Volume::Linear(volume)),
    ));
}

#[allow(clippy::too_many_arguments)]
fn actions(
    keys: Res<ButtonInput<KeyCode>>,
    mut garden: ResMut<Garden>,
    mut order: ResMut<WalkOrder>,
    mut clicked: ResMut<hud::Clicked>,
    mut online: ResMut<online::Online>,
    progress: Res<progress::Progress>,
    mut screen: ResMut<NextState<Screen>>,
    gamepads: Query<(Entity, &Gamepad)>,
    sounds: Res<Sounds>,
    mut commands: Commands,
) {
    use hud::Action;
    use net::{Command, ToHost};
    let pads = pads(&gamepads);
    let any_pad = |button| pads.iter().any(|p| p.just_pressed(button));
    // Which animals a gamepad's A button commands this frame.
    let mut pad_trick = [false; 2];
    for (i, pad) in pads.iter().enumerate() {
        if pad.just_pressed(GamepadButton::South) {
            pad_trick[pad_animal(i, pads.len(), garden.coop, garden.active).index()] = true;
        }
    }
    let clicks = std::mem::take(&mut clicked.0);
    let pressed = |action| clicks.contains(&action);
    if pressed(Action::Online) {
        online.toggle = true;
    }
    if pressed(Action::Sound) || keys.just_pressed(KeyCode::KeyM) {
        garden.sound = !garden.sound;
    }
    let pause = (pressed(Action::Pause)
        || keys.just_pressed(KeyCode::Escape)
        || keys.just_pressed(KeyCode::KeyP)
        || any_pad(GamepadButton::Start))
        && !garden.finished;
    let restart = |garden: &Garden| {
        (garden.paused || garden.finished)
            && (pressed(Action::Restart) || keys.just_pressed(KeyCode::KeyR))
    };
    // Space and the on-screen button command the selected animal (the sheep in co-op).
    let trick = keys.just_pressed(KeyCode::Space) || pressed(Action::Trick);
    let finish = keys.just_pressed(KeyCode::Enter)
        || pressed(Action::Finish)
        || any_pad(GamepadButton::North);
    let next_open = |garden: &Garden| progress.unlocked((garden.level + 1) % level::levels().len());
    let next = |garden: &Garden| {
        (garden.paused || garden.finished)
            && next_open(garden)
            && (pressed(Action::Next) || keys.just_pressed(KeyCode::KeyN))
    };
    if let Some(kind) = online.plays() {
        // Online each player keeps their own animal, so no switching and no local co-op.
        garden.active = kind;
        garden.coop = false;
    }
    if online.is_guest() {
        // The host runs the garden; the guest only asks.
        let playing = !garden.paused && !garden.finished;
        for (wanted, command) in [
            (pause, Command::Pause),
            (restart(&garden), Command::Restart),
            (next(&garden), Command::Next),
            (finish && playing, Command::Finish),
            ((trick || pad_trick[1]) && playing, Command::Jump),
        ] {
            if wanted {
                online.outbox.push(ToHost::Command(command));
            }
        }
        if trick || pad_trick[1] {
            order.clear();
        }
        return;
    }
    let mut finished = false;
    for command in std::mem::take(&mut online.commands) {
        match command {
            Command::Jump => garden.command(Kind::Goat),
            Command::Pause if !garden.finished => garden.paused = !garden.paused,
            Command::Restart if garden.paused || garden.finished => garden.reset(),
            Command::Next if (garden.paused || garden.finished) && next_open(&garden) => {
                garden.next_level()
            }
            Command::Finish => finished |= garden.finish(),
            _ => {}
        }
    }
    if pressed(Action::Menu) {
        screen.set(Screen::Title);
    }
    if pressed(Action::Gardens) {
        screen.set(Screen::Gardens);
    }
    if pause {
        garden.paused = !garden.paused;
    }
    if restart(&garden) {
        garden.reset();
        order.clear();
        return;
    }
    if next(&garden) {
        garden.next_level();
        order.clear();
        return;
    }
    if finish {
        finished |= garden.finish();
    }
    if finished && garden.sound {
        sound(&mut commands, &sounds.finish, 0.40 * progress.volume);
    }
    if garden.paused || garden.finished {
        return;
    }
    if let Some(kind) = online.plays() {
        if trick || pad_trick[kind.index()] {
            order.clear();
            garden.command(kind);
        }
        return;
    }
    if pressed(Action::Mode) || keys.just_pressed(KeyCode::F2) || any_pad(GamepadButton::Select) {
        garden.coop = !garden.coop;
        garden.lane = None;
        order.clear();
    }
    if !garden.coop {
        let old = garden.active;
        if keys.just_pressed(KeyCode::Tab) || any_pad(GamepadButton::West) {
            garden.active = old.other();
        }
        if keys.just_pressed(KeyCode::Digit1) || pressed(Action::Sheep) {
            garden.active = Kind::Sheep;
        }
        if keys.just_pressed(KeyCode::Digit2) || pressed(Action::Goat) {
            garden.active = Kind::Goat;
        }
        if garden.active != old {
            order.clear();
            if garden.sound {
                sound(&mut commands, &sounds.bleat, 0.28 * progress.volume);
            }
        }
    }
    let keyboard_kind = if garden.coop {
        Kind::Sheep
    } else {
        garden.active
    };
    let mut wanted = pad_trick;
    wanted[keyboard_kind.index()] |= trick;
    wanted[Kind::Goat.index()] |= garden.coop && keys.just_pressed(KeyCode::ControlRight);
    for kind in [Kind::Sheep, Kind::Goat] {
        if wanted[kind.index()] {
            if kind == garden.active {
                order.clear();
            }
            garden.command(kind);
        }
    }
}

/// How often a held mouse button or finger aims the animal anew.
const FOLLOW_INTERVAL: f32 = 0.1;

/// A click sends the selected animal to that spot. Holding the button (or a finger) keeps it
/// running after the pointer until it is let go.
#[derive(Default)]
struct Pointer {
    held: bool,
    clock: f32,
}

#[allow(clippy::too_many_arguments)]
fn point_to_walk(
    mouse: Res<ButtonInput<MouseButton>>,
    touches: Res<Touches>,
    window: Single<&Window, With<PrimaryWindow>>,
    camera: Single<(&Camera, &GlobalTransform), With<Camera3d>>,
    ui: Query<(&Hovered, Has<Pressed>), With<Button>>,
    time: Res<Time>,
    mut garden: ResMut<Garden>,
    mut order: ResMut<WalkOrder>,
    mut pointer: Local<Pointer>,
) {
    if garden.coop || garden.paused || garden.finished {
        pointer.held = false;
        return;
    }
    let over_ui = ui.iter().any(|(h, p)| h.get() || p);
    let started = (mouse.just_pressed(MouseButton::Left) || touches.any_just_pressed()) && !over_ui;
    if started {
        pointer.held = true;
        pointer.clock = 0.;
    }
    let holding = mouse.pressed(MouseButton::Left) || touches.iter().next().is_some();
    pointer.held &= holding;
    if !pointer.held {
        return;
    }
    pointer.clock -= time.delta_secs();
    if pointer.clock > 0. {
        return;
    }
    pointer.clock = FOLLOW_INTERVAL;
    let position = touches
        .iter()
        .next()
        .map(|t| t.position())
        .or_else(|| window.cursor_position());
    let Some(position) = position else {
        return;
    };
    let (cam, transform) = *camera;
    let Ok(ray) = cam.viewport_to_world(transform, position) else {
        return;
    };
    let Some(distance) = ray.intersect_plane(Vec3::ZERO, InfinitePlane3d::new(Vec3::Y)) else {
        return;
    };
    let hit = Vec2::new(ray.get_point(distance).x, ray.get_point(distance).z);
    // A click just past the fence still counts, further out it doesn't.
    let half = garden.level().half;
    if hit.abs().cmpgt(half + 0.4).any() {
        return;
    }
    let target = hit.clamp(-half + 0.03, half - 0.03);
    order.animal = Some(garden.active);
    // The sheep walks round the flowerbeds where it can.
    order.points = garden.walk_route(garden.active, target);
    if garden.active == Kind::Sheep {
        garden.lane = None;
    }
}

fn direction(keys: &ButtonInput<KeyCode>, controls: [KeyCode; 4]) -> Vec2 {
    let [left, right, up, down] = controls.map(|k| keys.pressed(k) as i32);
    Vec2::new((right - left) as f32, (down - up) as f32).normalize_or_zero()
}

// Bevy systems take one parameter per resource or query they touch.
#[allow(clippy::too_many_arguments)]
fn play(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mut garden: ResMut<Garden>,
    mut order: ResMut<WalkOrder>,
    mut online: ResMut<online::Online>,
    gamepads: Query<(Entity, &Gamepad)>,
    progress: Res<progress::Progress>,
    feedback: (Res<Sounds>, Res<meadow::Effects>),
    mut commands: Commands,
    mut next_rustle: Local<f32>,
    mut heard: Local<(usize, u32, u32, bool)>,
    mut next_scrape: Local<f32>,
    mut snowfall_heard: Local<Option<(usize, u32)>>,
    mut rain_heard: Local<bool>,
    mut summer_heard: Local<(usize, usize, f32)>,
) {
    use KeyCode::*;
    let (sounds, art) = feedback;
    // Bale pushes and bell rings come from the button (or the host's snapshot): count them.
    let counts = (garden.level, garden.pushes, garden.rings, garden.drained);
    if counts.0 == heard.0 && garden.sound {
        if counts.3 && !heard.3 {
            sound(&mut commands, &sounds.sluice, 0.49 * progress.volume);
        }
        if counts.1 > heard.1 {
            let roll = if garden.level().world == level::World::Winter {
                &sounds.snowball
            } else {
                &sounds.roll
            };
            sound(&mut commands, roll, 0.45 * progress.volume);
        }
        if counts.2 > heard.2 {
            sound(&mut commands, &sounds.bell, 0.4 * progress.volume);
        }
    }
    *heard = counts;
    let wasd = direction(&keys, [KeyA, KeyD, KeyW, KeyS]);
    let arrows = direction(&keys, [ArrowLeft, ArrowRight, ArrowUp, ArrowDown]);
    // What the gamepads ask of each animal.
    let pads = pads(&gamepads);
    let mut pad_steer = [Vec2::ZERO; 2];
    for (i, pad) in pads.iter().enumerate() {
        let kind = pad_animal(i, pads.len(), garden.coop, garden.active);
        pad_steer[kind.index()] += pad_direction(pad);
    }
    let dt = time.delta_secs().min(0.25);
    let harvested = if online.is_guest() {
        let goat = ((wasd + arrows).normalize_or_zero() + pad_steer[Kind::Goat.index()])
            .clamp_length_max(1.);
        steer_for_host(&garden, &mut order, &mut online, goat);
        online
            .take_snapshot()
            .map(|snapshot| snapshot.apply(&mut garden))
            .unwrap_or_default()
    } else if garden.finished || garden.paused {
        return;
    } else {
        let active = garden.active.index();
        let mut manual = [Vec2::ZERO; 2];
        if garden.coop {
            manual = [wasd, arrows];
        } else {
            manual[active] = (wasd + arrows).normalize_or_zero();
        }
        for (steer, pad) in manual.iter_mut().zip(pad_steer) {
            *steer = (*steer + pad).clamp_length_max(1.);
        }
        if manual[active] != Vec2::ZERO {
            order.clear();
        }
        if online.plays() == Some(Kind::Sheep) {
            manual[Kind::Goat.index()] = online.goat_input;
        }
        step(&mut garden, &mut order, manual, dt)
    };
    *next_rustle -= dt;
    if let Some(pos) = harvested.grass {
        meadow::scatter(
            &mut commands,
            &art,
            Vec3::new(pos.x, 0., pos.y),
            meadow::Chip::Grass,
        );
        if garden.sound && *next_rustle <= 0. {
            sound(&mut commands, &sounds.grass, 0.20 * progress.volume);
            *next_rustle = 0.17;
        }
    }
    *next_scrape -= dt;
    if let Some(period) = garden.level().snowfall {
        let cycle = (garden.time / period).floor() as u32;
        let heard = (garden.level, cycle + u32::from(garden.snow_soon()));
        if garden.snow_soon() || harvested.snowfall {
            if *snowfall_heard != Some(heard) && garden.sound {
                sound(&mut commands, &sounds.snowfall, 0.34 * progress.volume);
            }
            *snowfall_heard = Some(heard);
        } else if garden.time < period * 0.5 {
            *snowfall_heard = None;
        }
    }
    if let Some(pos) = harvested.snow {
        if garden.sound && *next_scrape <= 0. {
            sound(&mut commands, &sounds.scrape, 0.33 * progress.volume);
            *next_scrape = 0.23;
        }
        meadow::scatter(
            &mut commands,
            &art,
            Vec3::new(pos.x, 0., pos.y),
            meadow::Chip::Snow,
        );
    }
    if let Some(index) = harvested.flower {
        let pos = garden.cells[index].pos;
        meadow::scatter(
            &mut commands,
            &art,
            Vec3::new(pos.x, 0., pos.y),
            meadow::Chip::Blossom(meadow::blossom_index(&garden, index)),
        );
    }
    // The spring has no sounds of its own yet: the sheep's bleat and the sluice stand in.
    if let Some(pos) = harvested.lamb {
        // A puff of wool.
        meadow::scatter(
            &mut commands,
            &art,
            Vec3::new(pos.x, 0.3, pos.y),
            meadow::Chip::Snow,
        );
        if garden.sound {
            sound(&mut commands, &sounds.bleat, 0.22 * progress.volume);
        }
    }
    if let Some(pos) = harvested.sown {
        meadow::scatter(
            &mut commands,
            &art,
            Vec3::new(pos.x, 0.2, pos.y),
            meadow::Chip::Snow,
        );
    }
    // The summer has no sounds of its own yet: the closest ones stand in (zeichnen.md, 63).
    let hanging = (garden.cherries.iter())
        .filter(|c| c.state == garden::CherryState::Hanging)
        .count();
    let (level_heard, hanging_heard, prick_wait) = *summer_heard;
    if level_heard == garden.level && hanging < hanging_heard && garden.sound {
        sound(&mut commands, &sounds.berries, 0.32 * progress.volume);
    }
    let mut prick_wait = (prick_wait - dt).max(0.);
    if prick_wait <= 0.
        && let Some(mouth) = garden.pricked()
    {
        meadow::scatter(
            &mut commands,
            &art,
            Vec3::new(mouth.x, 0.1, mouth.y),
            meadow::Chip::Grass,
        );
        if garden.sound {
            sound(&mut commands, &sounds.bleat, 0.12 * progress.volume);
        }
        prick_wait = 2.;
    }
    *summer_heard = (garden.level, hanging, prick_wait);
    if let Some(pos) = harvested.trim {
        meadow::scatter(
            &mut commands,
            &art,
            Vec3::new(pos.x, 0., pos.y),
            meadow::Chip::Thorn,
        );
        if garden.sound && *next_rustle <= 0. {
            sound(&mut commands, &sounds.berries, 0.16 * progress.volume);
            *next_rustle = 0.17;
        }
    }
    if harvested.cherry.is_some() && garden.sound {
        sound(&mut commands, &sounds.grass, 0.3 * progress.volume);
    }
    if let Some((_, open)) = harvested.creak
        && garden.sound
    {
        let (clip, volume) = if open {
            (&sounds.roll, 0.3)
        } else {
            (&sounds.bell, 0.12)
        };
        sound(&mut commands, clip, volume * progress.volume);
    }
    if harvested.seesaw.is_some() && garden.sound {
        sound(&mut commands, &sounds.snowball, 0.35 * progress.volume);
    }
    if harvested.launch.is_some() && garden.sound {
        sound(&mut commands, &sounds.bleat, 0.3 * progress.volume);
    }
    if harvested.landed.is_some() && garden.sound {
        sound(&mut commands, &sounds.roll, 0.2 * progress.volume);
    }
    let raining = garden.raining() && !garden.finished;
    if raining && !*rain_heard && garden.sound {
        sound(&mut commands, &sounds.sluice, 0.2 * progress.volume);
    }
    *rain_heard = raining;
    if harvested.weed.is_some() && garden.sound {
        sound(&mut commands, &sounds.berries, 0.32 * progress.volume);
    }
    if harvested.gulls.is_some() && garden.sound {
        sound(&mut commands, &sounds.gulls, 0.31 * progress.volume);
    }
    if harvested.moo.is_some() && garden.sound {
        sound(&mut commands, &sounds.moo, 0.34 * progress.volume);
    }
    if harvested.won && garden.sound {
        sound(&mut commands, &sounds.finish, 0.40 * progress.volume);
    }
}

/// Advances the garden in small steps and steers the selected animal along its walk order.
fn step(garden: &mut Garden, order: &mut WalkOrder, manual: [Vec2; 2], dt: f32) -> garden::Harvest {
    let active = garden.active.index();
    let steps = (dt * 30.0).ceil().max(1.0) as usize;
    let step = dt / steps as f32;
    let mut harvested = garden::Harvest::default();
    for _ in 0..steps {
        let mut input = manual;
        let before = garden.animals[active].pos;
        if order.animal == Some(garden.active)
            && let Some(&next) = order.points.last()
        {
            let offset = next - before;
            if offset.length() < 0.14 {
                order.points.pop();
            } else {
                input[active] = offset.normalize();
            }
        }
        let bite = garden.tick(step, input[0], input[1]);
        harvested.grass = bite.grass.or(harvested.grass);
        harvested.flower = bite.flower.or(harvested.flower);
        harvested.weed = bite.weed.or(harvested.weed);
        harvested.moo = bite.moo.or(harvested.moo);
        harvested.gulls = bite.gulls.or(harvested.gulls);
        harvested.snow = bite.snow.or(harvested.snow);
        harvested.snowfall |= bite.snowfall;
        harvested.lamb = bite.lamb.or(harvested.lamb);
        harvested.sown = bite.sown.or(harvested.sown);
        harvested.grown |= bite.grown;
        harvested.cherry = bite.cherry.or(harvested.cherry);
        harvested.trim = bite.trim.or(harvested.trim);
        harvested.creak = bite.creak.or(harvested.creak);
        harvested.seesaw = bite.seesaw.or(harvested.seesaw);
        harvested.launch = bite.launch.or(harvested.launch);
        harvested.landed = bite.landed.or(harvested.landed);
        harvested.won |= bite.won;
        if !order.points.is_empty()
            && input[active] != Vec2::ZERO
            && before.distance(garden.animals[active].pos) < step * 0.08
        {
            order.clear();
        }
    }
    harvested
}

/// Online guest: sends the goat's direction to the host, from the keys or the clicked route.
fn steer_for_host(garden: &Garden, order: &mut WalkOrder, online: &mut online::Online, keys: Vec2) {
    if garden.paused || garden.finished {
        return;
    }
    let mut goat = keys;
    if goat != Vec2::ZERO {
        order.clear();
    } else if order.animal == Some(Kind::Goat)
        && let Some(&next) = order.points.last()
    {
        let offset = next - garden.animals[Kind::Goat.index()].pos;
        if offset.length() < 0.14 {
            order.points.pop();
        } else {
            goat = offset.normalize();
        }
    }
    online.outbox.push(net::ToHost::Input { goat });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gamepads_get_their_animal() {
        // Alone every pad steers the selected animal.
        assert_eq!(pad_animal(1, 2, false, Kind::Goat), Kind::Goat);
        // In co-op one pad joins the keyboard as the goat, two pads split the animals.
        assert_eq!(pad_animal(0, 1, true, Kind::Sheep), Kind::Goat);
        assert_eq!(pad_animal(0, 2, true, Kind::Goat), Kind::Sheep);
        assert_eq!(pad_animal(1, 2, true, Kind::Sheep), Kind::Goat);
    }

    #[test]
    fn the_start_garden_comes_from_the_command_line() {
        let args = |line: &str| {
            line.split_whitespace()
                .map(String::from)
                .collect::<Vec<_>>()
        };
        assert_eq!(start_garden(args("game.exe")), None);
        assert_eq!(start_garden(args("game.exe --garden 3")), Some(2));
        assert_eq!(
            start_garden(args("game.exe --garden 99")),
            Some(level::levels().len() - 1)
        );
        assert_eq!(start_garden(args("game.exe --garden zwei")), Some(0));
    }
}

// The game never opens a console window on Windows, not even in debug builds.
#![windows_subsystem = "windows"]

mod garden;
mod hud;
#[cfg(windows)]
mod icon;
mod layout;
mod level;
mod meadow;
mod menu;
mod net;
mod online;
mod progress;

use bevy::{
    audio::Volume, picking::hover::Hovered, prelude::*, ui::Pressed, ui_widgets::Button,
    window::PrimaryWindow,
};
use garden::{Garden, Kind};
use menu::Screen;

fn main() {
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
        .add_observer(hud::on_activate)
        .add_systems(Startup, (meadow::setup, hud::setup))
        .add_systems(
            Update,
            (
                online::pump,
                (actions, point_to_walk, play).run_if(in_state(Screen::Playing)),
                online::flush,
                meadow::build_level,
                meadow::animate,
                hud::refresh,
            )
                .chain(),
        )
        .add_systems(
            Update,
            (
                meadow::clippings,
                hud::scale,
                progress::record_finish,
                progress::fullscreen_key,
                progress::apply_settings,
            ),
        );
    menu::install(&mut app);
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
    sounds: Res<Sounds>,
    mut commands: Commands,
) {
    use hud::Action;
    use net::{Command, ToHost};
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
        || keys.just_pressed(KeyCode::KeyP))
        && !garden.finished;
    let restart = |garden: &Garden| {
        (garden.paused || garden.finished)
            && (pressed(Action::Restart) || keys.just_pressed(KeyCode::KeyR))
    };
    let trick = keys.just_pressed(KeyCode::Space) || pressed(Action::Trick);
    let finish = keys.just_pressed(KeyCode::Enter) || pressed(Action::Finish);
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
            (trick && playing, Command::Jump),
        ] {
            if wanted {
                online.outbox.push(ToHost::Command(command));
            }
        }
        if trick {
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
        sound(&mut commands, &sounds.finish, 0.40);
    }
    if garden.paused || garden.finished {
        return;
    }
    if let Some(kind) = online.plays() {
        if trick {
            order.clear();
            garden.command(kind);
        }
        return;
    }
    if pressed(Action::Mode) || keys.just_pressed(KeyCode::F2) {
        garden.coop = !garden.coop;
        garden.lane = None;
        order.clear();
    }
    if !garden.coop {
        let old = garden.active;
        if keys.just_pressed(KeyCode::Tab) {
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
                sound(&mut commands, &sounds.bleat, 0.28);
            }
        }
    }
    if trick {
        let kind = if garden.coop {
            Kind::Sheep
        } else {
            garden.active
        };
        order.clear();
        garden.command(kind);
    }
    if garden.coop && keys.just_pressed(KeyCode::ControlRight) {
        garden.command(Kind::Goat);
    }
}

fn point_to_walk(
    mouse: Res<ButtonInput<MouseButton>>,
    touches: Res<Touches>,
    window: Single<&Window, With<PrimaryWindow>>,
    camera: Single<(&Camera, &GlobalTransform), With<Camera3d>>,
    ui: Query<(&Hovered, Has<Pressed>), With<Button>>,
    mut garden: ResMut<Garden>,
    mut order: ResMut<WalkOrder>,
) {
    if garden.coop || garden.paused || garden.finished || ui.iter().any(|(h, p)| h.get() || p) {
        return;
    }
    let position = touches
        .iter_just_pressed()
        .next()
        .map(|t| t.position())
        .or_else(|| {
            if mouse.just_pressed(MouseButton::Left) {
                window.cursor_position()
            } else {
                None
            }
        });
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
    let hit = ray.get_point(distance);
    if hit.x.abs() > 10.1 || hit.z.abs() > 5.85 {
        return;
    }
    let target = Vec2::new(hit.x, hit.z).clamp(Vec2::new(-9.65, -5.43), Vec2::new(9.65, 5.43));
    order.animal = Some(garden.active);
    order.points = garden.route_to(garden.active, target);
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
    feedback: (Res<Sounds>, Res<meadow::Effects>),
    mut commands: Commands,
    mut next_rustle: Local<f32>,
) {
    use KeyCode::*;
    let (sounds, art) = feedback;
    let wasd = direction(&keys, [KeyA, KeyD, KeyW, KeyS]);
    let arrows = direction(&keys, [ArrowLeft, ArrowRight, ArrowUp, ArrowDown]);
    let dt = time.delta_secs().min(0.25);
    let harvested = if online.is_guest() {
        let keys = (wasd + arrows).normalize_or_zero();
        steer_for_host(&garden, &mut order, &mut online, keys);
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
            if manual[active] != Vec2::ZERO {
                order.clear();
            }
        }
        if online.plays() == Some(Kind::Sheep) {
            manual[Kind::Goat.index()] = online.goat_input;
        }
        step(&mut garden, &mut order, manual, dt)
    };
    *next_rustle -= dt;
    if let Some(pos) = harvested.grass {
        meadow::scatter(&mut commands, &art, pos, meadow::Chip::Grass);
        if garden.sound && *next_rustle <= 0. {
            sound(&mut commands, &sounds.grass, 0.20);
            *next_rustle = 0.17;
        }
    }
    if let Some(pos) = harvested.flower {
        meadow::scatter(&mut commands, &art, pos, meadow::Chip::Petal);
    }
    if let Some(pos) = harvested.weed {
        meadow::scatter(&mut commands, &art, pos, meadow::Chip::Berry);
        if garden.sound {
            sound(&mut commands, &sounds.berries, 0.32);
        }
    }
    if harvested.won && garden.sound {
        sound(&mut commands, &sounds.finish, 0.40);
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

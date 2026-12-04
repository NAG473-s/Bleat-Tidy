//! The screens around the game: title, garden choice, settings and credits. The current
//! garden stays visible behind them.

use crate::{
    garden::Garden,
    hud::{
        Action, GOLD, INK, LINE, MUTED, PAPER, button, button_node, column, paper_shadow,
        text_label,
    },
    map::MapPage,
    online::Online,
    progress::Progress,
    prompts::{Glyph, prompt},
};
use bevy::{
    input_focus::AutoFocus,
    math::CompassOctant,
    prelude::*,
    ui::auto_directional_navigation::{AutoDirectionalNavigation, AutoDirectionalNavigator},
};

#[derive(States, Clone, Copy, Default, PartialEq, Eq, Hash, Debug)]
pub enum Screen {
    #[default]
    Title,
    Gardens,
    Settings,
    Credits,
    Playing,
}

/// Text on a menu screen that follows the settings.
#[derive(Component, Clone, Copy)]
enum MenuLabel {
    Volume,
    Music,
    Fullscreen,
}

pub(crate) struct Fonts {
    pub(crate) title: Handle<Font>,
    pub(crate) body: Handle<Font>,
}

impl FromWorld for Fonts {
    fn from_world(world: &mut World) -> Self {
        let assets = world.resource::<AssetServer>();
        Self {
            title: assets.load("fonts/DMSerifText-Regular.ttf"),
            body: assets.load("fonts/Barlow-Medium.ttf"),
        }
    }
}

pub fn install(app: &mut App) {
    app.add_systems(OnEnter(Screen::Title), title)
        .add_systems(OnEnter(Screen::Settings), settings)
        .add_systems(OnEnter(Screen::Credits), credits)
        .add_systems(OnExit(Screen::Playing), pause_on_leave)
        .add_systems(Startup, spawn_curtain)
        .add_systems(
            Update,
            (
                navigate
                    .run_if(not(in_state(Screen::Playing)))
                    .run_if(crate::loading::ready)
                    .after(steer_focus),
                refresh_labels.run_if(in_state(Screen::Settings)),
                keep_guest_playing,
                fade_curtain,
            ),
        );
}

/// A full-window backdrop with a centred card, removed when the screen is left.
pub(crate) fn backdrop(commands: &mut Commands, which: Screen, width: f32) -> Entity {
    let mut page = Node {
        width: px(width),
        padding: UiRect::all(px(24)),
        align_items: AlignItems::Center,
        border: UiRect::new(px(2), px(2), px(5), px(2)),
        border_radius: BorderRadius::all(px(9)),
        ..column(12.)
    };
    if which == Screen::Title {
        page.flex_direction = FlexDirection::Row;
        page.height = px(488);
        page.padding = UiRect::all(px(5));
        page.border = UiRect::all(px(2));
    }
    let card = commands
        .spawn((
            page,
            BackgroundColor(PAPER),
            BorderColor::all(GOLD),
            paper_shadow(),
        ))
        .id();
    commands
        .spawn((
            DespawnOnExit(which),
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            GlobalZIndex(20),
            BackgroundColor(Color::srgba(0.10, 0.17, 0.135, 0.62)),
        ))
        .add_child(card);
    card
}

/// A menu button that arrow keys and gamepads can reach. The first one of a screen gets the
/// focus, so Enter or A works right away.
pub(crate) fn menu_button(
    p: &mut ChildSpawnerCommands,
    fonts: &Fonts,
    action: Action,
    name: &str,
    width: f32,
    first: bool,
) {
    let mut b = p.spawn((button(action), AutoDirectionalNavigation::default()));
    b.insert(Node {
        width: px(width),
        height: px(if action == Action::Continue { 47 } else { 38 }),
        ..button_node()
    })
    .with_children(|p| {
        let (font, size, colour) = if action == Action::Continue {
            (&fonts.title, 23., PAPER)
        } else {
            (&fonts.body, 18., INK)
        };
        p.spawn(text_label(name, font, size, colour));
    });
    if first {
        b.insert(AutoFocus);
    }
}

fn title(
    mut commands: Commands,
    assets: Res<AssetServer>,
    fonts: Local<Fonts>,
    garden: Res<Garden>,
    progress: Res<Progress>,
) {
    let card = backdrop(&mut commands, Screen::Title, 784.);
    let in_progress = garden.time > 0. && !garden.finished;
    let play = if in_progress || progress.played() {
        "Weiterspielen"
    } else {
        "Spielen"
    };
    commands.entity(card).with_children(|p| {
        p.spawn((
            ImageNode::new(assets.load("ui/garden_cover.png")),
            AccessibleLabel::new("Schaf und Ziege auf der Obstwiese"),
            Node {
                height: percent(100),
                aspect_ratio: Some(2. / 3.),
                flex_shrink: 0.,
                ..default()
            },
        ));
        p.spawn((
            Node {
                width: px(3),
                height: percent(100),
                ..default()
            },
            BackgroundColor(GOLD),
        ));
        p.spawn(Node {
            flex_grow: 1.,
            align_items: AlignItems::Center,
            ..column(9.)
        })
        .with_children(|p| {
            p.spawn((
                ImageNode::new(assets.load("ui/logo.png")),
                AccessibleLabel::new("Bleat & Tidy"),
                Node {
                    width: px(329),
                    aspect_ratio: Some(3.),
                    ..default()
                },
            ));
            p.spawn(text_label(
                "Gartenpflege mit Schaf und Ziege",
                &fonts.title,
                20.,
                INK,
            ));
            p.spawn(Node {
                margin: UiRect::vertical(px(5)),
                align_items: AlignItems::Center,
                ..column(7.)
            })
            .with_children(|p| {
                menu_button(p, &fonts, Action::Continue, play, 262., true);
                menu_button(p, &fonts, Action::Gardens, "Gärten", 262., false);
                menu_button(p, &fonts, Action::Settings, "Einstellungen", 262., false);
                menu_button(p, &fonts, Action::Credits, "Abspann", 262., false);
                menu_button(p, &fonts, Action::Quit, "Beenden", 262., false);
            });
            hints(
                p,
                &fonts,
                &[(Glyph::Navigate, "Wählen"), (Glyph::Confirm, "Bestätigen")],
            );
        });
    });
}

/// A row of button prompts with what they do, shown under a menu.
pub(crate) fn hints(p: &mut ChildSpawnerCommands, fonts: &Fonts, items: &[(Glyph, &str)]) {
    p.spawn(Node {
        align_items: AlignItems::Center,
        column_gap: px(6),
        margin: UiRect::top(px(4)),
        ..default()
    })
    .with_children(|p| {
        for (i, (glyph, what)) in items.iter().enumerate() {
            if i > 0 {
                p.spawn(Node {
                    width: px(14),
                    ..default()
                });
            }
            p.spawn(prompt(*glyph, 26.));
            p.spawn(text_label(what, &fonts.body, 15., MUTED));
        }
    });
}

/// The keyboard way through the menus: what each key does on which screen.
fn key_actions(screen: Screen, keys: &ButtonInput<KeyCode>, page: &MapPage) -> Vec<Action> {
    let mut actions = Vec::new();
    let mut on = |key: KeyCode, action: Action| {
        if keys.just_pressed(key) {
            actions.push(action);
        }
    };
    match screen {
        // Enter and Space work on the focused button by themselves.
        Screen::Title => {
            on(KeyCode::KeyG, Action::Gardens);
            on(KeyCode::KeyE, Action::Settings);
            on(KeyCode::KeyA, Action::Credits);
        }
        Screen::Gardens => {
            // The digits count the gardens of the page shown.
            let digits = [
                KeyCode::Digit1,
                KeyCode::Digit2,
                KeyCode::Digit3,
                KeyCode::Digit4,
                KeyCode::Digit5,
                KeyCode::Digit6,
                KeyCode::Digit7,
                KeyCode::Digit8,
                KeyCode::Digit9,
            ];
            for (key, garden) in digits.into_iter().zip(page.0.gardens()) {
                on(key, Action::Play(garden));
            }
            on(KeyCode::PageUp, Action::World(page.0.beside(false)));
            on(KeyCode::PageDown, Action::World(page.0.beside(true)));
        }
        Screen::Settings | Screen::Credits | Screen::Playing => {}
    }
    if screen != Screen::Title {
        on(KeyCode::Escape, Action::Back);
    }
    actions
}

fn settings(mut commands: Commands, fonts: Local<Fonts>) {
    let card = backdrop(&mut commands, Screen::Settings, 460.);
    commands.entity(card).with_children(|p| {
        p.spawn(text_label("Einstellungen", &fonts.title, 44., INK));
        let row = || Node {
            width: percent(100),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::SpaceBetween,
            padding: UiRect::axes(px(10), px(6)),
            border: UiRect::bottom(px(1)),
            ..default()
        };
        for (name, down, label, up, first) in [
            (
                "Effekte",
                Action::VolumeDown,
                MenuLabel::Volume,
                Action::VolumeUp,
                true,
            ),
            (
                "Musik",
                Action::MusicDown,
                MenuLabel::Music,
                Action::MusicUp,
                false,
            ),
        ] {
            p.spawn((row(), BorderColor::all(LINE))).with_children(|p| {
                p.spawn(text_label(name, &fonts.body, 19., INK));
                p.spawn(Node {
                    align_items: AlignItems::Center,
                    column_gap: px(10),
                    ..default()
                })
                .with_children(|p| {
                    menu_button(p, &fonts, down, "−", 44., false);
                    p.spawn((label, text_label("", &fonts.body, 19., INK)));
                    menu_button(p, &fonts, up, "+", 44., first);
                });
            });
        }
        p.spawn((row(), BorderColor::all(LINE))).with_children(|p| {
            p.spawn(text_label("Vollbild", &fonts.body, 19., INK));
            p.spawn((
                button(Action::Fullscreen),
                AutoDirectionalNavigation::default(),
            ))
            .insert(Node {
                width: px(110),
                ..button_node()
            })
            .with_children(|p| {
                p.spawn((MenuLabel::Fullscreen, text_label("", &fonts.body, 18., INK)));
            });
        });
        p.spawn(text_label(
            "F11 schaltet jederzeit zwischen Fenster und Vollbild um.",
            &fonts.body,
            15.,
            MUTED,
        ));
        menu_button(p, &fonts, Action::Back, "Zurück", 200., false);
        hints(
            p,
            &fonts,
            &[(Glyph::Navigate, "Wählen"), (Glyph::Confirm, "Ändern")],
        );
    });
}

fn credits(mut commands: Commands, fonts: Local<Fonts>) {
    let card = backdrop(&mut commands, Screen::Credits, 520.);
    commands.entity(card).with_children(|p| {
        p.spawn(text_label("Abspann", &fonts.title, 44., INK));
        for (heading, line) in [
            ("Spiel", "Bleat & Tidy, gebaut mit Rust und Bevy"),
            ("Modelle", "Blender"),
            ("Musik", "Gartenweise · Zwei Fassungen im Sechsachteltakt"),
            (
                "Schriften",
                "DM Serif Text und Barlow, SIL Open Font License",
            ),
            ("Online-Koop", "Steamworks"),
            ("Tastensymbole", "Kenney (kenney.nl), CC0"),
        ] {
            p.spawn(Node {
                align_items: AlignItems::Center,
                ..column(2.)
            })
            .with_children(|p| {
                p.spawn(text_label(heading, &fonts.body, 14., MUTED));
                p.spawn(text_label(line, &fonts.body, 18., INK));
            });
        }
        p.spawn(text_label("Danke fürs Spielen!", &fonts.title, 24., INK));
        menu_button(p, &fonts, Action::Back, "Zurück", 200., true);
    });
}

fn refresh_labels(progress: Res<Progress>, mut labels: Query<(&MenuLabel, &mut Text)>) {
    for (label, mut text) in &mut labels {
        let value = match label {
            MenuLabel::Volume => format!("{:>3} %", (progress.volume * 100.).round() as u32),
            MenuLabel::Music => format!("{:>3} %", (progress.music * 100.).round() as u32),
            MenuLabel::Fullscreen => if progress.fullscreen { "An" } else { "Aus" }.into(),
        };
        if text.0 != value {
            text.0 = value;
        }
    }
}

/// Handles the menu buttons and Esc on every screen except the game itself.
#[allow(clippy::too_many_arguments)]
fn navigate(
    keys: Res<ButtonInput<KeyCode>>,
    mut clicked: ResMut<crate::hud::Clicked>,
    screen: Res<State<Screen>>,
    mut next: ResMut<NextState<Screen>>,
    mut garden: ResMut<Garden>,
    mut progress: ResMut<Progress>,
    mut page: ResMut<MapPage>,
    mut exit: MessageWriter<AppExit>,
) {
    let mut actions = std::mem::take(&mut clicked.0);
    actions.extend(key_actions(*screen.get(), &keys, &page));
    for action in actions {
        match action {
            Action::Continue => {
                if garden.time == 0. || garden.finished {
                    garden.switch_level(progress.next_garden());
                }
                next.set(Screen::Playing);
            }
            Action::Play(i) if progress.unlocked(i) => {
                garden.switch_level(i);
                next.set(Screen::Playing);
            }
            Action::Gardens => next.set(Screen::Gardens),
            Action::World(world) => {
                page.set_if_neq(MapPage(world));
            }
            Action::Settings => next.set(Screen::Settings),
            Action::Credits => next.set(Screen::Credits),
            Action::Back => next.set(Screen::Title),
            Action::Quit => {
                exit.write(AppExit::Success);
            }
            Action::VolumeDown | Action::VolumeUp | Action::MusicDown | Action::MusicUp => {
                let up = matches!(action, Action::VolumeUp | Action::MusicUp);
                let step = if up { 0.1 } else { -0.1 };
                let setting = if matches!(action, Action::MusicDown | Action::MusicUp) {
                    &mut progress.music
                } else {
                    &mut progress.volume
                };
                *setting = ((*setting + step) * 10.).round().clamp(0., 10.) / 10.;
                progress.save();
            }
            Action::Fullscreen => {
                progress.fullscreen = !progress.fullscreen;
                progress.save();
            }
            _ => {}
        }
    }
}

/// Arrow keys, the d-pad and the left stick move the focus between buttons in the menus and in
/// the pause and finish dialogs. A presses the focused button, B goes back or resumes.
#[allow(clippy::too_many_arguments)]
pub fn steer_focus(
    keys: Res<ButtonInput<KeyCode>>,
    gamepads: Query<&Gamepad>,
    screen: Res<State<Screen>>,
    garden: Res<Garden>,
    page: Res<MapPage>,
    actions: Query<&Action>,
    mut navigator: AutoDirectionalNavigator,
    mut clicked: ResMut<crate::hud::Clicked>,
    mut stick_ready: Local<bool>,
) {
    let menu = *screen.get() != Screen::Playing;
    let dialog = !menu && (garden.paused || garden.finished);
    if !menu && !dialog {
        return;
    }
    let mut way = None;
    for (key, octant) in [
        (KeyCode::ArrowUp, CompassOctant::North),
        (KeyCode::ArrowDown, CompassOctant::South),
        (KeyCode::ArrowLeft, CompassOctant::West),
        (KeyCode::ArrowRight, CompassOctant::East),
    ] {
        if keys.just_pressed(key) {
            way = Some(octant);
        }
    }
    let mut press = false;
    let mut back = false;
    for pad in &gamepads {
        for (button, octant) in [
            (GamepadButton::DPadUp, CompassOctant::North),
            (GamepadButton::DPadDown, CompassOctant::South),
            (GamepadButton::DPadLeft, CompassOctant::West),
            (GamepadButton::DPadRight, CompassOctant::East),
        ] {
            if pad.just_pressed(button) {
                way = Some(octant);
            }
        }
        // The stick moves one step per push, not one per frame.
        let stick = pad.left_stick();
        if stick.length() > 0.6 && *stick_ready {
            *stick_ready = false;
            way = Some(if stick.x.abs() > stick.y.abs() {
                if stick.x > 0. {
                    CompassOctant::East
                } else {
                    CompassOctant::West
                }
            } else if stick.y > 0. {
                CompassOctant::North
            } else {
                CompassOctant::South
            });
        } else if stick.length() < 0.3 {
            *stick_ready = true;
        }
        press |= pad.just_pressed(GamepadButton::South);
        back |= pad.just_pressed(GamepadButton::East);
        // The bumpers turn the pages of the garden map.
        if *screen.get() == Screen::Gardens {
            for (button, right) in [
                (GamepadButton::LeftTrigger, false),
                (GamepadButton::RightTrigger, true),
            ] {
                if pad.just_pressed(button) {
                    clicked.0.push(Action::World(page.0.beside(right)));
                }
            }
        }
    }
    if let Some(way) = way {
        let _ = navigator.navigate(way);
    }
    if press
        && let Some(focused) = navigator.input_focus()
        && let Ok(action) = actions.get(focused)
    {
        clicked.0.push(*action);
    }
    if back {
        if menu {
            clicked.0.push(Action::Back);
        } else if garden.paused && !garden.finished {
            clicked.0.push(Action::Pause);
        }
    }
}

/// A veil of paper over the window that fades out after every change of screen.
#[derive(Component)]
struct Curtain;

const CURTAIN_SECONDS: f32 = 0.3;

fn spawn_curtain(mut commands: Commands) {
    commands.spawn((
        Curtain,
        Node {
            display: Display::None,
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(100),
            ..default()
        },
        GlobalZIndex(60),
        BackgroundColor(PAPER.with_alpha(0.)),
        // Clicks go through to the buttons beneath.
        Pickable::IGNORE,
    ));
}

fn fade_curtain(
    screen: Res<State<Screen>>,
    time: Res<Time>,
    mut opacity: Local<f32>,
    mut curtain: Query<(&mut Node, &mut BackgroundColor), With<Curtain>>,
) {
    *opacity = if screen.is_changed() {
        0.85
    } else {
        (*opacity - time.delta_secs() * 0.85 / CURTAIN_SECONDS).max(0.)
    };
    for (mut node, mut background) in &mut curtain {
        let display = if *opacity > 0. {
            Display::Flex
        } else {
            Display::None
        };
        if node.display != display {
            node.display = display;
        }
        background.0.set_alpha(*opacity);
    }
}

/// Leaving the game for a menu pauses it, so an online guest sees the pause too.
fn pause_on_leave(mut garden: ResMut<Garden>) {
    if !garden.finished {
        garden.paused = true;
    }
}

/// The host picks the gardens; a guest always stays in the game.
fn keep_guest_playing(
    online: Res<Online>,
    screen: Res<State<Screen>>,
    mut next: ResMut<NextState<Screen>>,
) {
    if online.is_guest() && *screen.get() != Screen::Playing {
        next.set(Screen::Playing);
    }
}

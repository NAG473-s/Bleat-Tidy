use crate::{
    garden::{CLEAN_PERCENT, CellKind, Garden, GoatAction, Kind},
    level::{HALF, WeedKind, levels},
    meadow::{CHEER_SECONDS, Celebration, DEPARTURE_SECONDS, FEAST_SECONDS},
    menu::Screen,
    online::{Mode, Online},
    progress::Progress,
    prompts::{Device, Glyph, prompt},
};
use bevy::{
    input_focus::{FocusCause, InputFocus},
    picking::hover::Hovered,
    prelude::*,
    ui::{Pressed, auto_directional_navigation::AutoDirectionalNavigation},
    ui_widgets::{Activate, Button},
    window::PrimaryWindow,
};

pub(crate) const INK: Color = Color::srgb(0.13, 0.24, 0.20);
pub(crate) const MUTED: Color = Color::srgb(0.30, 0.34, 0.26);
pub(crate) const PAPER: Color = Color::srgb(0.989, 0.953, 0.851);
pub(crate) const LINE: Color = Color::srgb(0.77, 0.69, 0.50);
const SAGE: Color = Color::srgb(0.85, 0.89, 0.74);
pub(crate) const FOREST: Color = Color::srgb(0.16, 0.29, 0.24);
pub(crate) const GOLD: Color = Color::srgb(0.88, 0.73, 0.47);
pub(crate) const CLAY: Color = Color::srgb(0.66, 0.30, 0.20);

pub(crate) fn paper_shadow() -> BoxShadow {
    BoxShadow::new(
        Color::srgba(0.10, 0.16, 0.12, 0.32),
        px(0),
        px(5),
        px(1),
        px(12),
    )
}

#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Action {
    Sheep,
    Goat,
    Online,
    Mode,
    Sound,
    Pause,
    Restart,
    Next,
    Finish,
    Trick,
    /// Back to the title screen from the game.
    Menu,
    // The menu screens, see menu.rs.
    Continue,
    Gardens,
    Settings,
    Credits,
    Quit,
    Back,
    Play(usize),
    /// Turns the garden map to a world's page.
    World(crate::level::World),
    VolumeDown,
    VolumeUp,
    MusicDown,
    MusicUp,
    Fullscreen,
}

#[derive(Component, Clone, Copy)]
pub enum Label {
    Level,
    Grass,
    Weeds,
    Lambs,
    Glee,
    Flowers,
    Time,
    Online,
    Mode,
    Sound,
    Hint,
    Controls,
    Trick,
    OverlayTitle,
    OverlayCopy,
    Restart,
    Star(usize),
}

/// A node that is only shown in some situations.
#[derive(Component, Clone, Copy)]
pub enum Show {
    /// The bars above and below the garden, only while playing.
    Hud,
    Overlay,
    NextOpen,
    MenuButton,
    GardensButton,
    Paused,
    Finished,
    GoalReached,
    Weeds,
    Lambs,
    Glee,
    Flowers,
    Online,
    Mode,
}

#[derive(Component)]
pub struct StarSlot(usize);

/// A button for what is chosen right now, like the open page of the garden map.
#[derive(Component)]
pub struct Chosen;

/// What an edge pointer points at.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Pointee {
    Animal(Kind),
    /// The nearest of the last tufts, when none of them is in view.
    Grass,
}

/// The bubble at the screen edge for something the camera doesn't show.
#[derive(Component)]
pub struct EdgePointer(Pointee);

/// Turns the pointer's arrow towards what it points at.
#[derive(Component)]
pub struct PointerArrow(Pointee);

/// Size of the edge pointer's bubble.
const POINTER: f32 = 56.;
/// Height of the bars above and below the garden, with their gap to the window edge.
const BAR_SPACE: f32 = 83.;

#[derive(Resource)]
pub struct StarIcons {
    earned: Handle<Image>,
    missed: Handle<Image>,
}

impl FromWorld for StarIcons {
    fn from_world(world: &mut World) -> Self {
        let assets = world.resource::<AssetServer>();
        Self {
            earned: assets.load("ui/star_on.png"),
            missed: assets.load("ui/star_off.png"),
        }
    }
}

impl StarIcons {
    pub fn image(&self, earned: bool) -> &Handle<Image> {
        if earned { &self.earned } else { &self.missed }
    }
}

#[derive(Component)]
pub struct ProgressBar;

/// A button of the pause and finish dialog, in the order the focus tries them.
#[derive(Component)]
pub struct DialogButton(usize);

/// Buttons clicked since `actions` in main.rs last ran.
#[derive(Resource, Default)]
pub struct Clicked(pub Vec<Action>);

pub fn on_activate(activate: On<Activate>, actions: Query<&Action>, mut clicked: ResMut<Clicked>) {
    if let Ok(action) = actions.get(activate.entity) {
        clicked.0.push(*action);
    }
}

struct Typefaces {
    title: Handle<Font>,
    body: Handle<Font>,
}

pub(crate) fn text_label(s: &str, font: &Handle<Font>, size: f32, color: Color) -> impl Bundle {
    (
        Text::new(s),
        TextFont {
            font: font.clone().into(),
            font_size: FontSize::Px(size),
            ..default()
        },
        TextColor(color),
    )
}

pub(crate) fn column(gap: f32) -> Node {
    Node {
        flex_direction: FlexDirection::Column,
        row_gap: px(gap),
        justify_content: JustifyContent::Center,
        ..default()
    }
}

pub(crate) fn button_node() -> Node {
    Node {
        height: px(38),
        flex_shrink: 0.,
        padding: UiRect::horizontal(px(12)),
        border: UiRect::all(px(1)),
        border_radius: BorderRadius::all(px(5)),
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        column_gap: px(5),
        ..default()
    }
}

pub(crate) fn button(action: Action) -> impl Bundle {
    (
        Button,
        Hovered::default(),
        action,
        button_node(),
        BorderColor::all(LINE),
        BackgroundColor(SAGE),
    )
}

fn toolbar_button<'a>(
    p: &'a mut ChildSpawnerCommands,
    fonts: &Typefaces,
    action: Action,
    name: &str,
    label: Option<Label>,
) -> EntityCommands<'a> {
    let mut b = p.spawn(button(action));
    b.with_children(|p| {
        let mut t = p.spawn(text_label(name, &fonts.body, 16., INK));
        if let Some(label) = label {
            t.insert(label);
        }
    });
    b
}

/// A button with a key or gamepad prompt in front of its text.
fn prompt_button<'a>(
    p: &'a mut ChildSpawnerCommands,
    fonts: &Typefaces,
    action: Action,
    glyph: Glyph,
    name: &str,
    label: Option<Label>,
) -> EntityCommands<'a> {
    let mut b = p.spawn(button(action));
    b.insert(Node {
        padding: UiRect::new(px(6), px(12), px(0), px(0)),
        ..button_node()
    })
    .with_children(|p| {
        p.spawn(prompt(glyph, 28.));
        let mut t = p.spawn(text_label(name, &fonts.body, 16., INK));
        if let Some(label) = label {
            t.insert(label);
        }
    });
    b
}

fn crew(p: &mut ChildSpawnerCommands, assets: &AssetServer, fonts: &Typefaces, kind: Kind) {
    let (action, name, portrait) = match kind {
        Kind::Sheep => (Action::Sheep, "Schaf", "portraits/sheep.png"),
        Kind::Goat => (Action::Goat, "Ziege", "portraits/goat.png"),
    };
    p.spawn((
        Button,
        Hovered::default(),
        action,
        Node {
            width: px(121),
            height: px(54),
            flex_shrink: 0.,
            align_items: AlignItems::Center,
            border: UiRect::all(px(1.5)),
            border_radius: BorderRadius::all(px(10)),
            padding: UiRect::horizontal(px(4)),
            column_gap: px(1),
            ..default()
        },
        BorderColor::all(LINE),
        BackgroundColor(SAGE),
    ))
    .with_children(|p| {
        p.spawn((
            ImageNode::new(assets.load(portrait)),
            Node {
                width: px(48),
                height: px(48),
                ..default()
            },
        ));
        p.spawn(text_label(name, &fonts.title, 21., INK));
    });
}

fn edge_pointer(commands: &mut Commands, assets: &AssetServer, to: Pointee) {
    // The grass is the sheep's job, so its pointer selects the sheep.
    let (action, picture) = match to {
        Pointee::Animal(Kind::Sheep) => (Action::Sheep, "portraits/sheep.png"),
        Pointee::Animal(Kind::Goat) => (Action::Goat, "portraits/goat.png"),
        Pointee::Grass => (Action::Sheep, "ui/last_grass.png"),
    };
    let fill = Node {
        position_type: PositionType::Absolute,
        width: percent(100),
        height: percent(100),
        ..default()
    };
    // Mouse only like the other bar buttons, so the focus never jumps here.
    commands
        .spawn((
            EdgePointer(to),
            action,
            Button,
            Hovered::default(),
            Node {
                display: Display::None,
                position_type: PositionType::Absolute,
                width: px(POINTER),
                height: px(POINTER),
                ..default()
            },
            UiTransform::default(),
        ))
        .with_children(|p| {
            p.spawn((PointerArrow(to), fill.clone(), UiTransform::default()))
                .with_child((
                    Node {
                        position_type: PositionType::Absolute,
                        left: px(POINTER - 13.),
                        top: px(POINTER / 2. - 8.),
                        width: px(16),
                        height: px(16),
                        ..default()
                    },
                    UiTransform {
                        rotation: Rot2::degrees(45.),
                        ..default()
                    },
                    BackgroundColor(CLAY),
                ));
            p.spawn((
                Node {
                    border: UiRect::all(px(2)),
                    border_radius: BorderRadius::MAX,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..fill
                },
                BackgroundColor(PAPER),
                BorderColor::all(CLAY),
                paper_shadow(),
            ))
            .with_child((
                ImageNode::new(assets.load(picture)),
                Node {
                    width: px(44),
                    height: px(44),
                    ..default()
                },
            ));
        });
}

fn stat(p: &mut ChildSpawnerCommands, fonts: &Typefaces, label: Label, show: Option<Show>) {
    let mut s = p.spawn((label, text_label("", &fonts.body, 16., PAPER)));
    if let Some(show) = show {
        s.insert(show);
    }
}

pub fn setup(mut commands: Commands, assets: Res<AssetServer>, star_icons: Res<StarIcons>) {
    let fonts = Typefaces {
        title: assets.load("fonts/DMSerifText-Regular.ttf"),
        body: assets.load("fonts/Barlow-Medium.ttf"),
    };
    for to in [
        Pointee::Animal(Kind::Sheep),
        Pointee::Animal(Kind::Goat),
        Pointee::Grass,
    ] {
        edge_pointer(&mut commands, &assets, to);
    }
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: px(10),
                left: px(14),
                right: px(14),
                height: px(73),
                padding: UiRect::horizontal(px(24)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceBetween,
                border: UiRect::all(px(1.5)),
                border_radius: BorderRadius::all(px(9)),
                ..default()
            },
            Show::Hud,
            BackgroundColor(FOREST),
            BorderColor::all(GOLD),
            paper_shadow(),
        ))
        .with_children(|p| {
            p.spawn(column(0.)).with_children(|p| {
                p.spawn(text_label("Bleat & Tidy", &fonts.body, 14., GOLD));
                p.spawn((Label::Level, text_label("", &fonts.title, 24., PAPER)));
            });
            p.spawn(Node {
                align_items: AlignItems::Center,
                column_gap: px(16),
                margin: UiRect::horizontal(px(12)),
                ..default()
            })
            .with_children(|p| {
                p.spawn(column(1.)).with_children(|p| {
                    stat(p, &fonts, Label::Grass, None);
                    p.spawn((
                        Node {
                            width: px(130),
                            height: px(6),
                            border_radius: BorderRadius::MAX,
                            ..default()
                        },
                        BackgroundColor(INK),
                    ))
                    .with_children(|p| {
                        p.spawn((
                            ProgressBar,
                            Node {
                                width: px(0),
                                height: percent(100),
                                border_radius: BorderRadius::MAX,
                                ..default()
                            },
                            BackgroundColor(GOLD),
                        ));
                    });
                });
                stat(p, &fonts, Label::Weeds, Some(Show::Weeds));
                stat(p, &fonts, Label::Lambs, Some(Show::Lambs));
                stat(p, &fonts, Label::Glee, Some(Show::Glee));
                stat(p, &fonts, Label::Flowers, Some(Show::Flowers));
                stat(p, &fonts, Label::Time, None);
            });
            p.spawn(Node {
                column_gap: px(6),
                ..default()
            })
            .with_children(|p| {
                toolbar_button(p, &fonts, Action::Online, "", Some(Label::Online))
                    .insert(Show::Online);
                toolbar_button(p, &fonts, Action::Mode, "", Some(Label::Mode)).insert(Show::Mode);
                toolbar_button(p, &fonts, Action::Sound, "", Some(Label::Sound));
                prompt_button(p, &fonts, Action::Pause, Glyph::Pause, "Pause", None);
            });
        });
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                bottom: px(10),
                left: px(14),
                right: px(14),
                height: px(73),
                padding: UiRect::horizontal(px(24)),
                border: UiRect::all(px(1.5)),
                border_radius: BorderRadius::all(px(9)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceBetween,
                column_gap: px(16),
                ..default()
            },
            Show::Hud,
            BackgroundColor(PAPER),
            BorderColor::all(LINE),
            paper_shadow(),
        ))
        .with_children(|p| {
            p.spawn(Node {
                column_gap: px(7),
                ..default()
            })
            .with_children(|p| {
                crew(p, &assets, &fonts, Kind::Sheep);
                crew(p, &assets, &fonts, Kind::Goat);
            });
            p.spawn(column(1.)).with_children(|p| {
                p.spawn((Label::Hint, text_label("", &fonts.title, 21., INK)));
                p.spawn((Label::Controls, text_label("", &fonts.body, 15., MUTED)));
            });
            p.spawn(Node {
                column_gap: px(7),
                ..default()
            })
            .with_children(|p| {
                prompt_button(p, &fonts, Action::Finish, Glyph::Finish, "Fertig", None)
                    .insert((Show::GoalReached, BorderColor::all(CLAY)));
                prompt_button(
                    p,
                    &fonts,
                    Action::Trick,
                    Glyph::Trick,
                    "",
                    Some(Label::Trick),
                );
            });
        });
    commands
        .spawn((
            Show::Overlay,
            Node {
                display: Display::None,
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            GlobalZIndex(10),
            BackgroundColor(Color::NONE),
        ))
        .with_children(|p| {
            p.spawn((
                Node {
                    width: px(438),
                    padding: UiRect::all(px(24)),
                    align_items: AlignItems::Center,
                    border: UiRect::new(px(1.5), px(1.5), px(5), px(1.5)),
                    border_radius: BorderRadius::all(px(9)),
                    ..column(15.)
                },
                BackgroundColor(PAPER),
                BorderColor::all(GOLD),
                paper_shadow(),
            ))
            .with_children(|p| {
                p.spawn((Label::OverlayTitle, text_label("", &fonts.title, 40., INK)));
                p.spawn((
                    Label::OverlayCopy,
                    text_label("", &fonts.body, 18., MUTED),
                    TextLayout::justify(Justify::Center),
                ));
                p.spawn((
                    Show::Finished,
                    Node {
                        column_gap: px(22),
                        margin: UiRect::vertical(px(4)),
                        ..default()
                    },
                ))
                .with_children(|p| {
                    for i in 0..3 {
                        p.spawn(Node {
                            align_items: AlignItems::Center,
                            ..column(6.)
                        })
                        .with_children(|p| {
                            p.spawn((
                                StarSlot(i),
                                ImageNode::new(star_icons.image(false).clone()),
                                Node {
                                    width: px(42),
                                    height: px(42),
                                    ..default()
                                },
                            ));
                            p.spawn((
                                Label::Star(i),
                                text_label("", &fonts.body, 14., MUTED),
                                TextLayout::justify(Justify::Center),
                            ));
                        });
                    }
                });
                p.spawn(Node {
                    column_gap: px(7),
                    row_gap: px(7),
                    flex_wrap: FlexWrap::Wrap,
                    justify_content: JustifyContent::Center,
                    margin: UiRect::top(px(6)),
                    ..default()
                })
                .with_children(|p| {
                    let nav = AutoDirectionalNavigation::default();
                    toolbar_button(p, &fonts, Action::Pause, "Weiterspielen", None).insert((
                        Show::Paused,
                        nav,
                        DialogButton(0),
                    ));
                    toolbar_button(p, &fonts, Action::Next, "Nächster Garten", None).insert((
                        Show::NextOpen,
                        nav,
                        DialogButton(1),
                    ));
                    toolbar_button(p, &fonts, Action::Restart, "", Some(Label::Restart))
                        .insert((nav, DialogButton(2)));
                    toolbar_button(p, &fonts, Action::Gardens, "Gärten", None).insert((
                        Show::GardensButton,
                        nav,
                        DialogButton(3),
                    ));
                    toolbar_button(p, &fonts, Action::Menu, "Hauptmenü", None).insert((
                        Show::MenuButton,
                        nav,
                        DialogButton(4),
                    ));
                });
                p.spawn(Node {
                    align_items: AlignItems::Center,
                    column_gap: px(6),
                    ..default()
                })
                .with_children(|p| {
                    p.spawn(prompt(Glyph::Navigate, 24.));
                    p.spawn(text_label("Wählen", &fonts.body, 14., MUTED));
                    p.spawn(Node {
                        width: px(12),
                        ..default()
                    });
                    p.spawn(prompt(Glyph::Confirm, 24.));
                    p.spawn(text_label("Bestätigen", &fonts.body, 14., MUTED));
                });
            });
        });
}

pub fn scale(window: Single<&Window, With<PrimaryWindow>>, mut scale: ResMut<UiScale>) {
    let value = (window.width() / 1150.)
        .min(window.height() / 680.)
        .clamp(0.28, 1.45);
    if scale.0 != value {
        scale.0 = value;
    }
}

/// Minutes and seconds, like 1:05.
fn clock(seconds: f32) -> String {
    let s = seconds.max(0.) as u32;
    format!("{}:{:02}", s / 60, s % 60)
}

/// The input side of the HUD texts: the device used last and how many gamepads are plugged in.
#[derive(Clone, Copy, Default)]
struct Inputs {
    device: Device,
    pads: usize,
}

fn texts(label: Label, g: &Garden, online: &Online, inputs: Inputs) -> String {
    let text = label_text(label, g, online, inputs);
    // Big pastures don't fit the screen: tell how to see all of it.
    if matches!(label, Label::Controls) && g.level().half.cmpgt(HALF).any() {
        let key = match inputs.device {
            Device::Gamepad => "LB",
            Device::Keyboard => "Q",
        };
        format!("{text}    ·    {key} Übersicht")
    } else {
        text
    }
}

fn label_text(label: Label, g: &Garden, online: &Online, inputs: Inputs) -> String {
    let walk = match inputs.device {
        Device::Gamepad => "Linker Stick läuft",
        Device::Keyboard => "WASD, Pfeile oder Maus halten",
    };
    let level = g.level();
    let pc = g.percent();
    let has_flowers = !level.flowers.is_empty();
    let flowers = g
        .cells
        .iter()
        .filter(|c| c.kind == CellKind::Flower)
        .count();
    match label {
        Label::Level => format!("{}  ·  {}", g.level + 1, level.name),
        Label::Grass => format!("Wiese  {pc} / {} %", level.goal),
        Label::Weeds => {
            let has = |kind| level.weeds.iter().any(|w| w.kind == kind);
            let kinds = [
                WeedKind::Bramble,
                WeedKind::Scrub,
                WeedKind::Thistle,
                WeedKind::Seaweed,
                WeedKind::Dandelion,
            ];
            let name = match kinds.map(has) {
                [true, false, false, false, false] => "Brombeeren",
                [false, true, false, false, false] => "Latschen",
                [false, false, true, false, false] => "Disteln",
                [false, false, false, true, false] => "Seetang",
                [false, false, false, false, true] => "Pusteblumen",
                _ => "Unkraut",
            };
            if level.weeds.is_empty() && snowy(level) {
                // The winter has no weeds: this place tells how much still lies under snow.
                let covered = (g.snow_left() * 100).div_ceil(g.lawn.max(1));
                format!("Schnee  {covered} %")
            } else if level.weeds.iter().any(|w| w.seed) {
                // Dandelions sow themselves: what counts is how many stand right now.
                format!("{name}  {}", g.weeds_standing())
            } else {
                format!("{name}  {} / {}", g.cleared(), level.weeds.len())
            }
        }
        Label::Lambs => {
            let found = g.lambs.len() - g.lambs_missing();
            format!("Lämmer  {found} / {}", g.lambs.len())
        }
        Label::Glee => format!("Kirschglück  {} s", g.glee.ceil() as u32),
        Label::Flowers => format!("Blumen  {} / {flowers}", flowers - g.flowers_eaten),
        Label::Time => format!("Zeit  {} / {}", clock(g.time), clock(level.par)),
        Label::Online => match online.mode {
            Mode::Offline => "Einladen",
            Mode::Creating | Mode::Joining => "Verbinde …",
            Mode::Hosting { .. } | Mode::Guest { .. } => "Verlassen",
        }
        .into(),
        Label::Mode => if g.coop { "Solo" } else { "Koop" }.into(),
        Label::Sound => if g.sound { "Ton an" } else { "Ton aus" }.into(),
        Label::Hint => {
            if let Some(notice) = online.notice() {
                return notice.into();
            }
            if online.plays().is_none() && online.mode != Mode::Offline {
                return match online.mode {
                    Mode::Creating => "Steam bereitet die Einladung vor …",
                    Mode::Joining => "Du trittst dem Garten deines Freundes bei …",
                    Mode::Guest { .. } => "Verbinde mit deinem Freund …",
                    _ => "Warte auf deinen Freund …",
                }
                .into();
            }
            if g.goal_reached() && !g.finished {
                return format!("Geschafft! Enter beendet, {CLEAN_PERCENT} % geben einen Stern.");
            }
            // Weeds to eat, cows to keep off the flowers, bales to roll.
            let goat_busy = !g.weeds_cleared()
                || !level.cows.is_empty()
                || !level.bales.is_empty()
                || g.snow_left() > 0
                || (g.cherries.iter()).any(|c| c.state == crate::garden::CherryState::Hanging)
                || g.cells.iter().any(|c| c.thorny && !c.cut())
                // On a seesaw or at a gate the goat helps the whole time.
                || !level.seesaws.is_empty()
                || !level.swing_gates.is_empty();
            if g.coop {
                level.sheep_tip
            } else if g.active == Kind::Goat && goat_busy {
                level.goat_tip
            } else if g.active == Kind::Goat && level.weeds.is_empty() {
                "Die Ziege hat hier frei. Wechsle zum Schaf."
            } else if g.active == Kind::Goat {
                "Alles abgeknabbert. Jetzt ist das Schaf dran."
            } else if g.lane.is_some() {
                "Das Schaf folgt seiner Bahn."
            } else {
                level.sheep_tip
            }
            .into()
        }
        Label::Controls if online.plays().is_some() => format!(
            "Online mit {}  ·  Du bist {}  ·  {walk}",
            online.friend.as_deref().unwrap_or("deinem Freund"),
            if online.is_guest() {
                "die Ziege"
            } else {
                "das Schaf"
            },
        ),
        Label::Controls if g.coop => match inputs.pads {
            0 => "Schaf: WASD + Leertaste    ·    Ziege: Pfeile + Strg rechts",
            1 => "Schaf: WASD + Leertaste    ·    Ziege: Gamepad",
            _ => "Gamepad 1: Schaf    ·    Gamepad 2: Ziege",
        }
        .into(),
        Label::Controls => match inputs.device {
            Device::Gamepad => format!("{walk}    ·    X wechselt das Tier"),
            Device::Keyboard => format!("{walk}    ·    Tab wechselt das Tier"),
        },
        Label::Trick => if g.coop || g.active == Kind::Sheep {
            if g.lane.is_some() {
                "Bahn stoppen"
            } else {
                "Bahn halten"
            }
        } else {
            match g.goat_action() {
                GoatAction::Push(_) => "Schieben",
                GoatAction::Ring => "Läuten",
                GoatAction::Open => "Öffnen",
                GoatAction::Shake(_) => "Schütteln",
                GoatAction::Jump => "Springen",
            }
        }
        .into(),
        Label::OverlayTitle => if g.finished {
            "Auftrag erfüllt!"
        } else {
            "Weidepause"
        }
        .into(),
        Label::OverlayCopy if g.finished => {
            let flowers_note = match (has_flowers, g.flowers_eaten) {
                (false, _) => String::new(),
                (true, 0) => " Keine Blume gefressen.".into(),
                (true, 1) => " Eine Blume gefressen.".into(),
                (true, n) => format!(" {n} Blumen gefressen."),
            };
            format!(
                "{}: {pc} % gemäht in {}.{flowers_note}",
                level.name,
                clock(g.time)
            )
        }
        Label::OverlayCopy => "Schaf und Ziege warten im Garten.".into(),
        Label::Restart => if g.finished {
            "Nochmal"
        } else {
            "Neu beginnen"
        }
        .into(),
        Label::Star(0) => "Geschafft".into(),
        Label::Star(1) => format!("Unter {}", clock(level.par)),
        Label::Star(_) if has_flowers => format!("{CLEAN_PERCENT} % gemäht,\nBlumen heil"),
        Label::Star(_) => format!("{CLEAN_PERCENT} % gemäht"),
    }
}

/// A winter garden: snow lies on it or falls.
fn snowy(level: &crate::level::Level) -> bool {
    !level.snow.is_empty() || level.snowfall.is_some()
}

/// The pause dialog opens at once, the finish dialog after the animals have cheered.
fn dialog_open(g: &Garden, screen: &State<Screen>, celebration: &Celebration) -> bool {
    let delay = if g.level().feast.is_some() {
        FEAST_SECONDS
    } else if g.level().quay.is_some() {
        DEPARTURE_SECONDS
    } else {
        CHEER_SECONDS
    };
    let cheered = celebration.since.is_some_and(|s| s >= delay);
    *screen.get() == Screen::Playing && (g.paused || (g.finished && cheered))
}

// Bevy systems take one parameter per resource or query they touch.
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
pub fn refresh(
    g: Res<Garden>,
    celebration: Res<Celebration>,
    star_icons: Res<StarIcons>,
    online: Res<Online>,
    screen: Res<State<Screen>>,
    progress: Res<Progress>,
    mut labels: Query<(&Label, &mut Text)>,
    mut shown: Query<(&Show, &mut Node), Without<ProgressBar>>,
    mut bar: Query<&mut Node, (With<ProgressBar>, Without<Show>)>,
    mut stars: Query<(&StarSlot, &mut ImageNode)>,
    // The edge pointers draw their own round bubble.
    mut buttons: Query<
        (
            Entity,
            &Action,
            &Hovered,
            Has<Pressed>,
            Has<Chosen>,
            &mut BackgroundColor,
            &mut BorderColor,
        ),
        Without<EdgePointer>,
    >,
    focus: Res<InputFocus>,
    device: Res<Device>,
    gamepads: Query<&Gamepad>,
) {
    let inputs = Inputs {
        device: *device,
        pads: gamepads.iter().count(),
    };
    for (label, mut t) in &mut labels {
        let value = texts(*label, &g, &online, inputs);
        if t.0 != value {
            t.0 = value;
        }
    }
    let level = g.level();
    let playing = *screen.get() == Screen::Playing;
    let host = !online.is_guest();
    for (show, mut n) in &mut shown {
        let visible = match show {
            Show::Hud => playing && !g.finished && !g.paused,
            Show::Overlay => {
                let align = if g.finished {
                    JustifyContent::FlexStart
                } else {
                    JustifyContent::Center
                };
                if n.justify_content != align {
                    n.justify_content = align;
                    n.padding = UiRect::horizontal(px(if g.finished { 24 } else { 0 }));
                }
                dialog_open(&g, &screen, &celebration)
            }
            Show::NextOpen => progress.unlocked((g.level + 1) % levels().len()),
            Show::MenuButton => host && !g.finished,
            Show::GardensButton => host && g.finished,
            Show::Paused => g.paused && !g.finished,
            Show::Finished => g.finished,
            Show::GoalReached => g.goal_reached() && !g.finished && !g.paused,
            Show::Weeds => !level.weeds.is_empty() || snowy(level),
            Show::Lambs => !level.lambs.is_empty(),
            Show::Glee => g.glee > 0. && !g.finished,
            Show::Flowers => !level.flowers.is_empty(),
            Show::Online => online.available,
            Show::Mode => online.mode == Mode::Offline,
        };
        let style = if visible {
            Display::Flex
        } else {
            Display::None
        };
        if n.display != style {
            n.display = style;
        }
    }
    for mut n in &mut bar {
        let width = percent((g.percent() as f32 / level.goal as f32 * 100.).min(100.));
        if n.width != width {
            n.width = width;
        }
    }
    let earned = g.stars();
    for (slot, mut icon) in &mut stars {
        let lit = [earned.done, earned.fast, earned.clean][slot.0];
        let image = star_icons.image(lit);
        if icon.image != *image {
            icon.image = image.clone();
        }
    }
    for (entity, action, hovered, pressed, chosen, mut bg, mut border) in &mut buttons {
        let selected = chosen
            || (*action == Action::Sheep && (g.coop || g.active == Kind::Sheep))
            || (*action == Action::Goat && (g.coop || g.active == Kind::Goat));
        let focused = focus.get() == Some(entity);
        let primary = *action == Action::Continue;
        let active = hovered.get() || pressed || focused;
        let base = if primary {
            if active { FOREST } else { INK }
        } else if selected {
            match *action {
                Action::Sheep => Color::srgb(0.96, 0.81, 0.62),
                Action::Goat => Color::srgb(0.71, 0.86, 0.75),
                _ => GOLD,
            }
        } else if active {
            SAGE
        } else {
            PAPER
        };
        bg.set_if_neq(BackgroundColor(base));
        let edge = if primary && focused {
            GOLD
        } else if selected || focused || *action == Action::Finish {
            CLAY
        } else {
            LINE
        };
        border.set_if_neq(BorderColor::all(edge));
    }
}

/// When the pause or finish dialog opens, its first shown button takes the focus, so A, Enter
/// and the arrow keys work on it. When it closes, the focus goes.
pub fn overlay_focus(
    g: Res<Garden>,
    celebration: Res<Celebration>,
    screen: Res<State<Screen>>,
    buttons: Query<(Entity, &DialogButton, &Node)>,
    mut focus: ResMut<InputFocus>,
    mut was_open: Local<bool>,
) {
    let open = dialog_open(&g, &screen, &celebration);
    if open && !*was_open {
        let first = buttons
            .iter()
            .filter(|(.., node)| node.display != Display::None)
            .min_by_key(|(_, order, _)| order.0);
        if let Some((entity, ..)) = first {
            focus.set(entity, FocusCause::Auto);
        }
    } else if !open && *was_open && buttons.iter().any(|(e, ..)| focus.get() == Some(e)) {
        focus.clear();
    }
    *was_open = open;
}

/// Where the pointer for something at `at` (window pixels) goes: nowhere while `seen` shows it,
/// else on the edge of `rim`, on the line from the middle towards it, with the arrow's angle.
fn edge_spot(at: Vec2, seen: Rect, rim: Rect) -> Option<(Vec2, f32)> {
    let dir = at - rim.center();
    if seen.contains(at) || dir == Vec2::ZERO {
        return None;
    }
    let half = rim.half_size().max(Vec2::ZERO);
    let reach = (half.x / dir.x.abs()).min(half.y / dir.y.abs());
    Some((rim.center() + dir * reach, dir.y.atan2(dir.x)))
}

/// Shows a bubble with an arrow at the screen edge for an animal off screen, like the other
/// animal on a big pasture, and for the last tufts when none is in view. Clicking it selects
/// that animal, or the sheep for the grass.
#[allow(clippy::type_complexity)]
pub fn edge_pointers(
    g: Res<Garden>,
    screen: Res<State<Screen>>,
    window: Single<&Window, With<PrimaryWindow>>,
    camera: Single<(&Camera, &Transform), With<Camera3d>>,
    ui_scale: Res<UiScale>,
    mut pointers: Query<
        (&EdgePointer, &Hovered, &mut Node, &mut UiTransform),
        Without<PointerArrow>,
    >,
    mut arrows: Query<(&PointerArrow, &mut UiTransform), Without<EdgePointer>>,
) {
    let scale = ui_scale.0;
    let size = window.size();
    let bar = BAR_SPACE * scale;
    // An animal half under a bar or the window edge still counts as seen.
    let seen = Rect::new(0., bar, size.x, size.y - bar).inflate(12. * scale);
    let rim = Rect::new(0., bar, size.x, size.y - bar).inflate(-(POINTER / 2. + 16.) * scale);
    let (camera, transform) = *camera;
    let view = GlobalTransform::from(*transform);
    let live = *screen.get() == Screen::Playing && !g.finished && !g.paused;
    let on_screen = |p: Vec2| {
        camera
            .world_to_viewport(&view, Vec3::new(p.x, 0.4, p.y))
            .ok()
    };
    let leftover = g.leftover();
    let sheep = g.animals[Kind::Sheep.index()].pos;
    let grass = leftover
        .iter()
        .all(|&p| on_screen(p).is_none_or(|at| !seen.contains(at)))
        .then(|| {
            let nearest = leftover.iter().min_by(|a, b| {
                a.distance_squared(sheep)
                    .total_cmp(&b.distance_squared(sheep))
            });
            nearest.copied()
        })
        .flatten();
    for (pointer, hovered, mut node, mut ui) in &mut pointers {
        let target = match pointer.0 {
            Pointee::Animal(kind) => Some(g.animals[kind.index()].pos),
            Pointee::Grass => grass,
        };
        let spot = target
            .and_then(on_screen)
            .and_then(|at| edge_spot(at, seen, rim))
            .filter(|_| live);
        let display = if spot.is_some() {
            Display::Flex
        } else {
            Display::None
        };
        if node.display != display {
            node.display = display;
        }
        let Some((at, angle)) = spot else {
            continue;
        };
        let (left, top) = (
            px(at.x / scale - POINTER / 2.),
            px(at.y / scale - POINTER / 2.),
        );
        if node.left != left || node.top != top {
            node.left = left;
            node.top = top;
        }
        let grow = Vec2::splat(if hovered.get() { 1.12 } else { 1. });
        if ui.scale != grow {
            ui.scale = grow;
        }
        for (arrow, mut turn) in &mut arrows {
            let rotation = Rot2::radians(angle);
            if arrow.0 == pointer.0 && turn.rotation != rotation {
                turn.rotation = rotation;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn edge_pointers_sit_on_the_rim_towards_their_animal() {
        let seen = Rect::new(0., 0., 1000., 600.);
        let rim = seen.inflate(-40.);
        assert_eq!(edge_spot(Vec2::new(300., 200.), seen, rim), None);
        let (at, angle) = edge_spot(Vec2::new(1600., 300.), seen, rim).unwrap();
        assert_eq!((at, angle), (Vec2::new(960., 300.), 0.));
        // Below and to the left: on the bottom edge, the arrow pointing down-left.
        let (at, angle) = edge_spot(Vec2::new(300., 900.), seen, rim).unwrap();
        assert!((at.y - 560.).abs() < 1e-3 && at.x < 500. && at.x > 40.);
        assert!(angle > std::f32::consts::FRAC_PI_2 && angle < std::f32::consts::PI);
    }

    #[test]
    fn activating_a_button_queues_its_action() {
        let mut app = App::new();
        app.init_resource::<Clicked>().add_observer(on_activate);
        let pause = app.world_mut().spawn(Action::Pause).id();
        let label = app.world_mut().spawn_empty().id();
        app.world_mut().trigger(Activate { entity: pause });
        app.world_mut().trigger(Activate { entity: label });
        assert_eq!(app.world().resource::<Clicked>().0, vec![Action::Pause]);
    }

    #[test]
    fn every_label_has_text_in_every_garden() {
        let online = Online::default();
        for level in 0..crate::level::levels().len() {
            let g = Garden::new(level);
            for label in [
                Label::Level,
                Label::Grass,
                Label::Time,
                Label::Hint,
                Label::Controls,
                Label::Trick,
                Label::Star(2),
            ] {
                for device in [Device::Keyboard, Device::Gamepad] {
                    let inputs = Inputs { device, pads: 2 };
                    assert!(!texts(label, &g, &online, inputs).is_empty());
                }
            }
        }
        assert_eq!(clock(65.4), "1:05");
    }
}

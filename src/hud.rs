use crate::{
    garden::{GOAL_PERCENT, Garden, Kind},
    online::{Mode, Online},
};
use bevy::{
    picking::hover::Hovered,
    prelude::*,
    ui::Pressed,
    ui_widgets::{Activate, Button},
    window::PrimaryWindow,
};

const INK: Color = Color::srgb(0.13, 0.22, 0.18);
const MUTED: Color = Color::srgb(0.31, 0.37, 0.29);
const PAPER: Color = Color::srgb(0.98, 0.96, 0.90);
const LINE: Color = Color::srgb(0.79, 0.80, 0.70);
const SAGE: Color = Color::srgb(0.89, 0.91, 0.80);
const CLAY: Color = Color::srgb(0.76, 0.38, 0.25);

#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Action {
    Sheep,
    Goat,
    Online,
    Mode,
    Sound,
    Pause,
    Restart,
    Trick,
}
#[derive(Component, Clone, Copy)]
pub enum Label {
    Grass,
    Berries,
    Online,
    Mode,
    Sound,
    Hint,
    Controls,
    Trick,
    OverlayTitle,
    OverlayCopy,
}
#[derive(Component)]
pub struct Overlay;
#[derive(Component)]
pub struct ResumeButton;
#[derive(Component)]
pub struct ProgressBar;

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

fn text_label(s: &str, font: &Handle<Font>, size: f32, color: Color) -> impl Bundle {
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

fn column(gap: f32) -> Node {
    Node {
        flex_direction: FlexDirection::Column,
        row_gap: px(gap),
        justify_content: JustifyContent::Center,
        ..default()
    }
}

fn button(action: Action) -> impl Bundle {
    (
        Button,
        Hovered::default(),
        action,
        Node {
            height: px(38),
            padding: UiRect::horizontal(px(13)),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(8)),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            column_gap: px(5),
            ..default()
        },
        BorderColor::all(LINE),
        BackgroundColor(SAGE),
    )
}

fn toolbar_button(
    p: &mut ChildSpawnerCommands,
    fonts: &Typefaces,
    action: Action,
    name: &str,
    label: Option<Label>,
) {
    p.spawn(button(action)).with_children(|p| {
        let mut t = p.spawn(text_label(name, &fonts.body, 16., INK));
        if let Some(label) = label {
            t.insert(label);
        }
    });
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

pub fn setup(mut commands: Commands, assets: Res<AssetServer>) {
    let fonts = Typefaces {
        title: assets.load("fonts/DMSerifText-Regular.ttf"),
        body: assets.load("fonts/Barlow-Medium.ttf"),
    };
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: px(0),
                width: percent(100),
                height: px(88),
                padding: UiRect::horizontal(px(27)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceBetween,
                border: UiRect::bottom(px(1)),
                ..default()
            },
            BackgroundColor(PAPER),
            BorderColor::all(LINE),
        ))
        .with_children(|p| {
            p.spawn(column(0.)).with_children(|p| {
                p.spawn(text_label("Bleat & Tidy", &fonts.title, 38., INK));
                p.spawn(text_label(
                    "Gartenauftrag  /  Die Obstwiese",
                    &fonts.body,
                    15.,
                    MUTED,
                ));
            });
            p.spawn((Node {
                align_items: AlignItems::Center,
                column_gap: px(26),
                ..default()
            },))
                .with_children(|p| {
                    p.spawn(column(1.)).with_children(|p| {
                        p.spawn((
                            Label::Grass,
                            text_label("Wiese   0 / 80 %", &fonts.body, 18., INK),
                        ));
                        p.spawn((
                            Node {
                                width: px(153),
                                height: px(5),
                                border_radius: BorderRadius::MAX,
                                ..default()
                            },
                            BackgroundColor(LINE),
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
                                BackgroundColor(CLAY),
                            ));
                        });
                    });
                    p.spawn(column(0.)).with_children(|p| {
                        p.spawn((
                            Label::Berries,
                            text_label("Brombeeren   0 / 3", &fonts.body, 18., INK),
                        ));
                    });
                });
            p.spawn(Node {
                column_gap: px(7),
                ..default()
            })
            .with_children(|p| {
                toolbar_button(
                    p,
                    &fonts,
                    Action::Online,
                    "Freund einladen",
                    Some(Label::Online),
                );
                toolbar_button(p, &fonts, Action::Mode, "Koop starten", Some(Label::Mode));
                toolbar_button(p, &fonts, Action::Sound, "Ton an", Some(Label::Sound));
                toolbar_button(p, &fonts, Action::Pause, "Pause", None);
            });
        });
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                bottom: px(0),
                width: percent(100),
                height: px(85),
                padding: UiRect::horizontal(px(27)),
                border: UiRect::top(px(1)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceBetween,
                ..default()
            },
            BackgroundColor(PAPER),
            BorderColor::all(LINE),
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
                p.spawn((Label::Hint, text_label("", &fonts.title, 22., INK)));
                p.spawn((Label::Controls, text_label("", &fonts.body, 15., MUTED)));
            });
            toolbar_button(
                p,
                &fonts,
                Action::Trick,
                "Leertaste · Bahn halten",
                Some(Label::Trick),
            );
        });
    commands
        .spawn((
            Overlay,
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
            BackgroundColor(Color::srgba(0.08, 0.16, 0.11, 0.54)),
        ))
        .with_children(|p| {
            p.spawn((
                Node {
                    width: px(465),
                    padding: UiRect::all(px(34)),
                    align_items: AlignItems::Center,
                    border: UiRect::all(px(2)),
                    border_radius: BorderRadius::all(px(17)),
                    ..column(15.)
                },
                BackgroundColor(PAPER),
                BorderColor::all(INK),
            ))
            .with_children(|p| {
                p.spawn((Label::OverlayTitle, text_label("", &fonts.title, 40., INK)));
                p.spawn((
                    Label::OverlayCopy,
                    text_label("", &fonts.body, 19., MUTED),
                    TextLayout::justify(Justify::Center),
                ));
                p.spawn(Node {
                    column_gap: px(10),
                    margin: UiRect::top(px(7)),
                    ..default()
                })
                .with_children(|p| {
                    p.spawn((button(Action::Pause), ResumeButton))
                        .with_children(|p| {
                            p.spawn(text_label("Weiterspielen", &fonts.body, 17., INK));
                        });
                    toolbar_button(p, &fonts, Action::Restart, "Neu beginnen", None);
                });
            });
        });
}

pub fn scale(window: Single<&Window, With<PrimaryWindow>>, mut scale: ResMut<UiScale>) {
    let value = (window.width() / 1150.)
        .min(window.height() / 640.)
        .clamp(0.28, 1.45);
    if scale.0 != value {
        scale.0 = value;
    }
}

// Bevy systems take one parameter per resource or query they touch.
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
pub fn refresh(
    g: Res<Garden>,
    online: Res<Online>,
    mut texts: Query<(&Label, &mut Text)>,
    mut overlays: Query<&mut Node, (With<Overlay>, Without<ProgressBar>, Without<ResumeButton>)>,
    mut resume: Query<&mut Node, (With<ResumeButton>, Without<ProgressBar>)>,
    mut progress: Query<&mut Node, With<ProgressBar>>,
    mut toolbar: Query<
        (&Action, &mut Node),
        (
            Without<Overlay>,
            Without<ResumeButton>,
            Without<ProgressBar>,
        ),
    >,
    mut buttons: Query<(
        &Action,
        &Hovered,
        Has<Pressed>,
        &mut BackgroundColor,
        &mut BorderColor,
    )>,
) {
    let pc = g.percent();
    for (label, mut t) in &mut texts {
        let value = match label {
            Label::Grass => format!("Wiese   {pc} / {GOAL_PERCENT} %"),
            Label::Berries => format!("Brombeeren   {} / 3", g.cleared()),
            Label::Online => match online.mode {
                Mode::Offline => "Freund einladen",
                Mode::Creating | Mode::Joining => "Verbinde …",
                Mode::Hosting { .. } | Mode::Guest { .. } => "Online beenden",
            }
            .into(),
            Label::Mode => if g.coop {
                "Zum Solospiel"
            } else {
                "Koop starten"
            }
            .into(),
            Label::Sound => if g.sound { "Ton an" } else { "Ton aus" }.into(),
            Label::Hint if online.notice().is_some() => online.notice().unwrap_or_default().into(),
            Label::Hint if online.plays().is_none() && online.mode != Mode::Offline => {
                match online.mode {
                    Mode::Creating => "Steam bereitet die Einladung vor …",
                    Mode::Joining => "Du trittst dem Garten deines Freundes bei …",
                    Mode::Guest { .. } => "Verbinde mit deinem Freund …",
                    _ => "Warte auf deinen Freund …",
                }
                .into()
            }
            Label::Hint => if g.coop {
                "Gemeinsam auf der Obstwiese"
            } else if g.active == Kind::Goat && g.cleared() < 3 {
                "Knabbere die drei Brombeerranken am Tor ab."
            } else if g.active == Kind::Goat {
                "Der Durchgang zur Obstwiese ist frei."
            } else if g.lane.is_some() {
                "Das Schaf folgt seiner Bahn."
            } else {
                "Grase eine Bahn durch das hohe Gras."
            }
            .into(),
            Label::Controls if online.plays().is_some() => format!(
                "Online mit {}  ·  Du bist {}  ·  WASD, Pfeile oder Ziel anklicken",
                online.friend.as_deref().unwrap_or("deinem Freund"),
                if online.is_guest() {
                    "die Ziege"
                } else {
                    "das Schaf"
                },
            ),
            Label::Controls => if g.coop {
                "Schaf: WASD + Leertaste    ·    Ziege: Pfeile + Strg rechts"
            } else {
                "WASD, Pfeile oder Ziel anklicken    ·    Tab wechselt das Tier"
            }
            .into(),
            Label::Trick => if g.coop || g.active == Kind::Sheep {
                if g.lane.is_some() {
                    "Leertaste · Bahn stoppen"
                } else {
                    "Leertaste · Bahn halten"
                }
            } else {
                "Leertaste · Springen"
            }
            .into(),
            Label::OverlayTitle => if g.finished {
                "Die Wiese ist bereit!"
            } else {
                "Weidepause"
            }
            .into(),
            Label::OverlayCopy => {
                if g.finished {
                    format!(
                        "{pc} % gemäht, alle drei Ranken abgeknabbert. Das Picknick kann beginnen."
                    )
                } else {
                    "Schaf und Ziege warten im Garten.".into()
                }
            }
        };
        if t.0 != value {
            t.0 = value;
        }
    }
    for mut n in &mut overlays {
        let style = if g.paused || g.finished {
            Display::Flex
        } else {
            Display::None
        };
        if n.display != style {
            n.display = style;
        }
    }
    for mut n in &mut resume {
        let style = if g.finished {
            Display::None
        } else {
            Display::Flex
        };
        if n.display != style {
            n.display = style;
        }
    }
    for (action, mut n) in &mut toolbar {
        let shown = match action {
            Action::Online => online.available,
            Action::Mode => online.mode == Mode::Offline,
            _ => continue,
        };
        let style = if shown { Display::Flex } else { Display::None };
        if n.display != style {
            n.display = style;
        }
    }
    for mut n in &mut progress {
        let width = percent((pc as f32 / GOAL_PERCENT as f32 * 100.).min(100.));
        if n.width != width {
            n.width = width;
        }
    }
    for (action, hovered, pressed, mut bg, mut border) in &mut buttons {
        let selected = (*action == Action::Sheep && (g.coop || g.active == Kind::Sheep))
            || (*action == Action::Goat && (g.coop || g.active == Kind::Goat));
        let base = if selected {
            Color::srgb(0.97, 0.85, 0.65)
        } else if hovered.get() || pressed {
            SAGE
        } else {
            PAPER
        };
        bg.set_if_neq(BackgroundColor(base));
        border.set_if_neq(BorderColor::all(if selected { CLAY } else { LINE }));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
}

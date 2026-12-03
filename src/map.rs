//! The garden map: the gardens as stops along a winding path. The sheep stands at the next
//! garden to play; the strip below tells about the garden that is pointed at or focused.
//!
//! Until the illustrated map arrives (ordered in zeichnen.md) the map is drawn from simple
//! shapes. Once `assets/ui/map.png` exists it is used as the background by itself.

use crate::{
    hud::{Action, CLAY, INK, LINE, MUTED, PAPER, StarIcons, button, column, text_label},
    level::levels,
    menu::{Fonts, Screen, backdrop, hints, menu_button},
    progress::Progress,
    prompts::{Glyph, prompt},
};
use bevy::{
    asset::io::file::FileAssetReader,
    input_focus::{AutoFocus, InputFocus},
    picking::hover::Hovered,
    prelude::*,
    ui::auto_directional_navigation::AutoDirectionalNavigation,
};

/// The map's drawing area in logical pixels. The illustration should be twice this size.
pub const MAP_SIZE: Vec2 = Vec2::new(972., 400.);
/// Where the gardens lie on the map, as a share of its width and height. The illustration
/// puts its five garden spots here.
const SPOTS: [(f32, f32); 5] = [
    (0.11, 0.70),
    (0.30, 0.32),
    (0.50, 0.66),
    (0.70, 0.30),
    (0.89, 0.62),
];
const MEDALLION: f32 = 112.;
/// Pixel size of the garden previews in assets/ui.
const PREVIEW: Vec2 = Vec2::new(520., 200.);
const ILLUSTRATION: &str = "ui/map.png";

/// A garden's stop on the map.
#[derive(Component)]
pub struct Stop(pub usize);

/// The sheep that marks the next garden.
#[derive(Component)]
struct Marker;

#[derive(Component, Clone, Copy)]
enum Info {
    Name,
    About,
    State,
    Action,
}

#[derive(Component)]
struct InfoImage;

#[derive(Component)]
struct InfoStar(usize);

pub fn install(app: &mut App) {
    app.add_systems(OnEnter(Screen::Gardens), spawn)
        .add_systems(
            Update,
            (bob_marker, show_info).run_if(in_state(Screen::Gardens)),
        );
}

/// The centre of a stop in map pixels. With more gardens than spots, all of them share an even
/// zigzag instead (the map would need more room then).
pub fn spot(index: usize, count: usize) -> Vec2 {
    let (x, y) = if count <= SPOTS.len() {
        SPOTS[index]
    } else {
        let x = 0.1 + 0.8 * index as f32 / (count - 1) as f32;
        (x, if index.is_multiple_of(2) { 0.66 } else { 0.32 })
    };
    Vec2::new(x, y) * MAP_SIZE
}

/// Dots along a gentle curve from one stop to the next, about every 20 pixels.
pub fn path(from: Vec2, to: Vec2) -> Vec<Vec2> {
    let middle = (from + to) / 2.;
    let bend = Vec2::new(0., if to.y < from.y { 40. } else { -40. });
    let control = middle + bend;
    let length = from.distance(control) + control.distance(to);
    let steps = (length / 20.).round().max(2.) as usize;
    (1..steps)
        .map(|s| {
            let t = s as f32 / steps as f32;
            from.lerp(control, t).lerp(control.lerp(to, t), t)
        })
        // Leave the medallions themselves free.
        .filter(|p| p.distance(from) > MEDALLION * 0.55 && p.distance(to) > MEDALLION * 0.55)
        .collect()
}

fn at(pos: Vec2, size: Vec2) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: px(pos.x - size.x / 2.),
        top: px(pos.y - size.y / 2.),
        width: px(size.x),
        height: px(size.y),
        ..default()
    }
}

/// A round node, centred on `pos`.
fn round(pos: Vec2, size: Vec2) -> Node {
    Node {
        border_radius: BorderRadius::MAX,
        ..at(pos, size)
    }
}

fn spawn(
    mut commands: Commands,
    assets: Res<AssetServer>,
    fonts: Local<Fonts>,
    progress: Res<Progress>,
    stars: Res<StarIcons>,
) {
    let count = levels().len();
    let next = progress.next_garden();
    let illustrated = FileAssetReader::get_base_path()
        .join("assets")
        .join(ILLUSTRATION)
        .exists();
    let card = backdrop(&mut commands, Screen::Gardens, 1040.);
    commands.entity(card).with_children(|p| {
        p.spawn(text_label("Gärten", &fonts.title, 40., INK));
        let mut map = p.spawn((
            Node {
                width: px(MAP_SIZE.x),
                height: px(MAP_SIZE.y),
                border: UiRect::all(px(2)),
                border_radius: BorderRadius::all(px(16)),
                overflow: Overflow::clip(),
                flex_shrink: 0.,
                ..default()
            },
            BackgroundColor(Color::srgb(0.71, 0.80, 0.55)),
            BorderColor::all(INK),
        ));
        map.with_children(|p| {
            if illustrated {
                p.spawn((
                    ImageNode::new(assets.load(ILLUSTRATION)),
                    at(MAP_SIZE / 2., MAP_SIZE),
                    Pickable::IGNORE,
                ));
            } else {
                decor(p);
            }
            for i in 1..count {
                let open = progress.unlocked(i);
                for dot in path(spot(i - 1, count), spot(i, count)) {
                    let color = if open { CLAY } else { PAPER.with_alpha(0.7) };
                    p.spawn((
                        round(dot, Vec2::splat(9.)),
                        BackgroundColor(color),
                        Pickable::IGNORE,
                    ));
                }
            }
            for (i, level) in levels().iter().enumerate() {
                stop(
                    p,
                    &assets,
                    &fonts,
                    &stars,
                    &progress,
                    i,
                    level.name,
                    i == next,
                );
            }
            let above = spot(next, count) - Vec2::new(0., MEDALLION * 0.5 + 30.);
            p.spawn((
                Marker,
                ImageNode::new(assets.load("portraits/sheep.png")),
                at(above, Vec2::splat(62.)),
                Pickable::IGNORE,
            ));
        });
        info_strip(p, &assets, &fonts, &stars);
        p.spawn(Node {
            align_items: AlignItems::Center,
            column_gap: px(24),
            ..default()
        })
        .with_children(|p| {
            hints(
                p,
                &fonts,
                &[
                    (Glyph::Navigate, "Wählen"),
                    (Glyph::Confirm, "Starten"),
                    (Glyph::Back, "Zurück"),
                ],
            );
            menu_button(p, &fonts, Action::Back, "Zurück", 180., false);
        });
    });
}

/// Trees, bushes and a pond in plain shapes, standing in for the illustration.
fn decor(p: &mut ChildSpawnerCommands) {
    let pond = Vec2::new(0.71, 0.88) * MAP_SIZE;
    let count = SPOTS.len();
    let path_dots: Vec<Vec2> = (1..count)
        .flat_map(|i| path(spot(i - 1, count), spot(i, count)))
        .collect();
    p.spawn((
        round(pond, Vec2::new(170., 60.)),
        BackgroundColor(Color::srgb(0.55, 0.74, 0.86)),
        Pickable::IGNORE,
    ));
    for k in 0..26 {
        // A fixed scatter, so the map looks the same every time.
        let x = ((k * 37 + 11) % 97) as f32 / 97.;
        let y = ((k * 53 + 29) % 89) as f32 / 89.;
        let pos = Vec2::new(x, y) * MAP_SIZE;
        // Keep the stops, their labels, the path and the pond free.
        let near_stop = (0..count).any(|i| {
            let stop = spot(i, count);
            pos.distance(stop) < 95. || pos.distance(stop + Vec2::new(0., 80.)) < 80.
        });
        let near_path = path_dots.iter().any(|d| pos.distance(*d) < 40.);
        if near_stop || near_path || pos.distance(pond) < 110. {
            continue;
        }
        let size = 26. + (k % 4) as f32 * 9.;
        let shade = 0.42 + (k % 3) as f32 * 0.06;
        p.spawn((
            round(pos, Vec2::splat(size)),
            BackgroundColor(Color::srgb(shade * 0.75, shade + 0.18, shade * 0.6)),
            Pickable::IGNORE,
        ));
    }
}

#[allow(clippy::too_many_arguments)]
fn stop(
    p: &mut ChildSpawnerCommands,
    assets: &AssetServer,
    fonts: &Fonts,
    stars: &StarIcons,
    progress: &Progress,
    i: usize,
    name: &str,
    current: bool,
) {
    let center = spot(i, levels().len());
    let open = progress.unlocked(i);
    let mut medal = p.spawn((
        Stop(i),
        button(Action::Play(i)),
        AutoDirectionalNavigation::default(),
    ));
    let tint = if open {
        Color::WHITE
    } else {
        Color::srgb(0.55, 0.57, 0.5)
    };
    // The middle square of the wide preview, rounded off by the medallion's own corners.
    let middle = Rect::new(
        PREVIEW.x / 2. - PREVIEW.y / 2.,
        0.,
        PREVIEW.x / 2. + PREVIEW.y / 2.,
        PREVIEW.y,
    );
    medal.insert((
        Node {
            border: UiRect::all(px(4)),
            border_radius: BorderRadius::MAX,
            ..at(center, Vec2::splat(MEDALLION))
        },
        ImageNode {
            image: assets.load(format!("ui/garden{}.png", i + 1)),
            color: tint,
            rect: Some(middle),
            ..default()
        },
    ));
    if current {
        medal.insert(AutoFocus);
    }
    // The number sits on the rim of the medallion.
    let badge = center + Vec2::new(-MEDALLION * 0.36, -MEDALLION * 0.36);
    p.spawn((
        Node {
            border: UiRect::all(px(2)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..round(badge, Vec2::splat(32.))
        },
        BackgroundColor(if open { CLAY } else { LINE }),
        BorderColor::all(PAPER),
        Pickable::IGNORE,
    ))
    .with_children(|p| {
        p.spawn(text_label(&(i + 1).to_string(), &fonts.title, 18., PAPER));
    });
    let below = center + Vec2::new(0., MEDALLION * 0.5 + 18.);
    p.spawn((
        Node {
            justify_content: JustifyContent::Center,
            ..at(below, Vec2::new(200., 26.))
        },
        Pickable::IGNORE,
    ))
    .with_children(|p| {
        p.spawn((
            Node {
                padding: UiRect::axes(px(8), px(1)),
                border_radius: BorderRadius::all(px(8)),
                ..default()
            },
            BackgroundColor(PAPER.with_alpha(0.9)),
        ))
        .with_children(|p| {
            p.spawn(text_label(name, &fonts.title, 17., INK));
        });
    });
    let record = progress.gardens[i];
    let row = center + Vec2::new(0., MEDALLION * 0.5 + 42.);
    p.spawn((
        Node {
            justify_content: JustifyContent::Center,
            column_gap: px(2),
            ..at(row, Vec2::new(70., 20.))
        },
        Pickable::IGNORE,
    ))
    .with_children(|p| {
        for lit in record.stars() {
            p.spawn((
                ImageNode::new(stars.image(lit).clone()),
                Node {
                    width: px(18),
                    height: px(18),
                    ..default()
                },
            ));
        }
    });
}

fn info_strip(
    p: &mut ChildSpawnerCommands,
    assets: &AssetServer,
    fonts: &Fonts,
    stars: &StarIcons,
) {
    p.spawn(Node {
        width: px(MAP_SIZE.x),
        align_items: AlignItems::Center,
        column_gap: px(18),
        ..default()
    })
    .with_children(|p| {
        p.spawn((
            InfoImage,
            ImageNode::new(assets.load("ui/garden1.png")),
            Node {
                width: px(234),
                height: px(90),
                border_radius: BorderRadius::all(px(10)),
                flex_shrink: 0.,
                ..default()
            },
        ));
        p.spawn(Node {
            flex_grow: 1.,
            ..column(3.)
        })
        .with_children(|p| {
            p.spawn((Info::Name, text_label("", &fonts.title, 26., INK)));
            p.spawn((Info::About, text_label("", &fonts.body, 16., MUTED)));
            p.spawn(Node {
                align_items: AlignItems::Center,
                column_gap: px(8),
                ..default()
            })
            .with_children(|p| {
                for slot in 0..3 {
                    p.spawn((
                        InfoStar(slot),
                        ImageNode::new(stars.image(false).clone()),
                        Node {
                            width: px(20),
                            height: px(20),
                            ..default()
                        },
                    ));
                }
                p.spawn((Info::State, text_label("", &fonts.body, 15., MUTED)));
            });
        });
        p.spawn(Node {
            align_items: AlignItems::Center,
            column_gap: px(6),
            flex_shrink: 0.,
            ..default()
        })
        .with_children(|p| {
            p.spawn(prompt(Glyph::Confirm, 28.));
            p.spawn((Info::Action, text_label("", &fonts.body, 17., INK)));
        });
    });
}

/// Minutes and seconds, like 1:05.
fn clock(seconds: f32) -> String {
    let s = seconds.max(0.) as u32;
    format!("{}:{:02}", s / 60, s % 60)
}

/// The sheep bobs gently above its garden.
fn bob_marker(time: Res<Time>, mut marker: Query<&mut UiTransform, With<Marker>>) {
    for mut t in &mut marker {
        t.translation = Val2::px(0., (time.elapsed_secs() * 3.).sin() * 4.);
    }
}

/// Fills the strip under the map with the garden under the pointer, else the focused one.
#[allow(clippy::too_many_arguments)]
fn show_info(
    stops: Query<(Entity, &Stop, &Hovered)>,
    focus: Res<InputFocus>,
    progress: Res<Progress>,
    assets: Res<AssetServer>,
    stars: Res<StarIcons>,
    mut texts: Query<(&Info, &mut Text)>,
    mut image: Query<&mut ImageNode, (With<InfoImage>, Without<InfoStar>)>,
    mut star_slots: Query<(&InfoStar, &mut ImageNode), Without<InfoImage>>,
    mut shown: Local<Option<usize>>,
) {
    let hovered = stops.iter().find(|(.., h)| h.get()).map(|(_, s, _)| s.0);
    let focused = stops
        .iter()
        .find(|(e, ..)| focus.get() == Some(*e))
        .map(|(_, s, _)| s.0);
    let Some(garden) = hovered
        .or(focused)
        .or(*shown)
        .or(Some(progress.next_garden()))
    else {
        return;
    };
    if *shown == Some(garden) && !progress.is_changed() {
        return;
    }
    *shown = Some(garden);
    let level = &levels()[garden];
    let record = progress.gardens[garden];
    let open = progress.unlocked(garden);
    for (info, mut text) in &mut texts {
        text.0 = match info {
            Info::Name => format!("{}  {}", garden + 1, level.name),
            Info::About => level.about.to_string(),
            Info::State => match (open, record.best) {
                (false, _) => format!("Erst Garten {garden} schaffen"),
                (true, Some(best)) => {
                    format!("Bestzeit {}  ·  Ziel {}", clock(best), clock(level.par))
                }
                (true, None) => format!("Noch nicht geschafft  ·  Ziel {}", clock(level.par)),
            },
            Info::Action => if open { "Starten" } else { "Gesperrt" }.to_string(),
        };
    }
    for mut picture in &mut image {
        picture.image = assets.load(format!("ui/garden{}.png", garden + 1));
        picture.color = if open {
            Color::WHITE
        } else {
            Color::srgb(0.55, 0.57, 0.5)
        };
    }
    for (slot, mut picture) in &mut star_slots {
        picture.image = stars.image(record.stars()[slot.0]).clone();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stops_and_paths_stay_on_the_map() {
        for count in [5, 7] {
            for i in 0..count {
                let p = spot(i, count);
                assert!(
                    p.x > MEDALLION / 2. && p.x < MAP_SIZE.x - MEDALLION / 2.,
                    "{p}"
                );
                assert!(
                    p.y > MEDALLION / 2. && p.y < MAP_SIZE.y - MEDALLION / 2.,
                    "{p}"
                );
                if i > 0 {
                    assert!(spot(i - 1, count).x < p.x, "the path runs left to right");
                    let dots = path(spot(i - 1, count), p);
                    assert!(dots.iter().all(|d| d.y > 0. && d.y < MAP_SIZE.y));
                    if count == SPOTS.len() {
                        assert!(dots.len() >= 4, "path {i} has only {} dots", dots.len());
                    }
                }
            }
        }
        assert_eq!(clock(75.), "1:15");
        assert_eq!(clock(-3.), "0:00");
    }
}

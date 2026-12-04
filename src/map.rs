//! The garden map: the gardens as stops along a winding path, one page per world. The sheep
//! stands at the next garden to play; the strip below tells about the garden that is pointed at
//! or focused.

use crate::{
    hud::{
        Action, CLAY, Chosen, INK, LINE, MUTED, PAPER, StarIcons, button, button_node, column,
        text_label,
    },
    level::{World, levels},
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
/// Where the gardens lie on the map, as a share of its width and height. The illustrations
/// of both worlds put their five garden spots here.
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

/// The world whose page the map shows.
#[derive(Resource, Default, PartialEq)]
pub struct MapPage(pub World);

/// The map's drawing area. Its content is rebuilt when the page turns.
#[derive(Component)]
struct MapBody;

/// The tab of a world's page above the map.
#[derive(Component)]
struct Tab(World);

/// Is this file in the asset folder? Pictures still on order in zeichnen.md are left out
/// instead of failing to load.
pub(crate) fn delivered(path: &str) -> bool {
    FileAssetReader::get_base_path()
        .join("assets")
        .join(path)
        .exists()
}

/// A world's map illustration, if it has been delivered, and the ground colour under it.
fn illustration(world: World) -> (Option<&'static str>, Color) {
    let (path, ground) = match world {
        World::Village => ("ui/map.png", Color::srgb(0.71, 0.80, 0.55)),
        World::Alm => ("ui/map_alm.png", Color::srgb(0.68, 0.80, 0.70)),
        World::Kueste => ("ui/map_kueste.png", Color::srgb(0.86, 0.82, 0.68)),
        World::Winter => ("ui/map_winter.png", Color::srgb(0.88, 0.91, 0.93)),
        World::Fruehling => ("ui/map_fruehling.png", Color::srgb(0.76, 0.86, 0.60)),
        World::Sommer => ("ui/map_sommer.png", Color::srgb(0.75, 0.89, 0.94)),
    };
    (delivered(path).then_some(path), ground)
}

/// A garden's preview picture, if it has been delivered.
fn preview(garden: usize) -> Option<String> {
    let path = format!("ui/garden{}.png", garden + 1);
    delivered(&path).then_some(path)
}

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
    app.init_resource::<MapPage>()
        .add_systems(OnEnter(Screen::Gardens), spawn)
        .add_systems(
            Update,
            (fill_map, bob_marker, show_info)
                .chain()
                .run_if(in_state(Screen::Gardens)),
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
    mut page: ResMut<MapPage>,
) {
    // The map opens on the world of the next garden.
    page.0 = World::of(progress.next_garden());
    let card = backdrop(&mut commands, Screen::Gardens, 1040.);
    commands.entity(card).with_children(|p| {
        p.spawn(Node {
            width: px(MAP_SIZE.x),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::SpaceBetween,
            ..default()
        })
        .with_children(|p| {
            p.spawn(text_label("Gärten", &fonts.title, 40., INK));
            tabs(p, &fonts);
        });
        p.spawn((
            MapBody,
            Node {
                width: px(MAP_SIZE.x),
                height: px(MAP_SIZE.y),
                border: UiRect::all(px(2)),
                border_radius: BorderRadius::all(px(7)),
                overflow: Overflow::clip(),
                flex_shrink: 0.,
                ..default()
            },
            BorderColor::all(LINE),
        ));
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

/// One tab per world. Mouse only, like the HUD bar: keys and bumpers turn the page.
fn tabs(p: &mut ChildSpawnerCommands, fonts: &Fonts) {
    p.spawn(Node {
        align_items: AlignItems::Center,
        column_gap: px(8),
        ..default()
    })
    .with_children(|p| {
        p.spawn(prompt(Glyph::PageLeft, 30.));
        for world in World::ALL {
            p.spawn((Tab(world), button(Action::World(world))))
                .insert(Node {
                    width: px(96),
                    ..button_node()
                })
                .with_children(|p| {
                    p.spawn(text_label(world.name(), &fonts.title, 19., INK));
                });
        }
        p.spawn(prompt(Glyph::PageRight, 30.));
    });
}

/// Draws the open page: illustration, path, stops and the sheep. Runs when the map opens and
/// whenever the page turns.
#[allow(clippy::too_many_arguments)]
fn fill_map(
    mut commands: Commands,
    page: Res<MapPage>,
    body: Single<(Entity, Ref<MapBody>)>,
    tabs: Query<(Entity, &Tab, Has<Chosen>)>,
    assets: Res<AssetServer>,
    fonts: Local<Fonts>,
    progress: Res<Progress>,
    stars: Res<StarIcons>,
) {
    let (body, made) = *body;
    if !page.is_changed() && !made.is_added() {
        return;
    }
    for (entity, tab, chosen) in &tabs {
        match (tab.0 == page.0, chosen) {
            (true, false) => {
                commands.entity(entity).insert(Chosen);
            }
            (false, true) => {
                commands.entity(entity).remove::<Chosen>();
            }
            _ => {}
        }
    }
    let gardens = page.0.gardens();
    let count = gardens.len();
    let next = progress.next_garden();
    // The focus starts on the next garden, or on the first of this world.
    let first = if gardens.contains(&next) {
        next
    } else {
        gardens[0]
    };
    let (picture, ground) = illustration(page.0);
    commands
        .entity(body)
        .despawn_children()
        .insert(BackgroundColor(ground));
    commands.entity(body).with_children(|p| {
        if let Some(picture) = picture {
            p.spawn((
                ImageNode::new(assets.load(picture)),
                at(MAP_SIZE / 2., MAP_SIZE),
                Pickable::IGNORE,
            ));
        }
        for (n, pair) in gardens.windows(2).enumerate() {
            let open = progress.unlocked(pair[1]);
            for dot in path(spot(n, count), spot(n + 1, count)) {
                let color = if open { CLAY } else { PAPER.with_alpha(0.7) };
                p.spawn((
                    round(dot, Vec2::splat(9.)),
                    BackgroundColor(color),
                    Pickable::IGNORE,
                ));
            }
        }
        for (n, &i) in gardens.iter().enumerate() {
            stop(
                p,
                &assets,
                &fonts,
                &stars,
                &progress,
                (i, spot(n, count)),
                levels()[i].name,
                i == first,
            );
        }
        if let Some(n) = gardens.iter().position(|&i| i == next) {
            let above = spot(n, count) - Vec2::new(0., MEDALLION * 0.5 + 30.);
            p.spawn((
                Marker,
                ImageNode::new(assets.load("portraits/sheep.png")),
                at(above, Vec2::splat(62.)),
                Pickable::IGNORE,
            ));
        }
    });
}

#[allow(clippy::too_many_arguments)]
fn stop(
    p: &mut ChildSpawnerCommands,
    assets: &AssetServer,
    fonts: &Fonts,
    stars: &StarIcons,
    progress: &Progress,
    (i, center): (usize, Vec2),
    name: &str,
    focused: bool,
) {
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
    medal.insert(Node {
        border: UiRect::all(px(4)),
        border_radius: BorderRadius::MAX,
        ..at(center, Vec2::splat(MEDALLION))
    });
    // Without its preview yet, the medallion is a plain disc.
    match preview(i) {
        Some(picture) => medal.insert(ImageNode {
            image: assets.load(picture),
            color: tint,
            rect: Some(middle),
            ..default()
        }),
        None => medal.insert(ImageNode::solid_color(tint.mix(&LINE, 0.6))),
    };
    if focused {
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
            align_items: AlignItems::Center,
            border_radius: BorderRadius::MAX,
            ..at(row, Vec2::new(64., 20.))
        },
        BackgroundColor(PAPER.with_alpha(0.94)),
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
            ImageNode::new(assets.load("ui/garden_cover.png")),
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
    mut image: Single<(Entity, &mut ImageNode), With<InfoImage>>,
    mut star_slots: Query<(&InfoStar, &mut ImageNode), Without<InfoImage>>,
    mut shown: Local<Option<(Entity, usize)>>,
) {
    let hovered = stops.iter().find(|(.., h)| h.get()).map(|(_, s, _)| s.0);
    let focused = stops
        .iter()
        .find(|(e, ..)| focus.get() == Some(*e))
        .map(|(_, s, _)| s.0);
    let (page, picture) = &mut *image;
    let previous = shown.filter(|(entity, _)| entity == page).map(|(_, i)| i);
    let garden = hovered
        .or(focused)
        .or(previous)
        .unwrap_or_else(|| progress.next_garden());
    if previous == Some(garden) && !progress.is_changed() {
        return;
    }
    *shown = Some((*page, garden));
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
    let tint = if open {
        Color::WHITE
    } else {
        Color::srgb(0.55, 0.57, 0.5)
    };
    // Without its preview yet, a plain panel fills the picture's place.
    (picture.image, picture.color, picture.image_mode) = match preview(garden) {
        Some(path) => (assets.load(path), tint, NodeImageMode::Auto),
        None => (
            Handle::default(),
            tint.mix(&LINE, 0.6),
            NodeImageMode::Stretch,
        ),
    };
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

    #[test]
    fn each_world_has_its_own_page_of_gardens() {
        // The worlds split the gardens in playing order, each fitting the five spots.
        let all: Vec<usize> = World::ALL.iter().flat_map(|w| w.gardens()).collect();
        assert_eq!(all, (0..levels().len()).collect::<Vec<_>>());
        for world in World::ALL {
            // The spring and summer pictures are still on order: their pages show plain ground
            // and discs.
            if !matches!(world, World::Fruehling | World::Sommer) {
                assert!(illustration(world).0.is_some());
                assert!(world.gardens().iter().all(|&i| preview(i).is_some()));
            }
            let count = world.gardens().len();
            assert!((1..=SPOTS.len()).contains(&count), "{world:?}: {count}");
            assert!(world.gardens().iter().all(|&i| World::of(i) == world));
        }
        assert_eq!(World::Village.beside(false), World::Village);
        assert_eq!(World::Village.beside(true), World::Alm);
        assert_eq!(World::Alm.beside(true), World::Kueste);
        assert_eq!(World::Kueste.beside(true), World::Winter);
        assert_eq!(World::Winter.beside(true), World::Fruehling);
        assert_eq!(World::Fruehling.beside(true), World::Sommer);
        assert_eq!(World::Sommer.beside(true), World::Sommer);
    }
}

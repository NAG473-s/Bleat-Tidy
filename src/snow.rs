//! The shared powder surface and the short-lived history of the goat's hoofprints.

use crate::{
    garden::{CELL, Garden, Kind},
    level::World,
    meadow::LevelPiece,
};
use bevy::{
    light::NotShadowCaster,
    mesh::morph::MeshMorphWeights,
    pbr::{ExtendedMaterial, MaterialExtension},
    prelude::*,
    render::render_resource::AsBindGroup,
    shader::ShaderRef,
};
use std::collections::HashMap;

#[derive(Asset, AsBindGroup, Clone, TypePath)]
pub struct Powder {}

impl MaterialExtension for Powder {
    fn fragment_shader() -> ShaderRef {
        "shaders/snow.wesl".into()
    }
}

pub type SnowMaterial = ExtendedMaterial<StandardMaterial, Powder>;

#[derive(Resource)]
pub struct SnowArt {
    caps: [Handle<Mesh>; 3],
    powder: Handle<SnowMaterial>,
    hoof: Handle<Mesh>,
    earth: Handle<StandardMaterial>,
}

pub fn setup(
    mut commands: Commands,
    assets: Res<AssetServer>,
    mut paints: ResMut<Assets<SnowMaterial>>,
) {
    commands.insert_resource(SnowArt {
        caps: std::array::from_fn(|i| {
            assets.load(format!("models/snow_cap.glb#Mesh{i}/Primitive0"))
        }),
        powder: paints.add(SnowMaterial {
            base: StandardMaterial {
                perceptual_roughness: 0.96,
                ..default()
            },
            extension: Powder {},
        }),
        hoof: assets.load("models/hoof_scrape.glb#Mesh0/Primitive0"),
        earth: assets.load("models/grass.glb#Material0/std"),
    });
}

const SIDES: [IVec2; 4] = [IVec2::X, IVec2::NEG_X, IVec2::Y, IVec2::NEG_Y];

#[derive(Component)]
pub struct Cap {
    index: usize,
    neighbours: [Option<usize>; 4],
    covered: bool,
    rim: u8,
}

impl Cap {
    fn exposed(&self, g: &Garden) -> u8 {
        self.neighbours
            .iter()
            .enumerate()
            .fold(0, |mask, (side, adjacent)| {
                let sheltered = adjacent.is_some_and(|i| g.cells[i].snow);
                mask | (u8::from(!sheltered) << side)
            })
    }
}

fn edge_weights(rim: u8) -> [f32; 4] {
    std::array::from_fn(|i| f32::from((rim >> i) & 1))
}

pub fn spawn(commands: &mut Commands, garden: &Garden, art: &SnowArt) {
    if garden.level().snow.is_empty() {
        return;
    }
    let grid = |p: Vec2| ((p + garden.level().half) / CELL).floor().as_ivec2();
    let cells: HashMap<_, _> = garden
        .cells
        .iter()
        .enumerate()
        .filter(|(_, c)| c.drift)
        .map(|(i, c)| (grid(c.pos), i))
        .collect();
    for (&at, &index) in &cells {
        let c = &garden.cells[index];
        let mut cap = Cap {
            index,
            neighbours: SIDES.map(|step| cells.get(&(at + step)).copied()),
            covered: c.snow,
            rim: 0,
        };
        cap.rim = cap.exposed(garden);
        commands.spawn((
            MeshMorphWeights::Value {
                weights: edge_weights(cap.rim).into(),
            },
            cap,
            LevelPiece,
            NotShadowCaster,
            if c.snow {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            },
            Mesh3d(art.caps[index % 3].clone()),
            MeshMaterial3d(art.powder.clone()),
            Transform::from_xyz(c.pos.x, 0., c.pos.y),
        ));
    }
}

/// Raise hooves and their shadow to the visible surface.
pub fn height(g: &Garden, pos: Vec2) -> f32 {
    if g.level().world != World::Winter {
        return 0.;
    }
    if g.on_ice(pos) {
        return 0.05;
    }
    if g.cells
        .iter()
        .any(|c| c.snow && (c.pos - pos).abs().max_element() < CELL * 0.5)
    {
        0.15
    } else {
        0.
    }
}

#[derive(Component)]
pub struct Print {
    cell: usize,
    time: f32,
}

#[derive(Default)]
pub struct Trail {
    level: Option<usize>,
    last_time: f32,
    last_step: Option<Vec2>,
    right: bool,
}

pub fn cover(
    mut commands: Commands,
    garden: Res<Garden>,
    art: Res<SnowArt>,
    mut trail: Local<Trail>,
    mut caps: Query<(&mut Cap, &mut Visibility, &mut MeshMorphWeights)>,
    prints: Query<(Entity, &Print)>,
) {
    if garden.level().world != World::Winter {
        return;
    }
    if trail.level != Some(garden.level) || garden.time < trail.last_time {
        *trail = Trail {
            level: Some(garden.level),
            ..default()
        };
    }
    trail.last_time = garden.time;
    let goat = &garden.animals[Kind::Goat.index()];
    let mut scraped = false;
    for (mut cap, mut visible, mut morphs) in &mut caps {
        let cell = &garden.cells[cap.index];
        if cell.snow != cap.covered {
            cap.covered = cell.snow;
            *visible = if cap.covered {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            };
            scraped |= !cell.snow && cell.pos.distance_squared(goat.pos) < 1.;
        }
        if cap.covered {
            let rim = cap.exposed(&garden);
            if cap.rim != rim {
                cap.rim = rim;
                if let MeshMorphWeights::Value { weights } = &mut *morphs {
                    weights.copy_from_slice(&edge_weights(rim));
                }
            }
        }
    }
    for (entity, mark) in &prints {
        let cell = &garden.cells[mark.cell];
        if cell.snow || cell.cut() || garden.time < mark.time {
            commands.entity(entity).despawn();
        }
    }
    if !scraped
        || goat.height() > 0.25
        || trail.last_step.is_some_and(|p| p.distance(goat.pos) < 0.53)
    {
        return;
    }
    let side = if trail.right { 0.14 } else { -0.14 };
    let pos = goat.pos - goat.facing * 0.19 + goat.facing.perp() * side;
    if let Some(cell) = garden.cells.iter().position(|c| {
        c.drift && !c.snow && !c.cut() && (c.pos - pos).abs().max_element() <= CELL * 0.5
    }) {
        commands.spawn((
            Print {
                cell,
                time: garden.time,
            },
            LevelPiece,
            NotShadowCaster,
            Mesh3d(art.hoof.clone()),
            MeshMaterial3d(art.earth.clone()),
            Transform::from_xyz(pos.x, 0.043, pos.y)
                .with_rotation(Quat::from_rotation_y(goat.facing.x.atan2(goat.facing.y))),
        ));
        trail.right = !trail.right;
        trail.last_step = Some(goat.pos);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_a_newly_exposed_border_drops_into_the_scrape() {
        let mut g = Garden::new(15);
        let covered: Vec<_> = (0..g.cells.len())
            .filter(|&i| g.cells[i].snow)
            .take(4)
            .collect();
        let tile = Cap {
            index: covered[0],
            neighbours: [Some(covered[1]), None, Some(covered[2]), Some(covered[3])],
            covered: true,
            rim: 0,
        };
        assert_eq!(edge_weights(tile.exposed(&g)), [0., 1., 0., 0.]);
        g.cells[covered[2]].snow = false;
        assert_eq!(edge_weights(tile.exposed(&g)), [0., 1., 1., 0.]);
        g.cells[covered[2]].snow = true;
        assert_eq!(edge_weights(tile.exposed(&g)), [0., 1., 0., 0.]);
    }
}

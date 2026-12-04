//! The summer's placeholder pieces, drawn from plain shapes until the models of zeichnen.md
//! (orders 54 to 63) arrive: cherry trees and their cherries, rose bushes with their thorny
//! seams, gates with plates and bead cords, seesaws with their landing arc, and the cherry-luck
//! disc under the sheep's mouth.

use crate::{
    garden::{CELL, CherryState, GLEE_BITE, Garden, Kind, MUZZLE, SEESAW_STAND},
    level::{Circle, Rect},
    meadow::LevelPiece,
};
use bevy::{light::NotShadowCaster, prelude::*};

/// Where the crown of a cherry tree sits and how big it is.
const CROWN_HEIGHT: f32 = 2.2;
const CROWN_RADIUS: f32 = 1.4;
/// Seconds a cherry takes to fall from the crown.
const FALL: f32 = 0.4;
/// How far a gate leaf swings open.
const SWING: f32 = 100f32.to_radians();
/// Beads in a cord from a plate to its gate, and in a seesaw's landing arc.
const CORD_BEADS: usize = 8;
const ARC_BEADS: usize = 8;

#[derive(Resource)]
pub struct SummerArt {
    cube: Handle<Mesh>,
    cylinder: Handle<Mesh>,
    sphere: Handle<Mesh>,
    ring: Handle<Mesh>,
    wood: Handle<StandardMaterial>,
    bark: Handle<StandardMaterial>,
    crown: Handle<StandardMaterial>,
    cherry: Handle<StandardMaterial>,
    leaves: Handle<StandardMaterial>,
    bloom: Handle<StandardMaterial>,
    seam: Handle<StandardMaterial>,
    stone: Handle<StandardMaterial>,
    gold: Handle<StandardMaterial>,
    glow: Handle<StandardMaterial>,
    bead: Handle<StandardMaterial>,
    pearl: Handle<StandardMaterial>,
    glee: Handle<StandardMaterial>,
}

fn matte(materials: &mut Assets<StandardMaterial>, hex: u32) -> Handle<StandardMaterial> {
    materials.add(StandardMaterial {
        base_color: Color::srgb_u8((hex >> 16) as u8, (hex >> 8) as u8, hex as u8),
        perceptual_roughness: 1.,
        ..default()
    })
}

fn veil(materials: &mut Assets<StandardMaterial>, color: Color) -> Handle<StandardMaterial> {
    materials.add(StandardMaterial {
        base_color: color,
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        ..default()
    })
}

pub fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let glow = materials.add(StandardMaterial {
        base_color: Color::srgb_u8(0xff, 0xd8, 0x5a),
        emissive: LinearRgba::rgb(1.6, 1.15, 0.25),
        unlit: true,
        ..default()
    });
    commands.insert_resource(SummerArt {
        cube: meshes.add(Cuboid::new(1., 1., 1.)),
        cylinder: meshes.add(Cylinder::new(0.5, 1.)),
        sphere: meshes.add(Sphere::new(0.5).mesh().ico(2).unwrap()),
        // A ring of radius 1 with a thin rim, scaled to each plate and seesaw end.
        ring: meshes.add(Torus::new(0.9, 1.)),
        wood: matte(&mut materials, 0x9c6b3f),
        bark: matte(&mut materials, 0x7a5636),
        crown: matte(&mut materials, 0x6f9f4c),
        cherry: matte(&mut materials, 0xc8243a),
        leaves: matte(&mut materials, 0x3f6b3a),
        bloom: matte(&mut materials, 0xe98aa8),
        seam: veil(&mut materials, Color::srgba(0.56, 0.24, 0.2, 0.38)),
        stone: matte(&mut materials, 0xa7a59c),
        gold: matte(&mut materials, 0xc9a23c),
        glow,
        bead: matte(&mut materials, 0x4a3a2c),
        pearl: matte(&mut materials, 0xf7f3e8),
        glee: veil(&mut materials, Color::srgba(0.95, 0.42, 0.55, 0.28)),
    });
}

/// A summer piece that changes while the garden is played.
#[derive(Component)]
pub enum Piece {
    Cherry {
        index: usize,
        shown: CherryState,
        fall: f32,
    },
    /// A gate leaf, swung open by `angle`.
    Leaf {
        gate: usize,
        angle: f32,
    },
    PlateRim {
        gate: usize,
        plate: usize,
    },
    Plank {
        seesaw: usize,
        tilt: f32,
    },
    EndRing {
        seesaw: usize,
        end: usize,
    },
    ArcBead(usize),
    Glee,
    /// The veil over an untrimmed thorny cell.
    Thorn(usize),
}

fn place(mesh: &Handle<Mesh>, paint: &Handle<StandardMaterial>, at: Transform) -> impl Bundle {
    (
        LevelPiece,
        Mesh3d(mesh.clone()),
        MeshMaterial3d(paint.clone()),
        at,
    )
}

/// Where a cherry hangs on the crown of its tree: low on the side it will fall to, just
/// outside the leaves so it shows.
fn hanging_spot(trunk: Circle, spot: Vec2) -> Vec3 {
    let out = (spot - trunk.pos).normalize_or(Vec2::X) * (CROWN_RADIUS * 0.95);
    Vec3::new(trunk.pos.x + out.x, CROWN_HEIGHT - 0.6, trunk.pos.y + out.y)
}

/// The two posts of a gate: at both ends of its opening's long side.
fn posts(opening: Rect) -> [Vec2; 2] {
    let long = if opening.half.x > opening.half.y {
        Vec2::X
    } else {
        Vec2::Y
    };
    let reach = opening.half.dot(long);
    [opening.pos - long * reach, opening.pos + long * reach]
}

/// Builds the summer pieces of the garden; nothing in the other worlds.
pub fn spawn(commands: &mut Commands, garden: &Garden, art: &SummerArt) {
    let level = garden.level();
    for tree in &level.cherry_trees {
        let trunk = level.trees[tree.tree];
        let at = Vec3::new(trunk.pos.x, 0., trunk.pos.y);
        commands.spawn(place(
            &art.cylinder,
            &art.bark,
            Transform::from_translation(at + Vec3::Y * 0.8).with_scale(Vec3::new(
                trunk.r * 0.7,
                1.6,
                trunk.r * 0.7,
            )),
        ));
        commands.spawn(place(
            &art.sphere,
            &art.crown,
            Transform::from_translation(at + Vec3::Y * CROWN_HEIGHT)
                .with_scale(Vec3::splat(CROWN_RADIUS * 2.)),
        ));
    }
    for (index, cherry) in garden.cherries.iter().enumerate() {
        let trunk = level.trees[level.cherry_trees[cherry.tree].tree];
        commands.spawn((
            Piece::Cherry {
                index,
                shown: CherryState::Hanging,
                fall: 0.,
            },
            NotShadowCaster,
            place(
                &art.sphere,
                &art.cherry,
                Transform::from_translation(hanging_spot(trunk, cherry.pos))
                    .with_scale(Vec3::splat(0.28)),
            ),
        ));
    }
    for rose in &level.roses {
        let bush = level.trees[rose.tree];
        let at = Vec3::new(bush.pos.x, 0., bush.pos.y);
        commands.spawn(place(
            &art.cylinder,
            &art.leaves,
            Transform::from_translation(at + Vec3::Y * 0.45).with_scale(Vec3::new(
                bush.r * 2.,
                0.9,
                bush.r * 2.,
            )),
        ));
        for k in 0..7 {
            let turn = k as f32 * std::f32::consts::TAU / 7.;
            let out = Vec2::new(turn.sin(), turn.cos()) * bush.r * 0.6;
            commands.spawn(place(
                &art.sphere,
                &art.bloom,
                Transform::from_xyz(bush.pos.x + out.x, 0.95, bush.pos.y + out.y)
                    .with_scale(Vec3::splat(0.26)),
            ));
        }
    }
    // A reddish veil over every thorny tuft until the goat trims it.
    for (index, cell) in garden.cells.iter().enumerate().filter(|(_, c)| c.thorny) {
        commands.spawn((
            Piece::Thorn(index),
            NotShadowCaster,
            place(
                &art.cube,
                &art.seam,
                Transform::from_xyz(cell.pos.x, 0.16, cell.pos.y).with_scale(Vec3::new(
                    CELL * 0.92,
                    0.01,
                    CELL * 0.92,
                )),
            ),
        ));
    }
    for (g, gate) in level.swing_gates.iter().enumerate() {
        let [a, b] = posts(gate.opening);
        for post in [a, b] {
            commands.spawn(place(
                &art.cylinder,
                &art.wood,
                Transform::from_xyz(post.x, 0.75, post.y).with_scale(Vec3::new(0.2, 1.5, 0.2)),
            ));
        }
        commands.spawn((
            Piece::Leaf { gate: g, angle: 0. },
            place(&art.cube, &art.wood, Transform::IDENTITY),
        ));
        for (p, plate) in gate.plates.iter().enumerate() {
            commands.spawn((
                NotShadowCaster,
                place(
                    &art.cylinder,
                    &art.stone,
                    Transform::from_xyz(plate.pos.x, 0.03, plate.pos.y).with_scale(Vec3::new(
                        plate.r * 2.,
                        0.06,
                        plate.r * 2.,
                    )),
                ),
            ));
            commands.spawn((
                Piece::PlateRim { gate: g, plate: p },
                NotShadowCaster,
                place(
                    &art.ring,
                    &art.gold,
                    Transform::from_xyz(plate.pos.x, 0.07, plate.pos.y)
                        .with_scale(Vec3::splat(plate.r)),
                ),
            ));
            // A cord of beads to the nearer post shows which gate the plate opens.
            let post = if a.distance(plate.pos) < b.distance(plate.pos) {
                a
            } else {
                b
            };
            for k in 1..CORD_BEADS {
                let p = plate.pos.lerp(post, k as f32 / CORD_BEADS as f32);
                commands.spawn((
                    NotShadowCaster,
                    place(
                        &art.sphere,
                        &art.bead,
                        Transform::from_xyz(p.x, 0.07, p.y).with_scale(Vec3::splat(0.15)),
                    ),
                ));
            }
        }
    }
    for (s, seesaw) in level.seesaws.iter().enumerate() {
        commands.spawn(place(
            &art.cylinder,
            &art.stone,
            Transform::from_xyz(seesaw.pivot.x, 0.38, seesaw.pivot.y)
                .with_scale(Vec3::new(0.3, 0.76, 0.3)),
        ));
        commands.spawn((
            Piece::Plank {
                seesaw: s,
                tilt: 0.,
            },
            place(&art.cube, &art.wood, Transform::IDENTITY),
        ));
        for (e, end) in seesaw.ends().into_iter().enumerate() {
            commands.spawn((
                Piece::EndRing { seesaw: s, end: e },
                NotShadowCaster,
                place(
                    &art.ring,
                    &art.gold,
                    Transform::from_xyz(end.x, 0.05, end.y).with_scale(Vec3::splat(SEESAW_STAND)),
                ),
            ));
        }
    }
    if !level.seesaws.is_empty() {
        for k in 0..ARC_BEADS {
            commands.spawn((
                Piece::ArcBead(k),
                NotShadowCaster,
                Visibility::Hidden,
                place(
                    &art.sphere,
                    &art.pearl,
                    Transform::from_scale(Vec3::splat(0.12)),
                ),
            ));
        }
    }
    if !level.cherry_trees.is_empty() {
        commands.spawn((
            Piece::Glee,
            NotShadowCaster,
            Visibility::Hidden,
            place(
                &art.cylinder,
                &art.glee,
                Transform::from_scale(Vec3::new(GLEE_BITE * 2., 0.02, GLEE_BITE * 2.)),
            ),
        ));
    }
}

/// The end of a seesaw the sheep stands on, and where the goat would send it from there.
fn sheep_on_seesaw(garden: &Garden) -> Option<(usize, usize, Vec2)> {
    let sheep = garden.animals[Kind::Sheep.index()].pos;
    if garden.flight.is_some() {
        return None;
    }
    let seesaws = &garden.level().seesaws;
    (0..seesaws.len()).find_map(|s| {
        let ends = seesaws[s].ends();
        let e = (0..2).find(|&e| ends[e].distance(sheep) < SEESAW_STAND)?;
        garden.landing(s, ends[1 - e]).map(|to| (s, e, to))
    })
}

/// Moves the summer pieces with the garden: falling cherries, swinging leaves, glowing plates
/// and rings, tipping planks, the landing arc and the luck disc.
pub fn animate(
    garden: Res<Garden>,
    time: Res<Time>,
    art: Res<SummerArt>,
    mut pieces: Query<(
        &mut Piece,
        &mut Transform,
        &mut Visibility,
        &mut MeshMaterial3d<StandardMaterial>,
    )>,
) {
    let dt = time.delta_secs().min(0.06);
    let level = garden.level();
    let standing = sheep_on_seesaw(&garden);
    let ease = 1. - (-dt * 10.).exp();
    let shown = |show: bool| {
        if show {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        }
    };
    for (mut piece, mut at, mut visible, mut paint) in &mut pieces {
        match &mut *piece {
            Piece::Cherry {
                index,
                shown: was,
                fall,
            } => {
                let Some(cherry) = garden.cherries.get(*index) else {
                    continue;
                };
                let trunk = level.trees[level.cherry_trees[cherry.tree].tree];
                if *was == CherryState::Hanging && cherry.state != CherryState::Hanging {
                    *fall = FALL;
                }
                *was = cherry.state;
                *fall = (*fall - dt).max(0.);
                let crown = hanging_spot(trunk, cherry.pos);
                let ground = Vec3::new(cherry.pos.x, 0.12, cherry.pos.y);
                at.translation = match cherry.state {
                    CherryState::Hanging => crown,
                    _ if *fall > 0. => {
                        let t = 1. - *fall / FALL;
                        crown.lerp(ground, t) + Vec3::Y * (t * std::f32::consts::PI).sin() * 0.4
                    }
                    _ => ground,
                };
                visible.set_if_neq(shown(cherry.state != CherryState::Gone || *fall > 0.));
            }
            Piece::Leaf { gate, angle } => {
                let Some(def) = level.swing_gates.get(*gate) else {
                    continue;
                };
                let target = if garden.swing_gate_open(*gate) {
                    SWING
                } else {
                    0.
                };
                *angle += (target - *angle) * ease;
                let [a, b] = posts(def.opening);
                let (hinge, other) = if def.hinge_right { (b, a) } else { (a, b) };
                let length = hinge.distance(other);
                let closed = (other - hinge).normalize_or(Vec2::X);
                let dir = closed * angle.cos() + def.out * angle.sin();
                let middle = hinge + dir * length / 2.;
                at.translation = Vec3::new(middle.x, 0.7, middle.y);
                at.rotation = Quat::from_rotation_y((-dir.y).atan2(dir.x));
                at.scale = Vec3::new(length, 1.2, 0.08);
            }
            Piece::PlateRim { gate, plate } => {
                let Some(def) = level.swing_gates.get(*gate) else {
                    continue;
                };
                let Some(&circle) = def.plates.get(*plate) else {
                    continue;
                };
                let weighed = [Kind::Sheep, Kind::Goat].into_iter().any(|kind| {
                    let a = &garden.animals[kind.index()];
                    a.height() < 0.25 && circle.contains(a.pos)
                }) || garden.bales.iter().any(|&b| circle.contains(b));
                let handle = if weighed { &art.glow } else { &art.gold };
                if paint.0 != *handle {
                    paint.0 = handle.clone();
                }
            }
            Piece::Plank { seesaw, tilt } => {
                let Some(def) = level.seesaws.get(*seesaw) else {
                    continue;
                };
                let down = garden.tilts.get(*seesaw).copied().unwrap_or(false);
                let target = if down { 0.21 } else { -0.21 };
                *tilt += (target - *tilt) * ease;
                let yaw = (-def.axis.y).atan2(def.axis.x);
                at.translation = Vec3::new(def.pivot.x, 0.8, def.pivot.y);
                at.rotation = Quat::from_rotation_y(yaw) * Quat::from_rotation_z(-*tilt);
                at.scale = Vec3::new(def.half_long * 2., 0.1, 0.4);
            }
            Piece::EndRing { seesaw, end } => {
                let lit = standing.is_some_and(|(s, e, _)| s == *seesaw && e == *end);
                let handle = if lit { &art.glow } else { &art.gold };
                if paint.0 != *handle {
                    paint.0 = handle.clone();
                }
            }
            Piece::ArcBead(k) => match standing {
                Some((s, e, to)) => {
                    let from = level.seesaws[s].ends()[e];
                    let t = (*k as f32 + 1.) / (ARC_BEADS as f32 + 1.);
                    let p = from.lerp(to, t);
                    let lift = (t * std::f32::consts::PI).sin() * 1.6;
                    at.translation = Vec3::new(p.x, 0.15 + lift, p.y);
                    visible.set_if_neq(Visibility::Inherited);
                }
                None => {
                    visible.set_if_neq(Visibility::Hidden);
                }
            },
            Piece::Thorn(index) => {
                let trimmed = garden.cells.get(*index).is_none_or(|c| c.cut());
                visible.set_if_neq(shown(!trimmed));
            }
            Piece::Glee => {
                let sheep = &garden.animals[Kind::Sheep.index()];
                let mouth = sheep.pos + sheep.facing * MUZZLE;
                at.translation = Vec3::new(mouth.x, 0.06, mouth.y);
                // It blinks in its last two seconds.
                let ending = garden.glee < 2. && (time.elapsed_secs() * 6.).fract() < 0.35;
                let lit = garden.glee > 0. && garden.flight.is_none() && !ending;
                visible.set_if_neq(shown(lit && !garden.finished));
            }
        }
    }
}

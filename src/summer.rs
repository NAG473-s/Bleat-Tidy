//! The moving parts of the estate: fruit trees, hinged gates, pressure plates and seesaws.

use crate::{
    garden::{CherryState, GLEE_BITE, Garden, Kind, MUZZLE, SEESAW_STAND},
    level::{Circle, Rect},
    meadow::LevelPiece,
};
use bevy::{light::NotShadowCaster, mesh::morph::MeshMorphWeights, prelude::*};

/// Seconds a cherry takes to fall from the crown.
const FALL: f32 = 0.4;
/// How far a gate leaf swings open.
const SWING: f32 = 100f32.to_radians();
const ARC_BEADS: usize = 8;

#[derive(Resource)]
pub struct SummerArt {
    tree: Handle<Mesh>,
    fruit: Handle<Mesh>,
    cherry: Handle<Mesh>,
    roses: [Handle<Mesh>; 3],
    gate: Handle<Mesh>,
    post: Handle<Mesh>,
    plate: Handle<Mesh>,
    chain: Handle<Mesh>,
    stand: Handle<Mesh>,
    plank: Handle<Mesh>,
    pigment: Handle<StandardMaterial>,
    cylinder: Handle<Mesh>,
    sphere: Handle<Mesh>,
    ring: Handle<Mesh>,
    gold: Handle<StandardMaterial>,
    glow: Handle<StandardMaterial>,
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
    assets: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let glow = materials.add(StandardMaterial {
        base_color: Color::srgb_u8(0xff, 0xd8, 0x5a),
        emissive: LinearRgba::rgb(1.6, 1.15, 0.25),
        unlit: true,
        ..default()
    });
    let mesh = |name: &str, i: usize| assets.load(format!("models/{name}.glb#Mesh{i}/Primitive0"));
    commands.insert_resource(SummerArt {
        tree: mesh("cherry_tree", 0),
        fruit: mesh("cherry_tree", 1),
        cherry: mesh("cherry", 0),
        roses: std::array::from_fn(|i| mesh("rose_bush", i)),
        gate: mesh("swing_gate", 0),
        post: mesh("gate_post", 0),
        plate: mesh("pressure_plate", 0),
        chain: mesh("pressure_plate", 1),
        stand: mesh("seesaw", 0),
        plank: mesh("seesaw", 1),
        pigment: materials.add(StandardMaterial {
            perceptual_roughness: 1.,
            reflectance: 0.,
            ..default()
        }),
        cylinder: meshes.add(Cylinder::new(0.5, 1.)),
        sphere: meshes.add(Sphere::new(0.5).mesh().ico(2).unwrap()),
        ring: meshes.add(Torus::new(0.9, 1.)),
        gold: matte(&mut materials, 0xc9a23c),
        glow,
        pearl: matte(&mut materials, 0xf7f3e8),
        glee: veil(&mut materials, Color::srgba(0.95, 0.42, 0.55, 0.28)),
    });
}

/// A summer piece that changes while the garden is played.
#[derive(Component)]
pub enum Piece {
    Crown {
        tree: usize,
        laden: bool,
        shake: f32,
    },
    Hanging(usize),
    Treadle {
        gate: usize,
        plate: usize,
    },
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
    let out = (spot - trunk.pos).normalize_or(Vec2::X) * (trunk.r * 2.25);
    Vec3::new(trunk.pos.x + out.x, trunk.r * 3.25, trunk.pos.y + out.y)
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
    for (index, tree) in level.cherry_trees.iter().enumerate() {
        let trunk = level.trees[tree.tree];
        let at = Transform::from_xyz(trunk.pos.x, 0., trunk.pos.y).with_scale(Vec3::splat(trunk.r));
        commands.spawn((
            Piece::Crown {
                tree: index,
                laden: true,
                shake: 0.,
            },
            MeshMorphWeights::Value { weights: vec![0.] },
            place(&art.tree, &art.pigment, at),
        ));
        commands.spawn((Piece::Hanging(index), place(&art.fruit, &art.pigment, at)));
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
            Visibility::Hidden,
            place(
                &art.cherry,
                &art.pigment,
                Transform::from_translation(hanging_spot(trunk, cherry.pos))
                    .with_scale(Vec3::splat(5.5)),
            ),
        ));
    }
    for (i, rose) in level.roses.iter().enumerate() {
        let bush = level.trees[rose.tree];
        commands.spawn(place(
            &art.roses[i % 3],
            &art.pigment,
            Transform::from_xyz(bush.pos.x, 0., bush.pos.y)
                .with_rotation(Quat::from_rotation_y(i as f32 * 2.4))
                .with_scale(Vec3::splat(bush.r)),
        ));
    }
    for (g, gate) in level.swing_gates.iter().enumerate() {
        let [a, b] = posts(gate.opening);
        for post in [a, b] {
            commands.spawn(place(
                &art.post,
                &art.pigment,
                Transform::from_xyz(post.x, 0., post.y),
            ));
        }
        commands.spawn((
            Piece::Leaf { gate: g, angle: 0. },
            place(&art.gate, &art.pigment, Transform::IDENTITY),
        ));
        for (p, plate) in gate.plates.iter().enumerate() {
            commands.spawn((
                Piece::Treadle { gate: g, plate: p },
                MeshMorphWeights::Value { weights: vec![0.] },
                place(
                    &art.plate,
                    &art.pigment,
                    Transform::from_xyz(plate.pos.x, 0.04, plate.pos.y)
                        .with_scale(Vec3::splat(plate.r / 0.6)),
                ),
            ));
            commands.spawn((
                Piece::PlateRim { gate: g, plate: p },
                NotShadowCaster,
                place(
                    &art.ring,
                    &art.gold,
                    Transform::from_xyz(plate.pos.x, 0.12, plate.pos.y)
                        .with_scale(Vec3::splat(plate.r)),
                ),
            ));
            let post = if a.distance(plate.pos) < b.distance(plate.pos) {
                a
            } else {
                b
            };
            let delta = post - plate.pos;
            let dir = delta.normalize_or(Vec2::X);
            let start = plate.pos + dir * plate.r;
            let span = (delta.length() - plate.r - 0.10).max(0.);
            let pieces = span.ceil() as usize;
            for k in 0..pieces {
                let length = span / pieces as f32;
                let origin = start + dir * (k as f32 * length);
                commands.spawn((
                    NotShadowCaster,
                    place(
                        &art.chain,
                        &art.pigment,
                        Transform::from_xyz(origin.x, 0.05, origin.y)
                            .with_rotation(Quat::from_rotation_y((-dir.y).atan2(dir.x)))
                            .with_scale(Vec3::new(length / 1.12, 1., 1.)),
                    ),
                ));
            }
        }
    }
    for (s, seesaw) in level.seesaws.iter().enumerate() {
        commands.spawn(place(
            &art.stand,
            &art.pigment,
            Transform::from_xyz(seesaw.pivot.x, 0., seesaw.pivot.y)
                .with_rotation(Quat::from_rotation_y((-seesaw.axis.y).atan2(seesaw.axis.x))),
        ));
        commands.spawn((
            Piece::Plank {
                seesaw: s,
                tilt: 0.,
            },
            place(&art.plank, &art.pigment, Transform::IDENTITY),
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
#[allow(clippy::type_complexity)]
pub fn animate(
    garden: Res<Garden>,
    time: Res<Time>,
    art: Res<SummerArt>,
    mut pieces: Query<(
        &mut Piece,
        &mut Transform,
        &mut Visibility,
        &mut MeshMaterial3d<StandardMaterial>,
        Option<&mut MeshMorphWeights>,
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
    let laden = |tree: usize| {
        garden
            .cherries
            .iter()
            .any(|c| c.tree == tree && c.state == CherryState::Hanging)
    };
    for (mut piece, mut at, mut visible, mut paint, morph) in &mut pieces {
        match &mut *piece {
            Piece::Crown {
                tree,
                laden: was,
                shake,
            } => {
                let ripe = laden(*tree);
                if *was && !ripe {
                    *shake = 0.65;
                }
                if ripe {
                    *shake = 0.;
                }
                *was = ripe;
                *shake = (*shake - dt).max(0.);
                if let Some(MeshMorphWeights::Value { weights }) = morph.map(|m| m.into_inner()) {
                    weights[0] = (*shake * 23.).sin() * (*shake / 0.65);
                }
            }
            Piece::Hanging(tree) => {
                visible.set_if_neq(shown(laden(*tree)));
            }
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
                let ground = Vec3::new(cherry.pos.x, 0.10, cherry.pos.y);
                at.translation = match cherry.state {
                    CherryState::Hanging => crown,
                    _ if *fall > 0. => {
                        let t = 1. - *fall / FALL;
                        crown.lerp(ground, t) + Vec3::Y * (t * std::f32::consts::PI).sin() * 0.4
                    }
                    _ => ground,
                };
                visible.set_if_neq(shown(
                    cherry.state == CherryState::Lying
                        || (cherry.state != CherryState::Hanging && *fall > 0.),
                ));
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
                at.translation = Vec3::new(hinge.x, 0., hinge.y);
                at.rotation = Quat::from_rotation_y((-dir.y).atan2(dir.x));
                at.scale = Vec3::new(length / 1.6, 1., 1.);
            }
            Piece::PlateRim { gate, plate } | Piece::Treadle { gate, plate } => {
                let Some(def) = level.swing_gates.get(*gate) else {
                    continue;
                };
                let Some(&circle) = def.plates.get(*plate) else {
                    continue;
                };
                let weighed = garden.plate_weighed(circle);
                if let Some(MeshMorphWeights::Value { weights }) = morph.map(|m| m.into_inner()) {
                    weights[0] += (f32::from(weighed) - weights[0]) * ease;
                    continue;
                }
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
                at.scale = Vec3::new(def.half_long * 2. / 3.6, 1., 1.);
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

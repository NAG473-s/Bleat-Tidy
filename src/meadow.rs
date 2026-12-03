use crate::{
    Sounds,
    garden::{CellKind, Garden, Kind, Spray},
    level::{Circle, HALF, Look, Rect, WeedKind},
};
use bevy::{
    camera::ScalingMode,
    core_pipeline::tonemapping::{DebandDither, Tonemapping},
    light::{CascadeShadowConfigBuilder, DirectionalLightShadowMap, NotShadowCaster},
    prelude::*,
};

#[derive(Component)]
pub struct Model(Kind);
#[derive(Component)]
pub struct Marker(Kind);
#[derive(Component)]
pub struct Shadow(Kind);
/// Everything that belongs to the current garden and goes when another one is loaded.
#[derive(Component)]
pub struct LevelPiece;
#[derive(Component)]
pub struct Tuft {
    index: usize,
    /// The turn it was planted with; the wind sways it around that.
    yaw: f32,
    variety: usize,
}
/// The mown stripe under a lawn cell: light or dark, like the lanes of a lawnmower.
#[derive(Component)]
pub struct Stripe {
    index: usize,
    yaw: f32,
    cut: bool,
}

#[derive(Component)]
pub struct PicnicPiece {
    /// None is the blanket, the three numbered meshes are its guests.
    guest: Option<usize>,
}

#[derive(Component)]
pub struct WaterJets(usize);

/// How long ago the garden was finished. The animals cheer and confetti flies before the stars
/// appear.
#[derive(Resource, Default)]
pub struct Celebration {
    pub since: Option<f32>,
    walks: [Vec<Vec2>; 2],
    level: Option<usize>,
}

pub const PICNIC_SEATS: [(Kind, Vec2); 2] = [
    (Kind::Sheep, Vec2::new(-1.06, -0.64)),
    (Kind::Goat, Vec2::new(1.04, -0.78)),
];

/// The stars wait this long after a garden is finished.
pub const CHEER_SECONDS: f32 = 4.3;
#[derive(Component)]
pub struct WeedPiece {
    index: usize,
    radius: f32,
}
#[derive(Component)]
pub struct WetZone(usize);
#[derive(Component)]
pub struct Clipping {
    velocity: Vec3,
    life: f32,
}

#[derive(Clone, Copy)]
pub enum Chip {
    Grass,
    Berry,
    Petal,
}

#[derive(Resource)]
pub struct Effects {
    chip: Handle<Mesh>,
    green: Handle<StandardMaterial>,
    purple: Handle<StandardMaterial>,
    pink: Handle<StandardMaterial>,
    confetti: Vec<Handle<StandardMaterial>>,
}

/// Meshes and materials the gardens are built from.
#[derive(Resource)]
pub struct Kit {
    pigment: Handle<StandardMaterial>,
    grass: [Handle<Mesh>; 3],
    stubble: Handle<Mesh>,
    undergrowth: Handle<Mesh>,
    ground_paint: Handle<StandardMaterial>,
    cut_ground: Handle<Mesh>,
    picnic: Handle<Mesh>,
    guests: [Handle<Mesh>; 3],
    jets: Handle<Mesh>,
    grass_paint: Handle<StandardMaterial>,
    tall_grass: Handle<Mesh>,
    bramble: Handle<Mesh>,
    cube: Handle<Mesh>,
    cylinder: Handle<Mesh>,
    sphere: Handle<Mesh>,
    cone: Handle<Mesh>,
    lawn: Handle<StandardMaterial>,
    soil: Handle<StandardMaterial>,
    wood: Handle<StandardMaterial>,
    stone: Handle<StandardMaterial>,
    hedge: Handle<StandardMaterial>,
    crown: Handle<StandardMaterial>,
    gravel: Handle<StandardMaterial>,
    gnome: Handle<StandardMaterial>,
    thistle: Handle<Mesh>,
    sprinkler: Handle<Mesh>,
    water: Handle<StandardMaterial>,
    blossoms: [Handle<Mesh>; 3],
    stripe_light: Handle<StandardMaterial>,
    stripe_dark: Handle<StandardMaterial>,
}

fn matte(hex: u32) -> StandardMaterial {
    StandardMaterial {
        base_color: Color::srgb_u8((hex >> 16) as u8, (hex >> 8) as u8, hex as u8),
        perceptual_roughness: 1.,
        ..default()
    }
}

pub fn setup(
    mut commands: Commands,
    assets: Res<AssetServer>,
    garden: Res<Garden>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.insert_resource(ClearColor(Color::srgb_u8(180, 191, 160)));
    commands.insert_resource(GlobalAmbientLight {
        color: Color::srgb_u8(242, 246, 245),
        brightness: 325.,
        ..default()
    });
    commands.insert_resource(DirectionalLightShadowMap { size: 2048 });
    commands.spawn((
        DirectionalLight {
            illuminance: 3450.,
            color: Color::srgb_u8(255, 248, 231),
            shadow_maps_enabled: true,
            ..default()
        },
        CascadeShadowConfigBuilder {
            num_cascades: 1,
            maximum_distance: 65.,
            ..default()
        }
        .build(),
        Transform::from_xyz(-11., 18., 6.).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    commands.spawn((
        Camera3d::default(),
        Msaa::Sample4,
        // Flat colours straight from the palette: no tonemapping, and dithering would do nothing.
        Tonemapping::None,
        DebandDither::Disabled,
        Projection::Orthographic(OrthographicProjection {
            scaling_mode: ScalingMode::AutoMin {
                min_width: 25.7,
                min_height: 16.0,
            },
            ..OrthographicProjection::default_3d()
        }),
        garden_camera(),
    ));
    let pigment: Handle<StandardMaterial> = assets.load("models/grass.glb#Material0/std");
    commands.spawn((
        Mesh3d(assets.load("models/tabletop.glb#Mesh0/Primitive0")),
        MeshMaterial3d(pigment.clone()),
        Transform::from_xyz(0., -1.10, 0.),
    ));
    let ring = meshes.add(Torus::new(0.78, 0.825));
    let shade = meshes.add(Cylinder::new(0.59, 0.016));
    let shadow_paint = materials.add(matte(0x779659));
    for (kind, path, mark) in [
        (Kind::Sheep, "models/sheep.glb#Mesh0/Primitive0", 0xffd376),
        (Kind::Goat, "models/goat.glb#Mesh0/Primitive0", 0x62c5b4),
    ] {
        let p = garden.animals[kind.index()].pos;
        commands.spawn((
            Model(kind),
            Mesh3d(assets.load(path)),
            MeshMaterial3d(pigment.clone()),
            Transform::from_xyz(p.x, 0.04, p.y),
        ));
        commands.spawn((
            Marker(kind),
            Mesh3d(ring.clone()),
            MeshMaterial3d(materials.add(StandardMaterial {
                unlit: true,
                ..matte(mark)
            })),
            Transform::from_xyz(p.x, 0.060, p.y),
        ));
        commands.spawn((
            Shadow(kind),
            Mesh3d(shade.clone()),
            MeshMaterial3d(shadow_paint.clone()),
            Transform::from_xyz(p.x, 0.046, p.y).with_scale(Vec3::new(1., 1., 1.24)),
        ));
    }
    commands.insert_resource(Effects {
        chip: meshes.add(Sphere::new(0.085).mesh().ico(0).unwrap()),
        green: materials.add(matte(0xc5d67a)),
        purple: materials.add(matte(0xa77584)),
        pink: materials.add(matte(0xe79bb3)),
        confetti: [0xc26140, 0xf2d26b, 0xe79bb3, 0xfaf5e6, 0x62c5b4, 0xc5d67a]
            .map(|c| materials.add(matte(c)))
            .to_vec(),
    });
    commands.insert_resource(Kit {
        pigment,
        grass: ["grass", "grass_fine", "grass_clover"]
            .map(|name| assets.load(format!("models/{name}.glb#Mesh0/Primitive0"))),
        undergrowth: assets.load("models/undergrowth.glb#Mesh0/Primitive0"),
        ground_paint: materials.add(StandardMaterial {
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            ..default()
        }),
        cut_ground: meshes.add(Plane3d::default().mesh().size(0.87, 0.87)),
        stubble: assets.load("models/stubble.glb#Mesh0/Primitive0"),
        picnic: assets.load("models/picnic.glb#Mesh0/Primitive0"),
        guests: [0, 1, 2].map(|i| assets.load(format!("models/guests.glb#Mesh{i}/Primitive0"))),
        jets: assets.load("models/spray.glb#Mesh0/Primitive0"),
        grass_paint: materials.add(StandardMaterial {
            unlit: true,
            cull_mode: None,
            ..default()
        }),
        tall_grass: assets.load("models/tall_grass.glb#Mesh0/Primitive0"),
        bramble: assets.load("models/bramble.glb#Mesh0/Primitive0"),
        cube: meshes.add(Cuboid::new(1., 1., 1.)),
        cylinder: meshes.add(Cylinder::new(0.5, 1.)),
        sphere: meshes.add(Sphere::new(0.5).mesh().ico(2).unwrap()),
        cone: meshes.add(Cone::new(0.5, 1.)),
        lawn: materials.add(matte(0x9cbb6c)),
        soil: materials.add(matte(0x8a6a4a)),
        wood: materials.add(matte(0xb08a5a)),
        stone: materials.add(matte(0xa9a99e)),
        hedge: materials.add(matte(0x5f8a4a)),
        crown: materials.add(matte(0x87ad62)),
        gravel: materials.add(matte(0xd9cfb4)),
        gnome: materials.add(matte(0xc4553a)),
        thistle: assets.load("models/thistle.glb#Mesh0/Primitive0"),
        sprinkler: assets.load("models/sprinkler.glb#Mesh0/Primitive0"),
        water: materials.add(StandardMaterial {
            base_color: Color::srgba(0.34, 0.72, 0.76, 0.24),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            ..default()
        }),
        blossoms: [
            assets.load("models/flower_pink.glb#Mesh0/Primitive0"),
            assets.load("models/flower_yellow.glb#Mesh0/Primitive0"),
            assets.load("models/flower_white.glb#Mesh0/Primitive0"),
        ],
        // A thin veil over the lawn, so the stripes work on every garden's green.
        stripe_light: materials.add(StandardMaterial {
            base_color: Color::srgba(0.96, 0.94, 0.62, 0.21),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            ..default()
        }),
        stripe_dark: materials.add(StandardMaterial {
            base_color: Color::srgba(0.18, 0.35, 0.19, 0.19),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            ..default()
        }),
    });
    commands.insert_resource(Sounds {
        grass: assets.load("audio/grass.wav"),
        berries: assets.load("audio/berry.wav"),
        finish: assets.load("audio/finish.wav"),
        bleat: assets.load("audio/bleat.wav"),
    });
}

fn piece(mesh: &Handle<Mesh>, paint: &Handle<StandardMaterial>, at: Transform) -> impl Bundle {
    (
        LevelPiece,
        Mesh3d(mesh.clone()),
        MeshMaterial3d(paint.clone()),
        at,
    )
}

/// A box standing on the lawn.
fn slab(kit: &Kit, paint: &Handle<StandardMaterial>, r: Rect, height: f32) -> impl Bundle {
    piece(
        &kit.cube,
        paint,
        Transform::from_xyz(r.pos.x, height / 2., r.pos.y).with_scale(Vec3::new(
            r.half.x * 2.,
            height,
            r.half.y * 2.,
        )),
    )
}

fn disc(kit: &Kit, paint: &Handle<StandardMaterial>, c: Circle, y: f32) -> impl Bundle {
    piece(
        &kit.cylinder,
        paint,
        Transform::from_xyz(c.pos.x, y, c.pos.y).with_scale(Vec3::new(c.r * 2., 0.04, c.r * 2.)),
    )
}

/// Rebuilds the scene whenever another garden is loaded, also on the guest of an online game.
pub fn build_level(
    mut commands: Commands,
    assets: Res<AssetServer>,
    garden: Res<Garden>,
    kit: Res<Kit>,
    old: Query<Entity, With<LevelPiece>>,
    mut built: Local<Option<usize>>,
) {
    if *built == Some(garden.level) {
        return;
    }
    *built = Some(garden.level);
    for entity in &old {
        commands.entity(entity).despawn();
    }
    let level = garden.level();
    match level.look {
        Look::Model(path) => {
            commands.spawn((
                LevelPiece,
                Mesh3d(assets.load(path)),
                MeshMaterial3d(kit.pigment.clone()),
            ));
        }
        Look::Shapes => shapes(&mut commands, &kit, &garden),
    }
    if let Some(pos) = level.picnic {
        for (guest, mesh) in std::iter::once((None, &kit.picnic))
            .chain(kit.guests.iter().enumerate().map(|(i, m)| (Some(i), m)))
        {
            commands.spawn((
                PicnicPiece { guest },
                Visibility::Hidden,
                piece(mesh, &kit.pigment, Transform::from_xyz(pos.x, 0.05, pos.y)),
            ));
        }
    }
    for (i, weed) in level.weeds.iter().enumerate() {
        let (mesh, radius) = match weed.kind {
            WeedKind::Bramble => (&kit.bramble, 1.),
            WeedKind::Thistle => (&kit.thistle, weed.spot.r),
        };
        let at = Transform::from_xyz(weed.spot.pos.x, 0.02, weed.spot.pos.y)
            .with_rotation(Quat::from_rotation_y(i as f32 * 2.3));
        commands.spawn((
            WeedPiece { index: i, radius },
            piece(mesh, &kit.pigment, at),
        ));
    }
    for (i, cell) in garden.cells.iter().enumerate() {
        // A reproducible planting pattern on both peers, with continuous orientation.
        let seed = (i as u32 + garden.level as u32 * 283 + 1).wrapping_mul(0x9e37_79b9);
        let seed = (seed ^ (seed >> 16)).wrapping_mul(0x85eb_ca6b);
        let variety = ((seed >> 12) as usize) % kit.grass.len();
        let angle = (seed & 0xffff) as f32 * (std::f32::consts::TAU / 65536.);
        let (mesh, paint, height) = match cell.kind {
            CellKind::Tall => (&kit.tall_grass, &kit.grass_paint, 0.028),
            CellKind::Grass => (&kit.grass[variety], &kit.grass_paint, 0.028),
            CellKind::Flower => (&kit.blossoms[i % kit.blossoms.len()], &kit.pigment, 0.072),
        };
        let at = Transform::from_xyz(cell.pos.x, height, cell.pos.y)
            .with_rotation(Quat::from_rotation_y(angle));
        commands.spawn((
            Tuft {
                index: i,
                yaw: angle,
                variety,
            },
            NotShadowCaster,
            piece(mesh, paint, at),
        ));
        if cell.kind != CellKind::Flower {
            let ground = Transform::from_xyz(cell.pos.x, 0.034, cell.pos.y)
                .with_rotation(Quat::from_rotation_y(angle));
            commands.spawn((
                Stripe {
                    index: i,
                    yaw: angle,
                    cut: false,
                },
                NotShadowCaster,
                piece(&kit.undergrowth, &kit.ground_paint, ground),
            ));
        }
    }
    for (i, s) in level.sprinklers.iter().enumerate() {
        commands.spawn(piece(
            &kit.sprinkler,
            &kit.pigment,
            Transform::from_xyz(s.spot.pos.x, 0.028, s.spot.pos.y),
        ));
        commands.spawn((
            WaterJets(i),
            NotShadowCaster,
            Visibility::Hidden,
            piece(
                &kit.jets,
                &kit.pigment,
                Transform::from_xyz(s.spot.pos.x, 0.03, s.spot.pos.y)
                    .with_scale(Vec3::new(s.spot.r, 1., s.spot.r)),
            ),
        ));
        commands.spawn((
            WetZone(i),
            NotShadowCaster,
            disc(&kit, &kit.water, s.spot, 0.09),
        ));
    }
}

/// The stand-in for a garden without a Blender model: lawn, fence, walls and props as plain
/// boxes, cylinders and balls in the game's colours.
fn shapes(commands: &mut Commands, kit: &Kit, garden: &Garden) {
    let level = garden.level();
    let outer = Rect {
        pos: Vec2::ZERO,
        half: HALF + 0.45,
    };
    commands.spawn(piece(
        &kit.cube,
        &kit.lawn,
        Transform::from_xyz(0., -0.2, 0.).with_scale(Vec3::new(
            outer.half.x * 2.,
            0.4,
            outer.half.y * 2.,
        )),
    ));
    commands.spawn(piece(
        &kit.cube,
        &kit.soil,
        Transform::from_xyz(0., -0.62, 0.).with_scale(Vec3::new(
            outer.half.x * 2. + 0.1,
            0.45,
            outer.half.y * 2. + 0.1,
        )),
    ));
    let fence = HALF + 0.25;
    for (pos, half) in [
        (Vec2::new(0., -fence.y), Vec2::new(fence.x, 0.05)),
        (Vec2::new(0., fence.y), Vec2::new(fence.x, 0.05)),
        (Vec2::new(-fence.x, 0.), Vec2::new(0.05, fence.y)),
        (Vec2::new(fence.x, 0.), Vec2::new(0.05, fence.y)),
    ] {
        commands.spawn(slab(kit, &kit.wood, Rect { pos, half }, 0.45));
    }
    for wall in &level.walls {
        let body = wall.body;
        // Leave the gap open; the brambles fill it.
        let pieces = match wall.gap {
            Some(gap) if body.half.x > body.half.y => {
                let left = Rect {
                    pos: Vec2::new((-HALF.x - 0.3 + gap.pos.x - gap.half.x) / 2., body.pos.y),
                    half: Vec2::new((gap.pos.x - gap.half.x + HALF.x + 0.3) / 2., body.half.y),
                };
                let right = Rect {
                    pos: Vec2::new((HALF.x + 0.3 + gap.pos.x + gap.half.x) / 2., body.pos.y),
                    half: Vec2::new((HALF.x + 0.3 - gap.pos.x - gap.half.x) / 2., body.half.y),
                };
                vec![left, right]
            }
            Some(gap) => {
                let top = Rect {
                    pos: Vec2::new(body.pos.x, (-HALF.y - 0.3 + gap.pos.y - gap.half.y) / 2.),
                    half: Vec2::new(body.half.x, (gap.pos.y - gap.half.y + HALF.y + 0.3) / 2.),
                };
                let bottom = Rect {
                    pos: Vec2::new(body.pos.x, (HALF.y + 0.3 + gap.pos.y + gap.half.y) / 2.),
                    half: Vec2::new(body.half.x, (HALF.y + 0.3 - gap.pos.y - gap.half.y) / 2.),
                };
                vec![top, bottom]
            }
            None => vec![body],
        };
        for r in pieces {
            commands.spawn(slab(kit, &kit.stone, r, 0.55));
        }
    }
    for &tree in &level.trees {
        let at = Transform::from_xyz(tree.pos.x, 0., tree.pos.y);
        if tree.r >= 1. {
            // A fountain: stone basin with water.
            commands.spawn(piece(
                &kit.cylinder,
                &kit.stone,
                at.with_translation(at.translation.with_y(0.25))
                    .with_scale(Vec3::new(tree.r * 2., 0.5, tree.r * 2.)),
            ));
            commands.spawn(disc(
                kit,
                &kit.water,
                Circle {
                    r: tree.r - 0.15,
                    ..tree
                },
                0.52,
            ));
        } else if tree.r >= 0.45 {
            commands.spawn(piece(
                &kit.cylinder,
                &kit.wood,
                at.with_translation(at.translation.with_y(0.65))
                    .with_scale(Vec3::new(0.36, 1.3, 0.36)),
            ));
            commands.spawn(piece(
                &kit.sphere,
                &kit.crown,
                at.with_translation(at.translation.with_y(1.75))
                    .with_scale(Vec3::splat(tree.r * 3.2)),
            ));
        } else {
            // Gnomes and statues.
            commands.spawn(piece(
                &kit.cone,
                &kit.gnome,
                at.with_translation(at.translation.with_y(0.4))
                    .with_scale(Vec3::new(tree.r * 2., 0.8, tree.r * 2.)),
            ));
        }
    }
    for &block in &level.blocks {
        let hedge = block.half.min_element() < 0.4 && block.half.max_element() > 1.2;
        if hedge {
            commands.spawn(slab(kit, &kit.hedge, block, 0.9));
        } else {
            commands.spawn(slab(kit, &kit.wood, block, 0.7));
        }
    }
    for &bed in &level.flowers {
        commands.spawn(disc(kit, &kit.soil, bed, 0.03));
    }
    for &path in &level.bare {
        commands.spawn(slab(kit, &kit.gravel, path, 0.04));
    }
}

#[allow(clippy::type_complexity)]
pub fn animate(
    garden: Res<Garden>,
    time: Res<Time>,
    kit: Res<Kit>,
    celebration: Res<Celebration>,
    mut parts: Query<(
        &mut Transform,
        &mut Visibility,
        &mut Mesh3d,
        AnyOf<(&Model, &Tuft, &WeedPiece, &WetZone, &Marker, &Shadow)>,
    )>,
) {
    let dt = time.delta_secs().min(0.06);
    let shown = |show: bool| {
        if show {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        }
    };
    for (mut t, mut v, mut mesh, parts) in &mut parts {
        match parts {
            (Some(model), ..) => {
                let a = &garden.animals[model.0.index()];
                let (pos, facing, traveling) = celebration.crew_pose(model.0, a);
                let bob = if celebration.since.is_some() {
                    (time.elapsed_secs() * 7.).sin().abs() * 0.105 * (0.32 + traveling)
                } else {
                    a.stride.sin().abs() * 0.10 * traveling
                };
                t.translation = Vec3::new(pos.x, 0.055 + a.height() + bob, pos.y);
                let yaw = facing.x.atan2(facing.y);
                let dip = if a.nibble > 0. {
                    0.17 + 0.07 * (a.stride + time.elapsed_secs() * 15.).sin()
                } else {
                    0.
                };
                let rotation = Quat::from_rotation_y(yaw)
                    * Quat::from_rotation_x(dip)
                    * Quat::from_rotation_z(a.stride.sin() * 0.065 * traveling);
                if !garden.paused || garden.finished {
                    t.rotation = t.rotation.slerp(rotation, 1. - (-dt * 12.).exp());
                }
            }
            (_, Some(tuft), ..) => {
                let Some(cell) = garden.cells.get(tuft.index) else {
                    continue;
                };
                let under_blanket = garden.finished
                    && garden
                        .level()
                        .picnic
                        .is_some_and(|p| (cell.pos - p).abs().cmple(Vec2::new(1.0, 0.8)).all());
                v.set_if_neq(shown(
                    !(under_blanket || cell.kind == CellKind::Flower && cell.cut()),
                ));
                if cell.kind != CellKind::Flower {
                    let stage = if cell.cut() {
                        &kit.stubble
                    } else if cell.bites == 2 {
                        &kit.tall_grass
                    } else {
                        &kit.grass[tuft.variety]
                    };
                    if mesh.0 != *stage {
                        mesh.0 = stage.clone();
                    }
                }
                let reach = match (cell.kind, cell.bites) {
                    (_, 0) => 0.,
                    (CellKind::Tall, 2) => 0.145,
                    (CellKind::Flower, _) => 0.035,
                    _ => 0.085,
                };
                let wave = time.elapsed_secs() * 1.7 + cell.pos.x * 0.68 + cell.pos.y * 0.48;
                let breeze = 0.68 * wave.sin() + 0.32 * (wave * 1.63 + tuft.yaw * 0.37).sin();
                t.rotation =
                    Quat::from_rotation_z(reach * breeze) * Quat::from_rotation_y(tuft.yaw);
            }
            (_, _, Some(weed), ..) => {
                let left = garden.weeds.get(weed.index).copied().unwrap_or(0.);
                v.set_if_neq(shown(left > 0.));
                t.scale = Vec3::new(weed.radius, 1., weed.radius) * (0.30 + 0.70 * left);
            }
            (_, _, _, Some(zone), ..) => {
                if zone.0 >= garden.level().sprinklers.len() {
                    continue;
                }
                let r = garden.level().sprinklers[zone.0].spot.r * 2.;
                let grow = match garden.spray(zone.0) {
                    _ if garden.finished => None,
                    Spray::On => Some(1.),
                    // A small pulsing puddle warns before the water starts.
                    Spray::Soon => Some(0.2 + 0.06 * (time.elapsed_secs() * 12.).sin()),
                    Spray::Off => None,
                };
                v.set_if_neq(shown(grow.is_some()));
                if let Some(grow) = grow {
                    t.scale = Vec3::new(r * grow, 0.04, r * grow);
                }
            }
            (.., Some(marker), _) => {
                let p = garden.animals[marker.0.index()].pos;
                t.translation.x = p.x;
                t.translation.z = p.y;
                v.set_if_neq(shown(
                    !garden.finished && (garden.coop || garden.active == marker.0),
                ));
            }
            (.., Some(shadow)) => {
                let a = &garden.animals[shadow.0.index()];
                let (pos, facing, _) = celebration.crew_pose(shadow.0, a);
                t.translation.x = pos.x;
                t.translation.z = pos.y;
                t.rotation = Quat::from_rotation_y(facing.x.atan2(facing.y));
            }
            _ => {}
        }
    }
}

/// Shows the stripe of every cell the moment it is mown: light when the sheep walks right or
/// towards the camera, dark the other way, so its lanes show like a lawnmower's.
pub fn stripes(
    garden: Res<Garden>,
    kit: Res<Kit>,
    mut veils: Query<(
        &mut Stripe,
        &mut Transform,
        &mut Mesh3d,
        &mut MeshMaterial3d<StandardMaterial>,
    )>,
) {
    let facing = garden.animals[0].facing;
    let light = if facing.x.abs() > facing.y.abs() {
        facing.x > 0.
    } else {
        facing.y > 0.
    };
    for (mut stripe, mut at, mut mesh, mut paint) in &mut veils {
        let Some(cell) = garden.cells.get(stripe.index) else {
            continue;
        };
        let cut = cell.cut();
        if stripe.cut == cut {
            continue;
        }
        stripe.cut = cut;
        if cut {
            mesh.0 = kit.cut_ground.clone();
            paint.0 = if light {
                kit.stripe_light.clone()
            } else {
                kit.stripe_dark.clone()
            };
            at.rotation = Quat::IDENTITY;
        } else {
            mesh.0 = kit.undergrowth.clone();
            paint.0 = kit.ground_paint.clone();
            at.rotation = Quat::from_rotation_y(stripe.yaw);
        }
    }
}

/// Starts the cheering when a garden is finished: confetti over the garden, a running clock
/// for the hops and the delayed stars.
pub fn celebrate(
    mut commands: Commands,
    garden: Res<Garden>,
    art: Res<Effects>,
    time: Res<Time>,
    mut celebration: ResMut<Celebration>,
) {
    if celebration.level != Some(garden.level) {
        celebration.since = None;
        celebration.level = Some(garden.level);
    }
    match (garden.finished, celebration.since) {
        (true, None) => {
            celebration.since = Some(0.);
            celebration.walks = [Vec::new(), Vec::new()];
            if let Some(picnic) = garden.level().picnic {
                for (kind, seat) in PICNIC_SEATS {
                    let mut path = garden.route_to(kind, picnic + seat);
                    path.push(garden.animals[kind.index()].pos);
                    path.reverse();
                    celebration.walks[kind.index()] = path;
                }
            }
            for i in 0..48 {
                let angle = i as f32 * 2.399;
                let from = garden.animals[i % 2].pos;
                let paint = art.confetti[i % art.confetti.len()].clone();
                commands.spawn((
                    Clipping {
                        velocity: Vec3::new(
                            angle.cos() * 1.6,
                            3.2 + (i % 5) as f32 * 0.35,
                            angle.sin() * 1.6,
                        ),
                        life: 1.6,
                    },
                    NotShadowCaster,
                    Mesh3d(art.chip.clone()),
                    MeshMaterial3d(paint),
                    Transform::from_xyz(from.x, 0.6, from.y).with_scale(Vec3::new(1.2, 0.4, 0.9)),
                ));
            }
        }
        (true, Some(since)) => celebration.since = Some(since + time.delta_secs()),
        (false, Some(_)) => celebration.since = None,
        (false, None) => {}
    }
}

fn smooth(value: f32) -> f32 {
    let t = value.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

impl Celebration {
    fn crew_pose(&self, kind: Kind, animal: &crate::garden::Animal) -> (Vec2, Vec2, f32) {
        let Some(since) = self.since else {
            return (animal.pos, animal.facing, (animal.speed / 4.).clamp(0., 1.));
        };
        let path = &self.walks[kind.index()];
        let distance: f32 = path.windows(2).map(|p| p[0].distance(p[1])).sum();
        let progress = smooth((since - 0.18) / 3.15);
        if progress < 1. {
            let mut left = distance * progress;
            for pair in path.windows(2) {
                let step = pair[1] - pair[0];
                let length = step.length();
                if left < length {
                    let dir = step / length;
                    return (pair[0] + left * dir, dir, 1.);
                }
                left -= length;
            }
        }
        let facing = match kind {
            Kind::Sheep => Vec2::new(0.5, 0.87),
            Kind::Goat => Vec2::new(-0.49, 0.87),
        };
        (path.last().copied().unwrap_or(animal.pos), facing, 0.)
    }
}

fn garden_camera() -> Transform {
    Transform::from_xyz(1.7, 19.8, 17.4).looking_at(Vec3::new(0., 0.20, -0.30), Vec3::Y)
}

pub fn picnic_camera(
    garden: Res<Garden>,
    screen: Res<State<crate::menu::Screen>>,
    celebration: Res<Celebration>,
    mut camera: Single<(&mut Transform, &mut Projection), With<Camera3d>>,
) {
    let (transform, projection) = &mut *camera;
    let normal = garden_camera();
    let since = celebration.since.unwrap_or(0.);
    let blend = if *screen.get() == crate::menu::Screen::Playing
        && garden.finished
        && garden.level().picnic.is_some()
    {
        smooth((since - 0.45) / 2.55)
    } else {
        0.
    };
    let p = garden.level().picnic.unwrap_or_default();
    let target = Vec3::new(p.x - 1.65, 0.42, p.y - 0.2);
    let close =
        Transform::from_translation(target + Vec3::new(1.3, 5.3, 7.8)).looking_at(target, Vec3::Y);
    let view = Transform::from_translation(normal.translation.lerp(close.translation, blend))
        .with_rotation(normal.rotation.slerp(close.rotation, blend));
    transform.set_if_neq(view);
    let scale = 1. - blend * 0.715;
    if matches!(&**projection, Projection::Orthographic(o) if o.scale != scale)
        && let Projection::Orthographic(o) = projection.as_mut()
    {
        o.scale = scale;
    }
}

pub fn welcome_guests(
    garden: Res<Garden>,
    celebration: Res<Celebration>,
    mut pieces: Query<(&PicnicPiece, &mut Transform, &mut Visibility)>,
) {
    let Some(p) = garden.level().picnic else {
        return;
    };
    for (piece, mut transform, mut visible) in &mut pieces {
        let Some(since) = celebration.since else {
            visible.set_if_neq(Visibility::Hidden);
            continue;
        };
        let Some(i) = piece.guest else {
            // The cloth unfolds before its guests arrive.
            let spread = smooth(since / 0.5).max(0.01);
            transform.scale = Vec3::new(spread, spread, spread);
            visible.set_if_neq(Visibility::Inherited);
            continue;
        };
        let elapsed = since - (0.42 + i as f32 * 0.32);
        if elapsed < 0. {
            visible.set_if_neq(Visibility::Hidden);
            continue;
        }
        visible.set_if_neq(Visibility::Inherited);
        let seat = [
            Vec2::new(-0.98, 0.52),
            Vec2::new(0.08, 0.98),
            Vec2::new(1., 0.48),
        ][i];
        let to = p + seat;
        let from = Vec2::new(to.x + [-2.4, -0.5, 2.6][i], HALF.y + 3.1);
        let walk = smooth(elapsed / 2.35);
        let at = from.lerp(to, walk);
        let hop = (elapsed * [12., 16., 9.][i]).sin().abs() * (1. - walk) * [0.23, 0.07, 0.116][i];
        let fence = 1. - ((at.y - (HALF.y + 0.32)) / 0.90).abs().min(1.);
        let ground = -1.06 + 1.11 * smooth((HALF.y + 1.3 - at.y) / 0.88);
        transform.translation = Vec3::new(at.x, ground + hop + smooth(fence) * 0.66, at.y);
        let greeting = smooth((elapsed - 2.15) / 0.65);
        let towards_camera = Vec2::new([0.57, 0.24, -0.52][i], 0.86);
        let dir = (to - from)
            .normalize()
            .lerp(-seat.normalize(), walk)
            .lerp(towards_camera, greeting);
        transform.translation.y +=
            greeting * (0.5 + 0.5 * (elapsed * 5.2).sin()) * [0.042, 0.012, 0.025][i];
        let waddle = (elapsed * 10.).sin() * 0.085 * (1. - walk);
        transform.rotation =
            Quat::from_rotation_y(dir.x.atan2(dir.y)) * Quat::from_rotation_z(waddle);
    }
}

pub fn spray_jets(
    garden: Res<Garden>,
    mut jets: Query<(&WaterJets, &mut Transform, &mut Visibility)>,
) {
    for (jets, mut transform, mut visibility) in &mut jets {
        let on = !garden.finished && garden.spray(jets.0) == Spray::On;
        visibility.set_if_neq(if on {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
        if on {
            transform.rotation = Quat::from_rotation_y(garden.time * 2.7 + jets.0 as f32);
        }
    }
}

pub fn scatter(commands: &mut Commands, art: &Effects, p: Vec2, chip: Chip) {
    let paint = match chip {
        Chip::Grass => &art.green,
        Chip::Berry => &art.purple,
        Chip::Petal => &art.pink,
    };
    for i in 0..5 {
        let angle = i as f32 * 2.4 + p.x;
        commands.spawn((
            Clipping {
                velocity: Vec3::new(angle.cos() * 0.9, 1.1 + i as f32 * 0.13, angle.sin() * 0.9),
                life: 0.42,
            },
            NotShadowCaster,
            Mesh3d(art.chip.clone()),
            MeshMaterial3d(paint.clone()),
            Transform::from_xyz(p.x, 0.26, p.y).with_scale(Vec3::new(0.6, 1.45, 0.65)),
        ));
    }
}

pub fn clippings(
    mut commands: Commands,
    time: Res<Time>,
    garden: Res<Garden>,
    mut bits: Query<(Entity, &mut Clipping, &mut Transform)>,
) {
    if garden.paused {
        return;
    }
    let dt = time.delta_secs();
    for (entity, mut c, mut t) in &mut bits {
        c.life -= dt;
        t.translation += c.velocity * dt;
        c.velocity.y -= 4.6 * dt;
        t.rotate_z(6. * dt);
        if c.life <= 0. {
            commands.entity(entity).despawn();
        }
    }
}

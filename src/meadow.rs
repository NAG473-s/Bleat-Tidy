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
pub struct Tuft(usize);
#[derive(Component)]
pub struct WeedPiece(usize);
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
}

/// Meshes and materials the gardens are built from.
#[derive(Resource)]
pub struct Kit {
    pigment: Handle<StandardMaterial>,
    grass: Handle<Mesh>,
    grass_paint: Handle<StandardMaterial>,
    tall_paint: Handle<StandardMaterial>,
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
    thistle: Handle<StandardMaterial>,
    metal: Handle<StandardMaterial>,
    water: Handle<StandardMaterial>,
    blossoms: [Handle<StandardMaterial>; 3],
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
    commands.insert_resource(ClearColor(Color::srgb_u8(231, 231, 207)));
    commands.insert_resource(GlobalAmbientLight {
        color: Color::srgb_u8(252, 251, 242),
        brightness: 390.,
        ..default()
    });
    commands.insert_resource(DirectionalLightShadowMap { size: 1024 });
    commands.spawn((
        DirectionalLight {
            illuminance: 3050.,
            shadow_maps_enabled: true,
            ..default()
        },
        CascadeShadowConfigBuilder {
            num_cascades: 1,
            maximum_distance: 65.,
            ..default()
        }
        .build(),
        Transform::from_xyz(-8., 21., 7.).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    commands.spawn((
        Camera3d::default(),
        Msaa::Off,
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
        Transform::from_xyz(0., 19.5, 17.1).looking_at(Vec3::new(0., 0.20, -0.30), Vec3::Y),
    ));
    commands.spawn((
        Mesh3d(meshes.add(Plane3d::default().mesh().size(180., 180.))),
        MeshMaterial3d(materials.add(matte(0xe4e4cb))),
        Transform::from_xyz(0., -1.10, 0.),
    ));
    // "/std" is the StandardMaterial that bevy_pbr builds from the glTF material.
    let pigment: Handle<StandardMaterial> = assets.load("models/grass.glb#Material0/std");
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
    });
    commands.insert_resource(Kit {
        pigment,
        grass: assets.load("models/grass.glb#Mesh0/Primitive0"),
        grass_paint: materials.add(StandardMaterial {
            unlit: true,
            cull_mode: None,
            ..default()
        }),
        // Tall grass keeps a deeper green until it is mown away, so a missing second pass shows.
        tall_paint: materials.add(StandardMaterial {
            base_color: Color::srgb(0.72, 0.86, 0.5),
            unlit: true,
            cull_mode: None,
            ..default()
        }),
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
        thistle: materials.add(matte(0x8e6aa0)),
        metal: materials.add(matte(0x7c8288)),
        water: materials.add(StandardMaterial {
            base_color: Color::srgba(0.45, 0.70, 0.95, 0.45),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            ..default()
        }),
        blossoms: [0xe79bb3, 0xf2d26b, 0xf7f3ea].map(|c| materials.add(matte(c))),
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
    for (i, weed) in level.weeds.iter().enumerate() {
        let at = Transform::from_xyz(weed.spot.pos.x, 0.02, weed.spot.pos.y);
        match weed.kind {
            WeedKind::Bramble => {
                commands.spawn((
                    WeedPiece(i),
                    piece(
                        &kit.bramble,
                        &kit.pigment,
                        at.with_rotation(Quat::from_rotation_y(i as f32 * 2.3)),
                    ),
                ));
            }
            // Placeholder thistles: a cluster of cones until the model arrives.
            WeedKind::Thistle => {
                commands
                    .spawn((WeedPiece(i), LevelPiece, at, Visibility::default()))
                    .with_children(|p| {
                        let count = (weed.spot.r * 7.) as usize;
                        for k in 0..count {
                            let angle = k as f32 * 2.4;
                            let reach =
                                weed.spot.r * 0.75 * ((k as f32 + 0.5) / count as f32).sqrt();
                            let height = 0.55 + 0.25 * ((k * 7) % 3) as f32;
                            p.spawn((
                                Mesh3d(kit.cone.clone()),
                                MeshMaterial3d(kit.thistle.clone()),
                                Transform::from_xyz(
                                    angle.cos() * reach,
                                    height / 2.,
                                    angle.sin() * reach,
                                )
                                .with_scale(Vec3::new(0.32, height, 0.32)),
                            ));
                        }
                    });
            }
        }
    }
    for (i, cell) in garden.cells.iter().enumerate() {
        let at = Transform::from_xyz(cell.pos.x, 0.028, cell.pos.y);
        let bundle = match cell.kind {
            CellKind::Grass | CellKind::Tall => {
                let angle = ((i * 13 + i / 7) % 4) as f32 * std::f32::consts::FRAC_PI_2;
                let paint = if cell.kind == CellKind::Tall {
                    &kit.tall_paint
                } else {
                    &kit.grass_paint
                };
                piece(
                    &kit.grass,
                    paint,
                    at.with_rotation(Quat::from_rotation_y(angle)),
                )
            }
            // Placeholder flowers: one coloured ball each.
            CellKind::Flower => piece(
                &kit.sphere,
                &kit.blossoms[i % 3],
                at.with_translation(Vec3::new(cell.pos.x, 0.2, cell.pos.y))
                    .with_scale(Vec3::splat(0.34)),
            ),
        };
        commands.spawn((Tuft(i), NotShadowCaster, bundle));
    }
    for (i, s) in level.sprinklers.iter().enumerate() {
        commands.spawn(piece(
            &kit.cylinder,
            &kit.metal,
            Transform::from_xyz(s.spot.pos.x, 0.15, s.spot.pos.y)
                .with_scale(Vec3::new(0.22, 0.3, 0.22)),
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
    mut parts: Query<(
        &mut Transform,
        &mut Visibility,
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
    for (mut t, mut v, parts) in &mut parts {
        match parts {
            (Some(model), ..) => {
                let a = &garden.animals[model.0.index()];
                let traveling = (a.speed / 4.).clamp(0., 1.);
                let bob = a.stride.sin().abs() * 0.10 * traveling;
                t.translation = Vec3::new(a.pos.x, 0.055 + a.height() + bob, a.pos.y);
                let yaw = a.facing.x.atan2(a.facing.y);
                let dip = if a.nibble > 0. {
                    0.17 + 0.07 * (a.stride + time.elapsed_secs() * 15.).sin()
                } else {
                    0.
                };
                let rotation = Quat::from_rotation_y(yaw)
                    * Quat::from_rotation_x(dip)
                    * Quat::from_rotation_z(a.stride.sin() * 0.065 * traveling);
                if !garden.paused && !garden.finished {
                    t.rotation = t.rotation.slerp(rotation, 1. - (-dt * 12.).exp());
                }
            }
            (_, Some(tuft), ..) => {
                let Some(cell) = garden.cells.get(tuft.0) else {
                    continue;
                };
                v.set_if_neq(shown(!cell.cut()));
                if cell.kind == CellKind::Tall {
                    t.scale = if cell.bites == 2 {
                        Vec3::new(1.3, 2.4, 1.3)
                    } else {
                        Vec3::ONE
                    };
                }
            }
            (_, _, Some(weed), ..) => {
                let left = garden.weeds.get(weed.0).copied().unwrap_or(0.);
                v.set_if_neq(shown(left > 0.));
                t.scale = Vec3::splat(0.30 + 0.70 * left);
            }
            (_, _, _, Some(zone), ..) => {
                if zone.0 >= garden.level().sprinklers.len() {
                    continue;
                }
                let r = garden.level().sprinklers[zone.0].spot.r * 2.;
                let grow = match garden.spray(zone.0) {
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
                v.set_if_neq(shown(garden.coop || garden.active == marker.0));
            }
            (.., Some(shadow)) => {
                let a = &garden.animals[shadow.0.index()];
                t.translation.x = a.pos.x;
                t.translation.z = a.pos.y;
                t.rotation = Quat::from_rotation_y(a.facing.x.atan2(a.facing.y));
            }
            _ => {}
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
    let dt = time.delta_secs().min(0.06);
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

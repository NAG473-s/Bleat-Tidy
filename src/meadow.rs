use crate::{
    Sounds,
    garden::{BERRIES, Garden, Kind},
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
pub struct Tuft(usize);
#[derive(Component)]
pub struct Bramble(usize);
#[derive(Component)]
pub struct Marker(Kind);
#[derive(Component)]
pub struct Shadow(Kind);
#[derive(Component)]
pub struct Clipping {
    velocity: Vec3,
    life: f32,
}
#[derive(Resource)]
pub struct Effects {
    chip: Handle<Mesh>,
    green: Handle<StandardMaterial>,
    purple: Handle<StandardMaterial>,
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
    let matte = |hex: u32| StandardMaterial {
        base_color: Color::srgb_u8((hex >> 16) as u8, (hex >> 8) as u8, hex as u8),
        perceptual_roughness: 1.,
        ..default()
    };
    commands.spawn((
        Mesh3d(meshes.add(Plane3d::default().mesh().size(180., 180.))),
        MeshMaterial3d(materials.add(matte(0xe4e4cb))),
        Transform::from_xyz(0., -1.10, 0.),
    ));
    // "/std" is the StandardMaterial that bevy_pbr builds from the glTF material.
    let pigment: Handle<StandardMaterial> = assets.load("models/grass.glb#Material0/std");
    commands.spawn((
        Mesh3d(assets.load("models/orchard.glb#Mesh0/Primitive0")),
        MeshMaterial3d(pigment.clone()),
    ));
    for (i, p) in BERRIES.iter().enumerate() {
        commands.spawn((
            Bramble(i),
            Mesh3d(assets.load("models/bramble.glb#Mesh0/Primitive0")),
            MeshMaterial3d(pigment.clone()),
            Transform::from_xyz(p.x, 0.02, p.y)
                .with_rotation(Quat::from_rotation_y(i as f32 * 2.3)),
        ));
    }
    let grass: Handle<Mesh> = assets.load("models/grass.glb#Mesh0/Primitive0");
    let grass_paint = materials.add(StandardMaterial {
        unlit: true,
        cull_mode: None,
        ..default()
    });
    for (i, c) in garden.cells.iter().enumerate() {
        let angle = ((i * 13 + i / 7) % 4) as f32 * std::f32::consts::FRAC_PI_2;
        commands.spawn((
            Tuft(i),
            NotShadowCaster,
            Mesh3d(grass.clone()),
            MeshMaterial3d(grass_paint.clone()),
            Transform::from_xyz(c.pos.x, 0.028, c.pos.y)
                .with_rotation(Quat::from_rotation_y(angle)),
        ));
    }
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
    });
    commands.insert_resource(Sounds {
        grass: assets.load("audio/grass.wav"),
        berries: assets.load("audio/berry.wav"),
        finish: assets.load("audio/finish.wav"),
        bleat: assets.load("audio/bleat.wav"),
    });
}

type RingFilter = (
    Without<Model>,
    Without<Bramble>,
    Without<Shadow>,
    Without<Tuft>,
);
type ShadowFilter = (Without<Model>, Without<Bramble>, Without<Marker>);
#[allow(clippy::type_complexity)]
pub fn animate(
    garden: Res<Garden>,
    time: Res<Time>,
    mut models: Query<(&Model, &mut Transform)>,
    mut tufts: Query<(&Tuft, &mut Visibility), (Without<Marker>, Without<Bramble>)>,
    mut bushes: Query<
        (&Bramble, &mut Transform, &mut Visibility),
        (Without<Model>, Without<Tuft>, Without<Marker>),
    >,
    mut rings: Query<(&Marker, &mut Transform, &mut Visibility), RingFilter>,
    mut shadows: Query<(&Shadow, &mut Transform), ShadowFilter>,
) {
    let dt = time.delta_secs().min(0.06);
    for (model, mut t) in &mut models {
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
    for (index, mut v) in &mut tufts {
        let state = if garden.cells[index.0].cut {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        };
        v.set_if_neq(state);
    }
    for (id, mut t, mut v) in &mut bushes {
        let left = garden.brambles[id.0];
        v.set_if_neq(if left > 0. {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
        t.scale = Vec3::splat(0.30 + 0.70 * left);
    }
    for (marker, mut t, mut v) in &mut rings {
        let p = garden.animals[marker.0.index()].pos;
        t.translation.x = p.x;
        t.translation.z = p.y;
        v.set_if_neq(if garden.coop || garden.active == marker.0 {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
    for (s, mut t) in &mut shadows {
        let a = &garden.animals[s.0.index()];
        t.translation.x = a.pos.x;
        t.translation.z = a.pos.y;
        t.rotation = Quat::from_rotation_y(a.facing.x.atan2(a.facing.y));
    }
}

pub fn scatter(commands: &mut Commands, art: &Effects, p: Vec2, berry: bool) {
    for i in 0..5 {
        let angle = i as f32 * 2.4 + p.x;
        commands.spawn((
            Clipping {
                velocity: Vec3::new(angle.cos() * 0.9, 1.1 + i as f32 * 0.13, angle.sin() * 0.9),
                life: 0.42,
            },
            Mesh3d(art.chip.clone()),
            MeshMaterial3d(if berry {
                art.purple.clone()
            } else {
                art.green.clone()
            }),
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

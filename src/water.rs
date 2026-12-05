//! Moving highlights anchored to the water surfaces in the Blender scenery.

use crate::{
    garden::Garden,
    level::{Level, World},
    meadow::{Celebration, LevelPiece},
};
use bevy::{
    asset::RenderAssetUsages,
    light::NotShadowCaster,
    prelude::*,
    reflect::TypePath,
    render::render_resource::{AsBindGroup, PrimitiveTopology},
    shader::ShaderRef,
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Patch {
    Current(Mat4),
    Rings(Mat4),
}

#[derive(Asset, TypePath, AsBindGroup, Clone, Default)]
pub struct WaterLight {
    #[uniform(0)]
    // Garden time, lake sunset and the strength of the pool rings.
    phase: Vec4,
}

impl Material for WaterLight {
    fn fragment_shader() -> ShaderRef {
        "shaders/water.wesl".into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Blend
    }
}

pub fn spawn(
    commands: &mut Commands,
    level: &Level,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<WaterLight>,
) {
    if level.water.is_empty() && level.world != World::Sommer {
        return;
    }
    let surfaces = level.water.iter().map(|p| match *p {
        Patch::Current(t) => (t, 0.),
        Patch::Rings(t) => (t, 1.),
    });
    // The lake is the north strip of the backdrop, scaled to meet this garden's fence.
    let lake = (level.world == World::Sommer).then(|| {
        let scale = level.half / Vec2::new(20., 12.);
        (
            Mat4::from_scale_rotation_translation(
                Vec3::new(38. * scale.x, 1., 10.74 * scale.y),
                Quat::IDENTITY,
                Vec3::new(0., -0.162, -23. * scale.y),
            ),
            3.,
        )
    });
    commands.spawn((
        LevelPiece,
        NotShadowCaster,
        Mesh3d(meshes.add(surface_mesh(surfaces.chain(lake)))),
        MeshMaterial3d(materials.add(WaterLight::default())),
    ));
}

/// A tidal sheet uses the same shader. Its normalized surface follows the height of the tide or sluice.
pub fn tidal_mesh() -> Mesh {
    surface_mesh([(
        Mat4::from_scale_rotation_translation(
            Vec3::new(0.5, 1., 0.5),
            Quat::IDENTITY,
            Vec3::Y * 0.5,
        ),
        2.,
    )])
}

/// One draw mesh can hold every moving highlight in a garden. UV1 carries the pattern and phase.
fn surface_mesh(patches: impl IntoIterator<Item = (Mat4, f32)>) -> Mesh {
    let mut positions = Vec::new();
    let mut normals = Vec::new();
    let mut uvs = Vec::new();
    let mut patterns = Vec::new();
    for (transform, pattern) in patches {
        let centre = transform.w_axis;
        let phase = (centre.x * 0.357 + centre.z * 0.619).rem_euclid(1.);
        let normal = transform.transform_vector3(Vec3::Y).normalize_or(Vec3::Y);
        for [u, v] in [[0., 0.], [0., 1.], [1., 1.], [0., 0.], [1., 1.], [1., 0.]] {
            let at = transform.transform_point3(Vec3::new(2. * u - 1., 0., 2. * v - 1.));
            positions.push(at.to_array());
            normals.push(normal.to_array());
            uvs.push([u, v]);
            patterns.push([pattern, phase]);
        }
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_1, patterns)
}

/// Use the garden clock so pausing, restarting and the host's snapshots agree.
pub fn animate(
    garden: Res<Garden>,
    celebration: Res<Celebration>,
    surfaces: Query<&MeshMaterial3d<WaterLight>>,
    mut materials: ResMut<Assets<WaterLight>>,
) {
    let seconds = garden.time + celebration.since.unwrap_or(0.);
    let dusk = if garden.finished && garden.level().raft.is_some() {
        celebration.since.unwrap_or(0.).smoothstep(0., 5.2)
    } else {
        0.
    };
    let ripples =
        garden.level().world != World::Fruehling || (garden.raining() && !garden.finished);
    let phase = Vec4::new(seconds, dusk, f32::from(ripples), 0.);
    for surface in &surfaces {
        if let Some(mut material) = materials.get_mut(&surface.0)
            && material.phase != phase
        {
            material.phase = phase;
        }
    }
}

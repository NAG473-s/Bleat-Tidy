//! A few flowerbed visitors follow the living plants. Their flight uses the shared garden clock.

use crate::{
    garden::{CellKind, Garden},
    level::{Rect, World},
    meadow::{LevelPiece, Water},
};
use bevy::{mesh::morph::MeshMorphWeights, prelude::*};
use std::f32::consts::{PI, TAU};

#[derive(Component)]
pub struct Visitor {
    /// Indices run around one planted flowerbed. Rechecking them respects grazing and trampling.
    flowers: Vec<usize>,
    phase: f32,
    last_time: Option<f32>,
}

fn beds(garden: &Garden) -> Vec<Visitor> {
    let level = garden.level();
    let mut beds = Vec::new();
    for (n, marker) in level.flowers.iter().enumerate() {
        let mut flowers: Vec<_> = garden
            .cells
            .iter()
            .enumerate()
            .filter(|(_, c)| c.kind == CellKind::Flower && marker.contains(c.pos))
            .map(|(i, _)| i)
            .collect();
        if flowers.is_empty() {
            continue;
        }
        flowers.sort_by(|&a, &b| {
            let angle = |i: usize| (garden.cells[i].pos - marker.pos).to_angle();
            angle(a).total_cmp(&angle(b))
        });
        let distance = marker.pos.distance_squared(level.spawns[0].0);
        beds.push((
            distance,
            Visitor {
                flowers,
                phase: (1.7 + 3.13 * n as f32 + 0.57 * garden.level as f32) % 9.,
                last_time: None,
            },
        ));
    }
    // Leave quiet beds between the visitors, keeping one near the sheep's starting side.
    beds.sort_by(|a, b| a.0.total_cmp(&b.0));
    let last = beds.len().saturating_sub(1);
    beds.into_iter()
        .enumerate()
        .filter(|(i, _)| *i == 0 || *i == last || (level.world != World::Winter && *i == last / 2))
        .map(|(_, (_, visitor))| visitor)
        .collect()
}

pub fn spawn(
    commands: &mut Commands,
    garden: &Garden,
    assets: &AssetServer,
    paint: &Handle<StandardMaterial>,
) {
    let visitors = beds(garden);
    if visitors.is_empty() {
        return;
    }
    let mesh = match garden.level().world {
        World::Village | World::Fruehling | World::Sommer => 0,
        World::Alm => 1,
        World::Kueste => 2,
        World::Winter => 3,
    };
    let model: Handle<Mesh> =
        assets.load(format!("models/blossom_visitors.glb#Mesh{mesh}/Primitive0"));
    for visitor in visitors {
        commands.spawn((
            visitor,
            LevelPiece,
            Visibility::Hidden,
            Mesh3d(model.clone()),
            MeshMaterial3d(paint.clone()),
            MeshMorphWeights::Value {
                weights: vec![0.; 2],
            },
            Transform::default(),
        ));
    }
}

impl Visitor {
    fn perch(&self, garden: &Garden, flooded: &[Rect], leg: usize) -> Option<Vec2> {
        let (before, after) = self.flowers.split_at(leg % self.flowers.len());
        after
            .iter()
            .chain(before)
            .map(|&i| &garden.cells[i])
            .find(|c| !c.cut() && !c.snow && !flooded.iter().any(|r| r.contains(c.pos)))
            .map(|c| c.pos)
    }
}

struct Pose {
    position: Vec3,
    rotation: Quat,
    wings: [f32; 2],
}

fn pose(garden: &Garden, visitor: &Visitor, flooded: &[Rect]) -> Option<Pose> {
    if garden.finished {
        return None;
    }
    let robin = garden.level().world == World::Winter;
    let time = garden.time + visitor.phase;
    let (period, rest) = if robin { (6.9, 0.66) } else { (5.3, 0.33) };
    let cycle = time / period;
    let leg = cycle.floor() as usize;
    let start = visitor.perch(garden, flooded, leg)?;
    let end = visitor.perch(garden, flooded, leg + 1)?;
    // Rest, then describe one shallow arc to the next flower. Even a lone bloom has airspace.
    let travel = ((cycle.fract() - rest) / (1. - rest)).clamp(0., 1.);
    let ease = travel.smoothstep(0., 1.);
    let lift = (PI * travel).sin();
    let heading = (end - start).normalize_or(Vec2::from_angle(visitor.phase));
    let side = heading.perp() * if leg.is_multiple_of(2) { 1. } else { -1. };
    let arc = if robin { 0.13 } else { 0.32 };
    let path = start.lerp(end, ease) + side * (arc * lift);
    let near = garden
        .animals
        .iter()
        .map(|a| a.pos)
        .chain(garden.cows.iter().filter(|c| !c.stabled).map(|c| c.pos))
        .min_by(|a, b| {
            a.distance_squared(path)
                .total_cmp(&b.distance_squared(path))
        });
    let away = path - near.unwrap_or(path);
    let alarm = 1. - away.length().smoothstep(0.55, 2.0);
    let air = lift.max(alarm);
    let flutter = (TAU * time * if robin { 3.8 } else { 2.9 }).sin();
    let (pos, height, pitch, wings) = if robin {
        let beak = (2.9 * time).sin().max(0.).powi(8) * (1. - air);
        let pos = path + Vec2::new(0.22, 0.12);
        // Keep the wings against the flanks while the bird is pecking at the edge of a flower.
        let beat = 0.5 + 0.5 * flutter;
        (
            pos,
            0.061 + 0.49 * lift,
            0.26 * beak - 0.13 * air,
            [air * beat, air * (1. - beat)],
        )
    } else {
        let bask = 0.28 + 0.20 * (2.3 * time).sin();
        let stroke = bask.lerp(flutter, air);
        (
            path,
            0.423 + 0.64 * lift + 0.065 * (time * 4.4).sin() * lift,
            -0.07 * lift,
            [stroke.max(0.), (-stroke).max(0.)],
        )
    };
    let escape = away.normalize_or(side);
    let pos = pos + escape * (0.85 * alarm);
    let direction =
        (heading + side * (arc * (PI * travel).cos()) + 2. * alarm * escape).normalize_or(heading);
    let rotation = Quat::from_rotation_y(direction.x.atan2(direction.y))
        * Quat::from_rotation_x(pitch)
        * Quat::from_rotation_z(0.12 * air * (time * 3.1).sin());
    Some(Pose {
        position: Vec3::new(pos.x, height + 1.32 * alarm, pos.y),
        rotation,
        wings,
    })
}

pub fn animate(
    garden: Res<Garden>,
    water: Query<&Water>,
    mut visitors: Query<(
        &mut Visitor,
        &mut Visibility,
        &mut Transform,
        &mut MeshMorphWeights,
    )>,
) {
    if visitors.is_empty() {
        return;
    }
    let flooded: Vec<_> = water.iter().filter_map(Water::flooded_meadow).collect();
    for (mut visitor, mut visible, mut at, mut morphs) in &mut visitors {
        let Some(pose) = pose(&garden, &visitor, &flooded) else {
            visible.set_if_neq(Visibility::Hidden);
            visitor.last_time = None;
            continue;
        };
        // Ease retargets when the sheep eats the perch. A restart or late join starts in place.
        let dt = visitor.last_time.map(|t| garden.time - t);
        if dt == Some(0.) {
            continue;
        }
        let blend = dt
            .filter(|d| (0.0..0.5).contains(d))
            .map_or(1., |d| 1. - (-12. * d).exp());
        visitor.last_time = Some(garden.time);
        visible.set_if_neq(Visibility::Inherited);
        at.translation = at.translation.lerp(pose.position, blend);
        at.rotation = at.rotation.slerp(pose.rotation, blend);
        if let MeshMorphWeights::Value { weights } = morphs.as_mut() {
            weights.copy_from_slice(&pose.wings);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_living_exposed_flowers_attract_visitors() {
        let mut garden = Garden::new(1);
        let visitor = beds(&garden).remove(0);
        let first = visitor.perch(&garden, &[], 0).unwrap();
        let i = visitor.flowers[0];
        let wet = Rect {
            pos: first,
            half: Vec2::splat(0.3),
        };
        assert_ne!(visitor.perch(&garden, &[wet], 0), Some(first));
        garden.cells[i].snow = true;
        assert_ne!(visitor.perch(&garden, &[], 0), Some(first));
        for &i in &visitor.flowers {
            garden.cells[i].bites = 0;
        }
        assert!(pose(&garden, &visitor, &[]).is_none());
        garden.reset();
        assert_eq!(visitor.perch(&garden, &[], 0), Some(first));
        assert!(beds(&Garden::new(0)).is_empty());
    }

    #[test]
    fn visitors_rise_when_approached_and_rest_during_a_pause() {
        let mut garden = Garden::new(15);
        let mut visitor = beds(&garden).remove(0);
        visitor.phase = 0.;
        let p = visitor.perch(&garden, &[], 0).unwrap();
        for animal in &mut garden.animals {
            animal.pos = p + Vec2::splat(6.);
        }
        let resting = pose(&garden, &visitor, &[]).unwrap();
        assert_eq!(resting.wings, [0.; 2]);
        garden.animals[1].pos = p;
        let alarmed = pose(&garden, &visitor, &[]).unwrap();
        assert!(alarmed.position.y > resting.position.y + 1.);
        assert!(alarmed.wings.iter().sum::<f32>() > 0.9);
        garden.paused = true;
        let paused = pose(&garden, &visitor, &[]).unwrap();
        assert_eq!(paused.position, alarmed.position);
        garden.finished = true;
        assert!(pose(&garden, &visitor, &[]).is_none());
    }
}

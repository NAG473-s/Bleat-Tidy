//! Secondary motion on the two playable Blender meshes.

use crate::{garden::Kind, grazing::smooth};
use std::f32::consts::TAU;

pub const TARGETS: usize = 18;

/// A quick rise, a held pose, then a softer release. All durations are in game seconds.
fn pulse(time: f32, rise: f32, hold: f32, fall: f32) -> f32 {
    smooth(time / rise) * (1. - smooth((time - rise - hold) / fall))
}

fn blink(time: f32, goat: bool) -> f32 {
    let (interval, first) = if goat { (5.37, 2.72) } else { (4.67, 2.24) };
    let t = (time - first).rem_euclid(interval * 2.);
    let first_blink = pulse(t % interval, 0.075, 0.045, 0.145);
    // Every other cycle has a smaller second blink.
    first_blink.max(0.82 * pulse(t - interval - 0.36, 0.067, 0.026, 0.12))
}

pub fn pose(
    weights: &mut [f32],
    kind: Kind,
    time: f32,
    stride: f32,
    pace: f32,
    tuck: f32,
    look: f32,
) {
    let goat = kind == Kind::Goat;
    let offset = if goat { 0.81 } else { 0. };
    let head_down = weights[2].clamp(0., 1.);
    let head_up = 1. - head_down;
    let lids = blink(time, goat);

    let ears = [(-1., 1.74, 3.91), (1., 2.88, 5.13)].map(|(side, start, period)| {
        let listen = pulse((time + offset - start).rem_euclid(period), 0.11, 0.08, 0.31);
        let bounce = (0.5 + 0.5 * (stride + side * 0.64).sin()) * pace * 0.27;
        (listen * 0.90 + bounce + (look * side).max(0.) * 0.36 + tuck * 0.34).min(1.)
    });

    let passing = stride.cos() * pace * (1. - tuck);
    let breath = (0.5 - 0.5 * (TAU * (time + offset) / if goat { 2.67 } else { 3.19 }).cos())
        * (1. - 0.65 * pace)
        * (1. - tuck);
    let swish = pulse((time + offset - 1.58).rem_euclid(4.31), 0.14, 0.04, 0.37);
    let tail = (swish + 0.24 * pace * (0.5 + 0.5 * stride.sin()) + 0.44 * tuck).min(1.);

    // Names and order match crew_poses in art/animal_poses.py. The head's two orientations
    // share each expression, so the eyelid still travels across the eye while it grazes.
    weights[8..].copy_from_slice(&[
        (-passing).max(0.),
        passing.max(0.),
        lids * head_up,
        lids * head_down,
        ears[0] * head_up,
        ears[0] * head_down,
        ears[1] * head_up,
        ears[1] * head_down,
        breath,
        tail,
    ]);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lowering_the_head_preserves_the_blink_and_each_ear_motion() {
        let mut raised = [0.; TARGETS];
        let mut lowered = [0.; TARGETS];
        lowered[2] = 0.78;
        for kind in [Kind::Sheep, Kind::Goat] {
            for i in 0..180 {
                let t = i as f32 / 24.;
                pose(&mut raised, kind, t, t, 0.6, 0., -0.5);
                pose(&mut lowered, kind, t, t, 0.6, 0., -0.5);
                for index in [10, 12, 14] {
                    assert!((raised[index] - lowered[index] - lowered[index + 1]).abs() < 1e-5);
                }
                assert!(lowered[8..].iter().all(|w| (0.0..=1.0).contains(w)));
            }
        }
        assert!(blink(2.33, false) > 0.99 && blink(2.33, true) < 0.01);
    }

    #[test]
    fn diagonal_pairs_pass_in_turn_and_stop_when_the_goat_jumps() {
        let mut w = [0.; TARGETS];
        pose(&mut w, Kind::Goat, 1., 0., 1., 0., 0.);
        assert_eq!(&w[8..10], &[0., 1.]);
        pose(&mut w, Kind::Goat, 1., std::f32::consts::PI, 1., 0., 0.);
        assert_eq!(&w[8..10], &[1., 0.]);
        pose(&mut w, Kind::Goat, 1., 0., 1., 1., 0.);
        assert_eq!(&w[8..10], &[0., 0.]);
    }
}

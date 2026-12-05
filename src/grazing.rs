//! Presentation of a bite, from the first bend of the plant to the last jaw stroke.

use crate::{
    garden::{
        BITE, Cell, CellKind, GLEE_BITE, GOAT_BITE, GOAT_MUZZLE, Garden, Kind, LAMB_BITE,
        LAMB_MUZZLE, LambState, MUZZLE,
    },
    level::WeedKind,
};
use bevy::prelude::*;

pub fn smooth(value: f32) -> f32 {
    let t = value.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

/// Presentation can resume mid-garden from a host snapshot, or at time zero on the same pasture.
#[derive(Default)]
pub struct GardenClock(Option<(usize, f32)>);

impl GardenClock {
    pub fn advance(&mut self, garden: &Garden) -> Option<f32> {
        let (level, time) = self.0.replace((garden.level, garden.time))?;
        let dt = garden.time - time;
        (level == garden.level && (0.0..=0.5).contains(&dt)).then_some(dt)
    }
}

/// Keep the old stand of grass long enough for the nose to draw its blades together.
pub struct Pluck {
    pub observed: u8,
    standing: u8,
    elapsed: f32,
    towards: Vec2,
}

impl Pluck {
    const DURATION: f32 = 0.16;

    pub fn new(bites: u8) -> Self {
        Self {
            observed: bites,
            standing: bites,
            elapsed: Self::DURATION,
            towards: Vec2::ZERO,
        }
    }

    pub fn advance(
        &mut self,
        bites: u8,
        dt: Option<f32>,
        contact: Option<Vec2>,
    ) -> (u8, Vec2, f32) {
        if dt.is_none() || bites > self.observed {
            *self = Self::new(bites);
        } else if bites < self.observed {
            self.standing = self.observed;
            self.observed = bites;
            self.towards = contact.unwrap_or_default();
            self.elapsed = if contact.is_some() {
                0.
            } else {
                Self::DURATION
            };
        } else {
            self.elapsed = (self.elapsed + dt.unwrap_or_default()).min(Self::DURATION);
        }
        if self.elapsed >= Self::DURATION {
            return (bites, Vec2::ZERO, 1.);
        }
        let pull = smooth(self.elapsed / Self::DURATION);
        (
            self.standing,
            self.towards * (1.55 * pull),
            1. - 0.32 * pull,
        )
    }
}

/// Use the same reach and owner order as the game, then pull towards the visible lips.
pub fn feeding_mouth(garden: &Garden, cell: &Cell) -> Option<Vec2> {
    let at = |pos: Vec2, facing: Vec2, muzzle: f32, reach: f32, lip: f32| {
        let centre = pos + facing * muzzle;
        (centre.distance_squared(cell.pos) < (reach + 0.06).powi(2)).then(|| {
            let pull = pos + facing * lip - cell.pos;
            pull.normalize_or(facing) * (0.44 + 0.65 * pull.length().min(1.))
        })
    };
    if cell.thorny {
        let goat = &garden.animals[Kind::Goat.index()];
        return (goat.nibble > 0. && garden.grounded(Kind::Goat))
            .then(|| at(goat.pos, goat.facing, GOAT_MUZZLE, GOAT_BITE, 0.84))
            .flatten();
    }
    let sheep = &garden.animals[Kind::Sheep.index()];
    if sheep.nibble > 0. && garden.flight.is_none() {
        let reach = if garden.glee > 0. && cell.kind != CellKind::Flower {
            GLEE_BITE
        } else {
            BITE
        };
        if let Some(towards) = at(sheep.pos, sheep.facing, MUZZLE, reach, 0.80) {
            return Some(towards);
        }
    }
    garden
        .lambs
        .iter()
        .filter(|l| l.state != LambState::Waiting && l.nibble > 0. && cell.kind != CellKind::Flower)
        .find_map(|l| at(l.pos, l.facing, LAMB_MUZZLE, LAMB_BITE, 0.28))
}

#[derive(Default, Component)]
pub struct Feeding {
    phase: Option<f32>,
    rest: Option<RestingTurn>,
    pub tug: f32,
}

struct RestingTurn {
    heading: f32,
    offset: f32,
    remaining: f32,
}

#[derive(Default)]
pub struct FeedingPose {
    pub dip: f32,
    pub chew: f32,
    pub food: f32,
}

impl Feeding {
    /// The neck finishes the reach. On the last bite, hold that bearing through the chew.
    pub fn aim(
        &mut self,
        heading: f32,
        shown: f32,
        traveling: f32,
        bearing: Option<f32>,
        dt: f32,
    ) -> (f32, f32) {
        const NECK: f32 = 0.46;
        if let Some(bearing) = bearing {
            let delta = relative_yaw(heading, bearing);
            let pivot = (delta - delta.clamp(-NECK, NECK)) * (1. - traveling);
            self.rest = (traveling < 0.06).then_some(RestingTurn {
                heading,
                offset: delta,
                remaining: 1.30,
            });
            return (
                heading + pivot,
                (relative_yaw(shown, bearing) / NECK).clamp(-1., 1.),
            );
        }
        if let Some(rest) = &mut self.rest
            && traveling < 0.06
            && relative_yaw(rest.heading, heading).abs() < 0.08
            && rest.remaining > 0.
        {
            rest.remaining = (rest.remaining - dt).max(0.);
            return (heading + rest.offset * smooth(rest.remaining / 0.66), 0.);
        }
        self.rest = None;
        (heading, 0.)
    }

    /// An isolated nibble still gets to finish its chew after the game clears Animal::nibble.
    pub fn advance(
        &mut self,
        dt: Option<f32>,
        nibbling: bool,
        goat: bool,
        depth: f32,
    ) -> FeedingPose {
        let Some(dt) = dt else {
            *self = Self::default();
            return FeedingPose::default();
        };
        let duration = if goat { 0.58 } else { 0.49 };
        let next = match self.phase {
            Some(p) if p + dt / duration < 1. => Some(p + dt / duration),
            Some(p) if nibbling => Some((p + dt / duration).fract()),
            None if nibbling => Some(0.),
            _ => None,
        };
        self.phase = next;
        let Some(p) = next else {
            self.tug = 0.;
            return FeedingPose::default();
        };
        let close = smooth(p / 0.24);
        let release = smooth((p - 0.38) / 0.31);
        self.tug = close * (1. - smooth((p - 0.40) / 0.18));
        let food = smooth((p - 0.28) / 0.14) * (1. - smooth((p - 0.57) / 0.39));
        let jaw = (0.5 - 0.5 * (std::f32::consts::TAU * (p - 0.44) * 2.8).cos()) * release;
        FeedingPose {
            dip: depth * (0.63 + 0.37 * close - 0.39 * release),
            chew: 0.32 * self.tug + jaw,
            food,
        }
    }
}

pub fn browse_depth(kind: WeedKind, left: f32) -> f32 {
    let reach_up = match kind {
        WeedKind::Bramble => 0.49,
        WeedKind::Scrub => 0.42,
        WeedKind::Thistle | WeedKind::Dandelion => 0.34,
        WeedKind::Seaweed => 0.06,
    };
    1. - reach_up * smooth(left)
}

fn relative_yaw(from: f32, to: f32) -> f32 {
    (to - from).sin().atan2((to - from).cos())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_local_bite_pulls_the_old_stand_and_pause_holds_it() {
        let mut p = Pluck::new(2);
        let mouth = Some(Vec2::X);
        assert_eq!(p.advance(1, Some(0.02), mouth).0, 2);
        let midway = p.advance(1, Some(0.08), None);
        assert!(midway.1.x > 0.7 && midway.2 < 1.);
        assert_eq!(p.advance(1, Some(0.), None), midway);
        assert_eq!(p.advance(1, Some(0.09), None), (1, Vec2::ZERO, 1.));
        assert_eq!(p.advance(0, Some(0.02), None).0, 0);
        assert_eq!(p.advance(2, None, None).0, 2);
    }

    #[test]
    fn one_nibble_leaves_food_to_chew_then_closes_the_mouth() {
        let mut feeding = Feeding::default();
        assert_eq!(feeding.advance(Some(0.02), true, false, 1.).food, 0.);
        let hold = feeding.advance(Some(0.22), false, false, 1.);
        assert!(hold.food > 0.95);
        assert_eq!(feeding.advance(Some(0.), false, false, 1.).food, hold.food);
        assert!(feeding.advance(Some(0.12), false, false, 1.).chew > 0.1);
        assert_eq!(feeding.advance(Some(0.20), false, false, 1.).dip, 0.);
        assert_eq!(feeding.tug, 0.);
    }

    #[test]
    fn the_goat_finishes_chewing_in_place_and_obeys_the_next_step() {
        let mut feeding = Feeding::default();
        let (body, neck) = feeding.aim(0., 0., 0., Some(2.4), 0.04);
        assert!(body > 1.9 && neck > 0.99);
        assert_eq!(feeding.aim(0., body, 0., None, 0.4), (2.4, 0.));
        assert_eq!(feeding.aim(-0.2, body, 0.5, None, 0.04), (-0.2, 0.));
    }

    #[test]
    fn a_goat_reaches_down_as_a_bramble_loses_its_shoots() {
        assert!(browse_depth(WeedKind::Bramble, 1.) < browse_depth(WeedKind::Bramble, 0.3));
        assert!(browse_depth(WeedKind::Seaweed, 1.) > 0.9);
        assert!((relative_yaw(3.1, -3.1) - 0.0832).abs() < 0.001);
    }
}

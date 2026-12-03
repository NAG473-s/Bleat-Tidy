use bevy::prelude::*;

pub const GOAL_PERCENT: usize = 80;
pub const BERRIES: [Vec2; 3] = [Vec2::new(0., -0.92), Vec2::ZERO, Vec2::new(0., 0.92)];
const HALF_WIDTH: f32 = 9.68;
const HALF_DEPTH: f32 = 5.47;
const WALL_EDGE: f32 = 0.73;
const GAP_HALF: f32 = 1.24;
const JUMP_TIME: f32 = 0.76;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Sheep,
    Goat,
}

impl Kind {
    pub fn other(self) -> Self {
        match self {
            Self::Sheep => Self::Goat,
            Self::Goat => Self::Sheep,
        }
    }

    pub fn index(self) -> usize {
        match self {
            Self::Sheep => 0,
            Self::Goat => 1,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Animal {
    pub pos: Vec2,
    pub facing: Vec2,
    pub stride: f32,
    pub speed: f32,
    pub jump_left: f32,
    pub nibble: f32,
}

impl Animal {
    fn new(pos: Vec2, facing: Vec2) -> Self {
        Self {
            pos,
            facing: facing.normalize(),
            stride: 0.,
            speed: 0.,
            jump_left: 0.,
            nibble: 0.,
        }
    }

    pub fn height(&self) -> f32 {
        (std::f32::consts::PI * self.jump_left / JUMP_TIME)
            .sin()
            .max(0.)
            * 1.14
    }
}

pub struct Cell {
    pub pos: Vec2,
    pub cut: bool,
}

#[derive(Resource)]
pub struct Garden {
    pub animals: [Animal; 2],
    pub active: Kind,
    pub coop: bool,
    pub paused: bool,
    pub finished: bool,
    pub sound: bool,
    pub cells: Vec<Cell>,
    pub cut: usize,
    pub brambles: [f32; 3],
    pub lane: Option<Vec2>,
}

fn in_flowerbed(p: Vec2) -> bool {
    [
        (-9.05, 4.5, 0.78),
        (5.5, -1.55, 0.90),
        (1.57, 4.8, 0.69),
        (-1.7, -4.67, 0.68),
    ]
    .iter()
    .any(|&(x, z, r)| p.distance_squared(Vec2::new(x, z)) < r * r)
}

// Trunks and garden furniture have the same footprints as the Blender scene.
fn solid_prop(p: Vec2) -> bool {
    [
        (-8.57, -4.63, 0.69),
        (7.51, -4.26, 0.78),
        (9., -2.92, 0.58),
        (8.47, 4.32, 0.56),
        (2.12, -4.85, 0.29),
        (3.72, -4.85, 0.29),
    ]
    .iter()
    .any(|&(x, z, r)| p.distance_squared(Vec2::new(x, z)) < r * r)
        || ((p.x + 8.60).abs() < 1.05 && (p.y + 3.48).abs() < 0.65)
}

impl Default for Garden {
    fn default() -> Self {
        let mut cells = Vec::new();
        for row in 0..12 {
            for col in 0..22 {
                let x = (col as f32 - 10.5) * 0.87;
                let z = (row as f32 - 5.5) * 0.87;
                let p = Vec2::new(x, z);
                let picnic = x > 6.7 && z > 3.48;
                if x.abs() > 0.83 && !solid_prop(p) && !in_flowerbed(p) && !picnic {
                    cells.push(Cell { pos: p, cut: false });
                }
            }
        }
        Self {
            animals: [
                Animal::new(Vec2::new(-5.65, 1.5), Vec2::new(0.7, 1.)),
                Animal::new(Vec2::new(-2.2, -0.55), Vec2::new(-0.45, 1.)),
            ],
            active: Kind::Sheep,
            coop: false,
            paused: false,
            finished: false,
            sound: true,
            cells,
            cut: 0,
            brambles: [1.; 3],
            lane: None,
        }
    }
}

#[derive(Default)]
pub struct Harvest {
    pub grass: Option<Vec2>,
    pub berry: Option<Vec2>,
    pub won: bool,
}

impl Garden {
    pub fn reset(&mut self) {
        let (coop, sound) = (self.coop, self.sound);
        *self = Self {
            coop,
            sound,
            ..Self::default()
        };
    }

    pub fn cleared(&self) -> usize {
        self.brambles.iter().filter(|v| **v <= 0.).count()
    }

    pub fn percent(&self) -> usize {
        self.cut * 100 / self.cells.len()
    }

    pub fn command(&mut self, kind: Kind) {
        if self.paused || self.finished {
            return;
        }
        match kind {
            Kind::Sheep => {
                self.lane = if self.lane.is_some() {
                    None
                } else {
                    Some(self.animals[0].facing)
                };
            }
            Kind::Goat if self.animals[1].jump_left == 0. => self.animals[1].jump_left = JUMP_TIME,
            Kind::Goat => {}
        }
    }

    pub fn route_to(&self, kind: Kind, target: Vec2) -> Vec<Vec2> {
        use std::collections::VecDeque;
        const COLS: usize = 47;
        const ROWS: usize = 27;
        const STEP: f32 = 0.42;
        let start = self.animals[kind.index()].pos;
        let gate_open = self.cleared() == BERRIES.len();
        let passable = |p: Vec2| {
            p.x.abs() <= HALF_WIDTH
                && p.y.abs() <= HALF_DEPTH
                && !solid_prop(p)
                && (p.x.abs() >= WALL_EDGE || (gate_open && p.y.abs() < GAP_HALF))
        };
        let clear_line = |from: Vec2, to: Vec2| {
            let steps = (from.distance(to) / 0.10).ceil().max(1.0) as usize;
            (1..=steps).all(|s| passable(from.lerp(to, s as f32 / steps as f32)))
        };
        if clear_line(start, target) {
            return vec![target];
        }

        let position =
            |id: usize| Vec2::new((id % COLS) as f32 - 23.0, (id / COLS) as f32 - 13.0) * STEP;
        let source = (0..COLS * ROWS)
            .filter(|&id| passable(position(id)))
            .min_by(|&a, &b| {
                position(a)
                    .distance_squared(start)
                    .total_cmp(&position(b).distance_squared(start))
            })
            .expect("the orchard contains walkable ground");
        let mut previous = vec![usize::MAX; COLS * ROWS];
        previous[source] = source;
        let mut queue = VecDeque::from([source]);
        let mut closest = source;
        while let Some(id) = queue.pop_front() {
            if position(id).distance_squared(target) < position(closest).distance_squared(target) {
                closest = id;
            }
            for (dx, dz) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                let x = (id % COLS) as isize + dx;
                let z = (id / COLS) as isize + dz;
                if !(0..COLS as isize).contains(&x) || !(0..ROWS as isize).contains(&z) {
                    continue;
                }
                let next = z as usize * COLS + x as usize;
                if previous[next] == usize::MAX && passable(position(next)) {
                    previous[next] = id;
                    queue.push_back(next);
                }
            }
        }
        // Keep the list in reverse so a completed waypoint can be popped without shifting it.
        let mut route = Vec::new();
        if clear_line(position(closest), target) {
            route.push(target);
        }
        let mut id = closest;
        while id != source {
            let p = position(id);
            if route.len() >= 2 && clear_line(p, route[route.len() - 2]) {
                route.pop();
            }
            route.push(p);
            id = previous[id];
        }
        while route.len() >= 2 && clear_line(start, route[route.len() - 2]) {
            route.pop();
        }
        route
    }

    fn walk(&mut self, kind: Kind, dir: Vec2, dt: f32) {
        let gate_open = self.cleared() == BERRIES.len();
        let a = &mut self.animals[kind.index()];
        let speed = if kind == Kind::Goat { 4.65 } else { 4.05 };
        a.jump_left = (a.jump_left - dt).max(0.);
        a.nibble = (a.nibble - dt).max(0.);
        let start = a.pos;
        let delta = dir.clamp_length_max(1.) * speed * dt;
        for shift in [Vec2::new(delta.x, 0.), Vec2::new(0., delta.y)] {
            let p = (a.pos + shift).clamp(
                Vec2::new(-HALF_WIDTH, -HALF_DEPTH),
                Vec2::new(HALF_WIDTH, HALF_DEPTH),
            );
            let closed = !gate_open || p.y.abs() >= GAP_HALF;
            let jumping_wall = kind == Kind::Goat && a.height() > 0.46 && p.y.abs() > GAP_HALF;
            if p.x.abs() < WALL_EDGE && closed && !jumping_wall {
                // A goat landing astride the wall can always step back off it.
                if a.pos.x.abs() >= WALL_EDGE || p.x.abs() <= a.pos.x.abs() {
                    continue;
                }
            }
            if !solid_prop(p) {
                a.pos = p;
            }
        }
        let distance = a.pos.distance(start);
        a.speed = distance / dt;
        a.stride += distance * 6.;
        if dir.length_squared() > 0.01 {
            a.facing = dir.normalize();
        }
        if kind == Kind::Sheep && self.lane.is_some() && distance < delta.length() * 0.45 {
            self.lane = None;
        }
    }

    pub fn tick(&mut self, dt: f32, sheep_input: Vec2, goat_input: Vec2) -> Harvest {
        let mut harvest = Harvest::default();
        if self.paused || self.finished || dt <= 0. {
            return harvest;
        }
        let dt = dt.min(0.05);
        if let Some(lane) = self.lane
            && sheep_input.length_squared() > 0.
            && lane.dot(sheep_input.normalize()) < 0.94
        {
            self.lane = None;
        }
        self.walk(Kind::Sheep, self.lane.unwrap_or(sheep_input), dt);
        self.walk(Kind::Goat, goat_input, dt);
        let sheep = &mut self.animals[0];
        let muzzle = sheep.pos + sheep.facing * 0.43;
        for cell in &mut self.cells {
            if !cell.cut && cell.pos.distance_squared(muzzle) < 0.86 * 0.86 {
                cell.cut = true;
                self.cut += 1;
                sheep.nibble = 0.25;
                harvest.grass = Some(cell.pos);
            }
        }
        let goat = &mut self.animals[1];
        if goat.height() < 0.25
            && let Some((idx, _)) = BERRIES
                .iter()
                .enumerate()
                .filter(|(i, _)| self.brambles[*i] > 0.)
                .map(|(i, p)| (i, p.distance_squared(goat.pos)))
                .filter(|(_, d)| *d < 1.43 * 1.43)
                .min_by(|a, b| a.1.total_cmp(&b.1))
        {
            self.brambles[idx] = (self.brambles[idx] - dt / 0.74).max(0.);
            goat.nibble = 0.15;
            if self.brambles[idx] <= 0. {
                harvest.berry = Some(BERRIES[idx]);
            }
        }
        if self.cleared() == BERRIES.len() && self.percent() >= GOAL_PERCENT {
            self.finished = true;
            self.lane = None;
            harvest.won = true;
        }
        harvest
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn goat_opens_the_same_passage_that_blocks_the_sheep() {
        let mut g = Garden::default();
        g.animals[0].pos = Vec2::new(-1., 0.);
        for _ in 0..90 {
            g.tick(1. / 60., Vec2::X, Vec2::ZERO);
        }
        assert!(g.animals[0].pos.x < 0.);
        g.animals[1].pos = Vec2::new(-0.8, 0.);
        for _ in 0..180 {
            g.tick(1. / 60., Vec2::ZERO, Vec2::ZERO);
        }
        assert_eq!(g.cleared(), 3);
        for _ in 0..40 {
            g.tick(1. / 60., Vec2::X, Vec2::ZERO);
        }
        assert!(g.animals[0].pos.x > 1.);
    }

    #[test]
    fn assigned_strip_keeps_mowing_after_switch_and_stops_at_fence() {
        let mut g = Garden::default();
        g.animals[0].pos = Vec2::new(-4., 2.);
        g.animals[0].facing = Vec2::NEG_X;
        g.command(Kind::Sheep);
        g.active = Kind::Goat;
        for _ in 0..240 {
            g.tick(1. / 60., Vec2::ZERO, Vec2::ZERO);
        }
        assert!(g.cut > 8 && g.lane.is_none());
        assert!((g.animals[0].pos.x + HALF_WIDTH).abs() < 0.05);
    }

    #[test]
    fn both_objectives_are_required_and_reset_preserves_player_preferences() {
        let mut g = Garden {
            coop: true,
            sound: false,
            ..Garden::default()
        };
        for c in &mut g.cells {
            c.cut = true;
        }
        g.cut = g.cells.len();
        assert!(!g.tick(0.02, Vec2::ZERO, Vec2::ZERO).won);
        g.brambles = [0.; 3];
        assert!(g.tick(0.02, Vec2::ZERO, Vec2::ZERO).won);
        g.reset();
        assert!(g.coop && !g.sound && !g.finished && g.cut == 0 && g.cleared() == 0);
    }
    #[test]
    fn both_animals_can_finish_the_orchard_from_their_spawn_points() {
        fn walk_to(g: &mut Garden, kind: Kind, target: Vec2) {
            for _ in 0..400 {
                if g.finished {
                    return;
                }
                let delta = target - g.animals[kind.index()].pos;
                if delta.length() < 0.09 {
                    return;
                }
                let mut input = [Vec2::ZERO; 2];
                input[kind.index()] = delta.normalize();
                g.tick(1.0 / 60.0, input[0], input[1]);
            }
            panic!(
                "Could not reach {target:?} from {:?}",
                g.animals[kind.index()].pos
            );
        }
        let mut game = Garden::default();
        walk_to(&mut game, Kind::Goat, Vec2::new(-0.88, 0.0));
        for _ in 0..160 {
            game.tick(1.0 / 60.0, Vec2::ZERO, Vec2::ZERO);
        }
        assert_eq!(game.cleared(), 3);
        for side in [-1.0, 1.0] {
            walk_to(&mut game, Kind::Sheep, Vec2::new(-1.35, 0.0));
            walk_to(&mut game, Kind::Sheep, Vec2::new(side * 1.35, 0.0));
            for (row, z) in [-4.24, -3.2, -1.7, -0.2, 1.3, 2.8, 4.3, 5.2]
                .into_iter()
                .enumerate()
            {
                let far = if z < -2.0 {
                    6.65
                } else if z > 3.5 && side > 0.0 {
                    7.3
                } else {
                    8.85
                };
                let (from, to) = if row % 2 == 0 {
                    (1.35, far)
                } else {
                    (far, 1.35)
                };
                walk_to(&mut game, Kind::Sheep, Vec2::new(side * from, z));
                walk_to(&mut game, Kind::Sheep, Vec2::new(side * to, z));
            }
        }
        assert!(game.finished, "Mown area: {}%", game.percent());
    }
    #[test]
    fn click_route_uses_the_opening_and_respects_a_closed_gate() {
        let mut game = Garden::default();
        let target = Vec2::new(6.7, -3.4);
        let closed = game.route_to(Kind::Sheep, target);
        assert!(closed.iter().all(|p| p.x < 0.));
        game.brambles = [0.; 3];
        let mut path = game.route_to(Kind::Sheep, target);
        for _ in 0..900 {
            let Some(&next) = path.last() else {
                break;
            };
            let delta = next - game.animals[0].pos;
            if delta.length() < 0.14 {
                path.pop();
            } else {
                game.tick(1.0 / 60.0, delta.normalize(), Vec2::ZERO);
            }
        }
        assert!(path.is_empty() && game.animals[0].pos.distance(target) < 0.2);
    }
}

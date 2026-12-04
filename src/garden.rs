use crate::level::{Level, WeedKind, levels};
use bevy::prelude::*;

const JUMP_TIME: f32 = 0.76;
/// The goat clears a low wall while higher than this.
const JUMP_CLEAR: f32 = 0.46;
/// Grass keeps this far from wall stones.
const WALL_MARGIN: f32 = 0.1;
/// The sheep's mouth sits this far in front of it and bites this far around.
const MUZZLE: f32 = 0.43;
const BITE: f32 = 0.86;
/// Tall grass takes its second bite only after this rest, so one quick pass is one bite.
const TALL_REST: f32 = 0.8;
/// A sprinkler warns this many seconds before it starts.
const SPRINKLER_WARNING: f32 = 1.;
/// The share of the lawn that earns the clean star.
pub const CLEAN_PERCENT: usize = 95;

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
    fn new((pos, facing): (Vec2, Vec2)) -> Self {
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

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CellKind {
    Grass,
    /// Needs two bites.
    Tall,
    /// Must not be eaten.
    Flower,
}

pub struct Cell {
    pub pos: Vec2,
    pub kind: CellKind,
    /// Bites until mown, or until eaten for a flower.
    pub bites: u8,
    rest: f32,
}

impl Cell {
    fn new(pos: Vec2, kind: CellKind) -> Self {
        Self {
            pos,
            kind,
            bites: if kind == CellKind::Tall { 2 } else { 1 },
            rest: 0.,
        }
    }

    pub fn cut(&self) -> bool {
        self.bites == 0
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Spray {
    Off,
    /// About to start.
    Soon,
    On,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Stars {
    pub done: bool,
    pub fast: bool,
    pub clean: bool,
}

#[derive(Resource)]
pub struct Garden {
    pub level: usize,
    pub animals: [Animal; 2],
    pub active: Kind,
    pub coop: bool,
    pub paused: bool,
    pub finished: bool,
    pub sound: bool,
    pub cells: Vec<Cell>,
    /// Mown lawn cells. Flowers are not lawn.
    pub cut: usize,
    pub lawn: usize,
    pub flowers_eaten: usize,
    /// What is left of each weed of the level: 1 untouched, 0 eaten.
    pub weeds: Vec<f32>,
    pub lane: Option<Vec2>,
    /// Seconds played, pauses not counted.
    pub time: f32,
}

impl Default for Garden {
    fn default() -> Self {
        Self::new(0)
    }
}

#[derive(Default)]
pub struct Harvest {
    pub grass: Option<Vec2>,
    pub flower: Option<Vec2>,
    pub weed: Option<Vec2>,
    pub won: bool,
}

impl Garden {
    pub fn new(level: usize) -> Self {
        let def = &levels()[level];
        let mut cells = Vec::new();
        // Lawn cells cover the pasture, centred like the pasture itself.
        let cols = (def.half.x * 2. / CELL) as usize;
        let rows = (def.half.y * 2. / CELL) as usize;
        for row in 0..rows {
            for col in 0..cols {
                let p = Vec2::new(
                    (col as f32 - (cols as f32 - 1.) / 2.) * CELL,
                    (row as f32 - (rows as f32 - 1.) / 2.) * CELL,
                );
                let blocked = def
                    .walls
                    .iter()
                    .any(|w| w.body.grown(WALL_MARGIN).contains(p))
                    || def.trees.iter().any(|c| c.contains(p))
                    || def.blocks.iter().any(|r| r.contains(p))
                    || def.beds.iter().any(|c| c.contains(p))
                    || def.bare.iter().any(|r| r.contains(p));
                if blocked {
                    continue;
                }
                let kind = if def.flowers.iter().any(|c| c.contains(p)) {
                    CellKind::Flower
                } else if def.tall.iter().any(|r| r.contains(p)) {
                    CellKind::Tall
                } else {
                    CellKind::Grass
                };
                cells.push(Cell::new(p, kind));
            }
        }
        let lawn = cells.iter().filter(|c| c.kind != CellKind::Flower).count();
        Self {
            level,
            animals: def.spawns.map(Animal::new),
            active: Kind::Sheep,
            coop: false,
            paused: false,
            finished: false,
            sound: true,
            cells,
            cut: 0,
            lawn,
            flowers_eaten: 0,
            weeds: vec![1.; def.weeds.len()],
            lane: None,
            time: 0.,
        }
    }

    pub fn level(&self) -> &'static Level {
        &levels()[self.level]
    }

    /// Starts this garden over, keeping the player's mode and sound.
    pub fn reset(&mut self) {
        self.switch_level(self.level);
    }

    pub fn switch_level(&mut self, level: usize) {
        let (coop, sound) = (self.coop, self.sound);
        *self = Self {
            coop,
            sound,
            ..Self::new(level)
        };
    }

    pub fn next_level(&mut self) {
        self.switch_level((self.level + 1) % levels().len());
    }

    /// Weeds eaten so far.
    pub fn cleared(&self) -> usize {
        self.weeds.iter().filter(|w| **w <= 0.).count()
    }

    pub fn weeds_cleared(&self) -> bool {
        self.weeds.iter().all(|w| *w <= 0.)
    }

    pub fn percent(&self) -> usize {
        (self.cut * 100).checked_div(self.lawn).unwrap_or(100)
    }

    /// The job is done: the player may finish now or keep mowing for the clean star.
    pub fn goal_reached(&self) -> bool {
        self.weeds_cleared() && self.percent() >= self.level().goal
    }

    /// Ends the garden if the job is done. Returns whether it ended.
    pub fn finish(&mut self) -> bool {
        if self.finished || self.paused || !self.goal_reached() {
            return false;
        }
        self.finished = true;
        self.lane = None;
        true
    }

    pub fn stars(&self) -> Stars {
        Stars {
            done: self.finished,
            fast: self.time <= self.level().par,
            clean: self.flowers_eaten == 0 && self.percent() >= CLEAN_PERCENT,
        }
    }

    pub fn spray(&self, sprinkler: usize) -> Spray {
        let s = &self.level().sprinklers[sprinkler];
        let t = (self.time + s.phase).rem_euclid(s.period);
        if t < s.on {
            Spray::On
        } else if t > s.period - SPRINKLER_WARNING {
            Spray::Soon
        } else {
            Spray::Off
        }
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

    fn gate_open(&self, wall: usize) -> bool {
        let Some(gap) = self.level().walls[wall].gap else {
            return true;
        };
        let weeds = self.level().weeds.iter().zip(&self.weeds);
        weeds
            .filter(|(w, _)| w.kind != WeedKind::Thistle && gap.contains(w.spot.pos))
            .all(|(_, left)| *left <= 0.)
    }

    /// Everything that stops `kind` at `p`, as (obstacle id, how deep `p` is inside it).
    /// Running sprinklers count only with `wet`, since they stop again soon.
    fn blockers(&self, kind: Kind, height: f32, p: Vec2, wet: bool) -> Vec<(usize, f32)> {
        let level = self.level();
        let mut found = Vec::new();
        for (i, wall) in level.walls.iter().enumerate() {
            if !wall.body.contains(p) {
                continue;
            }
            let blocks = match wall.gap {
                Some(gap) if gap.contains(p) => !self.gate_open(i),
                _ => !(kind == Kind::Goat && height > JUMP_CLEAR && wall.jumpable),
            };
            if blocks {
                found.push((i, wall.body.depth(p)));
            }
        }
        let solids = level.trees.iter().map(|c| c.depth(p));
        let solids = solids.chain(level.blocks.iter().map(|r| r.depth(p)));
        for (i, depth) in solids.enumerate() {
            if depth > 0. {
                found.push((1000 + i, depth));
            }
        }
        if kind == Kind::Sheep {
            for (i, (weed, left)) in level.weeds.iter().zip(&self.weeds).enumerate() {
                if weed.kind == WeedKind::Thistle && *left > 0. && weed.spot.contains(p) {
                    found.push((2000 + i, weed.spot.depth(p)));
                }
            }
            for (i, s) in level.sprinklers.iter().enumerate() {
                if wet && self.spray(i) == Spray::On && s.spot.contains(p) {
                    found.push((3000 + i, s.spot.depth(p)));
                }
            }
        }
        found
    }

    /// Where routes may lead. Sprinklers are ignored: by the time the animal arrives they may be off.
    fn passable(&self, kind: Kind, p: Vec2) -> bool {
        self.open(kind, p, false)
    }

    /// Like `passable`, and with `leaps` the goat is in the air, above every wall it can jump.
    fn open(&self, kind: Kind, p: Vec2, leaps: bool) -> bool {
        let half = self.level().half;
        let height = if leaps { 1. } else { 0. };
        p.x.abs() <= half.x
            && p.y.abs() <= half.y
            && self.blockers(kind, height, p, false).is_empty()
    }

    /// Would the goat walking from `pos` along `dir` run into something it has to jump?
    pub fn jump_ahead(&self, pos: Vec2, dir: Vec2) -> bool {
        let ahead = pos + dir.normalize_or_zero() * 0.4;
        !self.passable(Kind::Goat, ahead) && self.open(Kind::Goat, ahead, true)
    }

    /// Nothing may move deeper into what blocks it. An animal that ends up inside anyway (a goat
    /// landing on a wall, a sheep caught by a sprinkler) can always walk back out.
    fn can_move(&self, kind: Kind, height: f32, from: Vec2, to: Vec2) -> bool {
        let before = self.blockers(kind, height, from, true);
        self.blockers(kind, height, to, true)
            .iter()
            .all(|(id, depth)| before.iter().any(|(was, deep)| was == id && depth < deep))
    }

    /// Breadth-first search over a coarse grid of walkable points, starting next to `start`.
    /// Returns the start point and the predecessor of every point it reached.
    fn grid(&self) -> Grid {
        Grid::of(self.level().half)
    }

    fn flood(&self, kind: Kind, start: Vec2, leaps: bool) -> (usize, Vec<usize>) {
        let grid = self.grid();
        let source = (0..grid.len())
            .filter(|&id| self.open(kind, grid.point(id), leaps))
            .min_by(|&a, &b| {
                grid.point(a)
                    .distance_squared(start)
                    .total_cmp(&grid.point(b).distance_squared(start))
            })
            .expect("every garden has walkable ground");
        let mut previous = vec![usize::MAX; grid.len()];
        previous[source] = source;
        let mut queue = std::collections::VecDeque::from([source]);
        while let Some(id) = queue.pop_front() {
            for (dx, dz) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                let x = (id % grid.cols) as isize + dx;
                let z = (id / grid.cols) as isize + dz;
                if !(0..grid.cols as isize).contains(&x) || !(0..grid.rows as isize).contains(&z) {
                    continue;
                }
                let next = z as usize * grid.cols + x as usize;
                if previous[next] == usize::MAX && self.open(kind, grid.point(next), leaps) {
                    previous[next] = id;
                    queue.push_back(next);
                }
            }
        }
        (source, previous)
    }

    pub fn route_to(&self, kind: Kind, target: Vec2) -> Vec<Vec2> {
        self.route(kind, target, false)
    }

    /// A route for the goat that jumps the walls and narrow streams it can on the way. Whoever
    /// follows it has to jump there, see `jump_ahead`.
    pub fn leaping_route(&self, target: Vec2) -> Vec<Vec2> {
        self.route(Kind::Goat, target, true)
    }

    fn route(&self, kind: Kind, target: Vec2, leaps: bool) -> Vec<Vec2> {
        let start = self.animals[kind.index()].pos;
        let clear_line = |from: Vec2, to: Vec2| {
            let steps = (from.distance(to) / 0.10).ceil().max(1.0) as usize;
            (1..=steps).all(|s| self.open(kind, from.lerp(to, s as f32 / steps as f32), leaps))
        };
        if clear_line(start, target) {
            return vec![target];
        }
        let (source, previous) = self.flood(kind, start, leaps);
        let grid = self.grid();
        let closest = (0..grid.len())
            .filter(|&id| previous[id] != usize::MAX)
            .min_by(|&a, &b| {
                grid.point(a)
                    .distance_squared(target)
                    .total_cmp(&grid.point(b).distance_squared(target))
            })
            .unwrap_or(source);
        // Keep the list in reverse so a completed waypoint can be popped without shifting it.
        let mut route = Vec::new();
        if clear_line(grid.point(closest), target) {
            route.push(target);
        }
        let mut id = closest;
        while id != source {
            let p = grid.point(id);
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

    /// Where a sheep caught in a running sprinkler runs to.
    fn flee(&self, p: Vec2) -> Option<Vec2> {
        let level = self.level();
        (0..level.sprinklers.len())
            .find(|&i| self.spray(i) == Spray::On && level.sprinklers[i].spot.contains(p))
            .map(|i| (p - level.sprinklers[i].spot.pos).normalize_or(Vec2::X))
    }

    fn walk(&mut self, kind: Kind, dir: Vec2, dt: f32) {
        let mut a = self.animals[kind.index()].clone();
        let speed = if kind == Kind::Goat { 4.65 } else { 4.05 };
        a.jump_left = (a.jump_left - dt).max(0.);
        a.nibble = (a.nibble - dt).max(0.);
        let start = a.pos;
        let delta = dir.clamp_length_max(1.) * speed * dt;
        for shift in [Vec2::new(delta.x, 0.), Vec2::new(0., delta.y)] {
            let half = self.level().half;
            let p = (a.pos + shift).clamp(-half, half);
            if self.can_move(kind, a.height(), a.pos, p) {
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
        self.animals[kind.index()] = a;
    }

    pub fn tick(&mut self, dt: f32, sheep_input: Vec2, goat_input: Vec2) -> Harvest {
        let mut harvest = Harvest::default();
        if self.paused || self.finished || dt <= 0. {
            return harvest;
        }
        let dt = dt.min(0.05);
        self.time += dt;
        if let Some(lane) = self.lane
            && sheep_input.length_squared() > 0.
            && lane.dot(sheep_input.normalize()) < 0.94
        {
            self.lane = None;
        }
        let mut sheep_dir = self.lane.unwrap_or(sheep_input);
        if let Some(away) = self.flee(self.animals[0].pos) {
            sheep_dir = away;
            self.lane = None;
        }
        self.walk(Kind::Sheep, sheep_dir, dt);
        self.walk(Kind::Goat, goat_input, dt);

        let sheep = &mut self.animals[0];
        let muzzle = sheep.pos + sheep.facing * MUZZLE;
        for cell in &mut self.cells {
            cell.rest = (cell.rest - dt).max(0.);
            if cell.bites == 0 || cell.rest > 0. || cell.pos.distance_squared(muzzle) >= BITE * BITE
            {
                continue;
            }
            cell.bites -= 1;
            cell.rest = TALL_REST;
            sheep.nibble = 0.25;
            if cell.kind == CellKind::Flower {
                self.flowers_eaten += 1;
                harvest.flower = Some(cell.pos);
            } else {
                if cell.bites == 0 {
                    self.cut += 1;
                }
                harvest.grass = Some(cell.pos);
            }
        }

        let level = &levels()[self.level];
        let goat = &mut self.animals[1];
        if goat.height() < 0.25
            && let Some((i, _)) = level
                .weeds
                .iter()
                .enumerate()
                .filter(|(i, w)| self.weeds[*i] > 0. && w.spot.pos.distance(goat.pos) < w.reach)
                .map(|(i, w)| (i, w.spot.pos.distance_squared(goat.pos)))
                .min_by(|a, b| a.1.total_cmp(&b.1))
        {
            self.weeds[i] = (self.weeds[i] - dt / level.weeds[i].chew).max(0.);
            goat.nibble = 0.15;
            if self.weeds[i] <= 0. {
                harvest.weed = Some(level.weeds[i].spot.pos);
            }
        }
        // Mowing every last blade ends the garden by itself.
        if self.cut == self.lawn && self.finish() {
            harvest.won = true;
        }
        harvest
    }
}

/// Spacing of the lawn cells.
const CELL: f32 = 0.87;
/// Spacing of the walkable points the route search runs on.
const STEP: f32 = 0.42;

/// The route search grid over a pasture: an odd number of points each way, centred.
#[derive(Clone, Copy)]
struct Grid {
    cols: usize,
    rows: usize,
}

impl Grid {
    fn of(half: Vec2) -> Self {
        Self {
            cols: 2 * (half.x / STEP) as usize + 1,
            rows: 2 * (half.y / STEP) as usize + 1,
        }
    }

    fn len(&self) -> usize {
        self.cols * self.rows
    }

    fn point(&self, id: usize) -> Vec2 {
        let x = (id % self.cols) as f32 - (self.cols / 2) as f32;
        let z = (id / self.cols) as f32 - (self.rows / 2) as f32;
        Vec2::new(x, z) * STEP
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1. / 60.;

    fn run(g: &mut Garden, seconds: f32, sheep: Vec2, goat: Vec2) {
        for _ in 0..(seconds / DT).round() as usize {
            g.tick(DT, sheep, goat);
        }
    }

    /// Puts the sheep so its mouth is right on `spot`.
    fn mouth_on(g: &mut Garden, spot: Vec2) {
        g.animals[0].pos = spot - Vec2::X * MUZZLE;
        g.animals[0].facing = Vec2::X;
    }

    #[test]
    fn goat_opens_the_same_passage_that_blocks_the_sheep() {
        let mut g = Garden::default();
        g.animals[0].pos = Vec2::new(-1., 0.);
        run(&mut g, 1.5, Vec2::X, Vec2::ZERO);
        assert!(g.animals[0].pos.x < 0.);
        g.animals[1].pos = Vec2::new(-0.8, 0.);
        run(&mut g, 3., Vec2::ZERO, Vec2::ZERO);
        assert_eq!(g.cleared(), 3);
        run(&mut g, 0.67, Vec2::X, Vec2::ZERO);
        assert!(g.animals[0].pos.x > 1.);
    }

    #[test]
    fn the_goat_jumps_the_wall_but_not_the_brambles() {
        let jump_from = |z: f32| {
            let mut g = Garden::default();
            g.animals[1].pos = Vec2::new(-1.0, z);
            g.command(Kind::Goat);
            run(&mut g, 0.8, Vec2::ZERO, Vec2::X);
            g.animals[1].pos.x
        };
        assert!(jump_from(3.) > 0.73, "the goat should clear the wall");
        assert!(jump_from(0.) < 0., "the goat jumped the brambles");
        // Walking at the wall it sees the jump coming, but not at the brambles.
        let g = Garden::default();
        assert!(g.jump_ahead(Vec2::new(-1.0, 3.), Vec2::X));
        assert!(!g.jump_ahead(Vec2::new(-1.0, 0.), Vec2::X));
        assert!(!g.jump_ahead(Vec2::new(-4.0, 3.), Vec2::X));
        // A route to the other side of the wall goes straight over it. On foot, with the gap
        // still closed, the goat can't get there.
        let mut g = Garden::default();
        g.animals[1].pos = Vec2::new(-2., 3.);
        let across = Vec2::new(2., 3.);
        assert_eq!(g.leaping_route(across), vec![across]);
        assert_ne!(g.route_to(Kind::Goat, across).first(), Some(&across));
    }

    #[test]
    fn assigned_strip_keeps_mowing_after_switch_and_stops_at_fence() {
        let mut g = Garden::default();
        g.animals[0].pos = Vec2::new(-4., 2.);
        g.animals[0].facing = Vec2::NEG_X;
        g.command(Kind::Sheep);
        g.active = Kind::Goat;
        run(&mut g, 4., Vec2::ZERO, Vec2::ZERO);
        assert!(g.cut > 8 && g.lane.is_none());
        assert!((g.animals[0].pos.x + g.level().half.x).abs() < 0.05);
    }

    #[test]
    fn mowing_everything_finishes_and_reset_keeps_player_preferences() {
        let mut g = Garden {
            coop: true,
            sound: false,
            ..Garden::default()
        };
        for c in &mut g.cells {
            c.bites = 0;
        }
        g.cut = g.lawn;
        assert!(!g.tick(0.02, Vec2::ZERO, Vec2::ZERO).won);
        g.weeds.fill(0.);
        assert!(g.tick(0.02, Vec2::ZERO, Vec2::ZERO).won);
        g.reset();
        assert!(g.coop && !g.sound && !g.finished && g.cut == 0 && g.cleared() == 0);
        g.next_level();
        assert!(g.coop && !g.sound && g.level == 1);
    }

    #[test]
    fn the_job_is_done_at_the_goal_and_finishing_scores_stars() {
        let mut g = Garden::default();
        assert!(!g.finish());
        g.weeds.fill(0.);
        let mown = g.lawn * 85 / 100;
        for cell in &mut g.cells[..mown] {
            cell.bites = 0;
        }
        g.cut = mown;
        assert!(g.goal_reached() && !g.finished);
        g.time = 30.;
        assert!(g.finish());
        assert!(!g.finish(), "finished twice");
        assert_eq!(
            g.stars(),
            Stars {
                done: true,
                fast: true,
                clean: false
            }
        );
        g.cut = g.lawn;
        g.time = 999.;
        assert!(g.stars().clean && !g.stars().fast);
    }

    #[test]
    fn both_animals_can_finish_the_orchard_from_their_spawn_points() {
        fn walk_to(g: &mut Garden, kind: Kind, target: Vec2) {
            for _ in 0..400 {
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
        run(&mut game, 160. * DT, Vec2::ZERO, Vec2::ZERO);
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
        assert!(game.goal_reached(), "Mown area: {}%", game.percent());
        assert!(game.finish());
    }

    #[test]
    fn click_route_uses_the_opening_and_respects_a_closed_gate() {
        let mut game = Garden::default();
        let target = Vec2::new(6.7, -3.4);
        let closed = game.route_to(Kind::Sheep, target);
        assert!(closed.iter().all(|p| p.x < 0.));
        game.weeds.fill(0.);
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

    /// Every garden must be winnable: both animals stand free, the goat reaches every weed, and
    /// once the weeds are gone the sheep reaches every bit of lawn.
    #[test]
    fn every_garden_is_playable() {
        for (index, level) in levels().iter().enumerate() {
            let mut g = Garden::new(index);
            let name = level.name;
            for kind in [Kind::Sheep, Kind::Goat] {
                let pos = g.animals[kind.index()].pos;
                assert!(
                    g.passable(kind, pos),
                    "{name}: {kind:?} starts stuck at {pos:?}"
                );
            }
            assert!(g.lawn >= 100, "{name}: only {} lawn cells", g.lawn);
            let grid = g.grid();
            // The goat may jump walls and narrow streams on its way.
            let (_, goat_reach) = g.flood(Kind::Goat, g.animals[1].pos, true);
            for weed in &level.weeds {
                let reachable = (0..grid.len()).any(|id| {
                    goat_reach[id] != usize::MAX
                        && grid.point(id).distance(weed.spot.pos) < weed.reach - 0.05
                });
                assert!(
                    reachable,
                    "{name}: the goat can't reach the weed at {:?}",
                    weed.spot.pos
                );
            }
            for wall in &level.walls {
                if let Some(gap) = wall.gap {
                    let plugged = level.weeds.iter().any(|w| gap.contains(w.spot.pos));
                    assert!(plugged, "{name}: a wall gap has no brambles");
                }
            }
            g.weeds.fill(0.);
            let (_, sheep_reach) = g.flood(Kind::Sheep, g.animals[0].pos, false);
            for cell in g.cells.iter().filter(|c| c.kind != CellKind::Flower) {
                let reachable = (0..grid.len()).any(|id| {
                    sheep_reach[id] != usize::MAX
                        && grid.point(id).distance(cell.pos) < MUZZLE + BITE - 0.05
                });
                assert!(reachable, "{name}: the sheep can't mow {:?}", cell.pos);
            }
        }
    }

    #[test]
    fn both_animals_can_reach_each_finished_picnic() {
        for (index, level) in levels().iter().enumerate() {
            let mut garden = Garden::new(index);
            garden.weeds.fill(0.);
            let picnic = level
                .picnic
                .expect("each shipped garden has a picnic marker");
            for (kind, seat) in crate::meadow::PICNIC_SEATS {
                let seat = picnic + seat;
                assert!(garden.passable(kind, seat), "{}: {kind:?} seat", level.name);
                assert_eq!(
                    garden.route_to(kind, seat).first(),
                    Some(&seat),
                    "{}: {kind:?} route",
                    level.name
                );
            }
        }
    }

    #[test]
    fn eaten_flowers_cost_the_clean_star_and_are_no_lawn() {
        let mut g = Garden::new(1);
        let flower = g
            .cells
            .iter()
            .position(|c| c.kind == CellKind::Flower)
            .unwrap();
        let spot = g.cells[flower].pos;
        mouth_on(&mut g, spot);
        let harvest = g.tick(DT, Vec2::ZERO, Vec2::ZERO);
        assert_eq!(harvest.flower, Some(spot));
        assert_eq!((g.flowers_eaten, g.cut), (1, 0));
        g.cut = g.lawn;
        assert!(!g.stars().clean);
    }

    #[test]
    fn tall_grass_needs_a_second_bite() {
        let mut g = Garden::new(3);
        let tall = g
            .cells
            .iter()
            .position(|c| c.kind == CellKind::Tall)
            .unwrap();
        let spot = g.cells[tall].pos;
        mouth_on(&mut g, spot);
        g.tick(DT, Vec2::ZERO, Vec2::ZERO);
        assert_eq!((g.cells[tall].bites, g.cut), (1, 0));
        // A quick pass takes one bite, the second comes only after a rest.
        run(&mut g, 0.5, Vec2::ZERO, Vec2::ZERO);
        assert_eq!(g.cells[tall].bites, 1);
        run(&mut g, 0.5, Vec2::ZERO, Vec2::ZERO);
        assert!(g.cells[tall].cut());
        assert_eq!(g.cut, 1);
    }

    #[test]
    fn thistles_stop_the_sheep_until_the_goat_eats_them() {
        let mut g = Garden::new(2);
        let thistle = &g.level().weeds[0];
        let (spot, r) = (thistle.spot.pos, thistle.spot.r);
        g.animals[0].pos = spot - Vec2::X * (r + 0.3);
        run(&mut g, 1., Vec2::X, Vec2::ZERO);
        assert!(
            g.animals[0].pos.x < spot.x - r + 0.01,
            "sheep walked into the thistles"
        );
        g.animals[1].pos = spot + Vec2::Y * 0.2;
        run(&mut g, 1.5, Vec2::ZERO, Vec2::ZERO);
        assert!(g.weeds[0] <= 0.);
        run(&mut g, 1., Vec2::X, Vec2::ZERO);
        assert!(
            g.animals[0].pos.x > spot.x,
            "sheep still stuck at {:?}",
            g.animals[0].pos
        );
    }

    #[test]
    fn running_sprinklers_chase_the_sheep_out() {
        let mut g = Garden::new(4);
        let s = &g.level().sprinklers[0];
        let (spot, r) = (s.spot.pos, s.spot.r);
        assert_eq!(g.spray(0), Spray::On);
        g.animals[0].pos = spot + Vec2::X * 0.5;
        run(&mut g, 0.8, Vec2::ZERO, Vec2::ZERO);
        assert!(
            g.animals[0].pos.distance(spot) >= r - 0.05,
            "sheep stayed in the water"
        );
        let outside = g.animals[0].pos;
        run(&mut g, 0.5, (spot - outside).normalize(), Vec2::ZERO);
        assert!(
            g.animals[0].pos.distance(spot) >= r - 0.05,
            "sheep walked into the water"
        );
        // Once it stops, the sheep may go in and mow.
        g.time = s.on + 0.5 * (s.period - s.on) - 0.5;
        assert_eq!(g.spray(0), Spray::Off);
        let towards = (spot - g.animals[0].pos).normalize();
        run(&mut g, 0.4, towards, Vec2::ZERO);
        assert!(g.animals[0].pos.distance(spot) < r - 1.);
    }
}

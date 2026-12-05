use crate::level::{Circle, CowPath, Level, Rect, WeedKind, levels};
use bevy::prelude::*;

const JUMP_TIME: f32 = 0.76;
pub const JUMP_HEIGHT: f32 = 1.14;
/// The goat clears a low wall while higher than this.
const JUMP_CLEAR: f32 = 0.46;
/// Grass keeps this far from wall stones.
const WALL_MARGIN: f32 = 0.1;
/// Horizontal footprint of the sheep and goat, measured on the exported meshes.
const BODY_RADIUS: f32 = 0.65;
const HEAD_OFFSET: f32 = 0.58;
const HEAD_RADIUS: f32 = 0.62;
/// The sheep's mouth sits this far in front of it and bites this far around.
pub const MUZZLE: f32 = 0.43;
pub(crate) const BITE: f32 = 0.86;
/// Click routes keep the sheep this far from unmown flowers, so its mouth passes them by.
const FLOWER_BERTH: f32 = 1.1;
/// A click route round the flowers counts if it ends this close to where the sheep was sent.
const BERTH_SLACK: f32 = 1.5;
/// Tall grass takes its second bite only after this rest, so one quick pass is one bite.
const TALL_REST: f32 = 0.8;
/// A sprinkler warns this many seconds before it starts.
const SPRINKLER_WARNING: f32 = 1.;
/// The share of the lawn that earns the clean star.
pub const CLEAN_PERCENT: usize = 95;
/// From this share mown on, the last tufts show where they are.
pub const LEFTOVER_PERCENT: usize = 90;
/// A cow and an animal touch at this distance between their middles.
const COW_REACH: f32 = 1.35;
/// Cows keep this far apart.
const COW_SPACE: f32 = 2.2;
/// Cows keep their middle this far inside the fence.
const COW_FENCE: f32 = 1.2;
/// How far ahead of its middle a cow's nose is.
const COW_NOSE: f32 = 1.1;
/// The exported cow's muzzle reaches 1.51 m ahead of the pivot, and its body is 1.19 m wide.
const COW_HEAD_RADIUS: f32 = 0.42;
const COW_BODY_RADIUS: f32 = 0.60;
const COW_WALK: f32 = 1.1;
const COW_TROT: f32 = 2.6;
/// How fast a cow nudges an animal in its way to the side.
const COW_NUDGE: f32 = 1.2;
/// A goat closer than this (middle to middle, about 1 m between them) sends a cow trotting
/// away for `SCARE_SECONDS`.
const SCARE_DISTANCE: f32 = 2.2;
pub const SCARE_SECONDS: f32 = 4.;
/// Flowers this close to a cow's middle are trampled.
const TRAMPLE: f32 = 0.8;
/// A cow that gets nowhere this long gives up on its waypoint and heads for the next.
const COW_PATIENCE: f32 = 1.;
/// Cows graze this long at every waypoint and at the start, which gives the goat time to come.
const GRAZE_SECONDS: f32 = 3.;
/// A cow called home counts as in the stall from this close to the stall marker.
const STALL_REACH: f32 = 1.6;
/// Animals keep this far from a hay bale's rim.
pub const BALE_MARGIN: f32 = 0.35;
/// The goat pushes a bale it looks at from this close to its rim.
const PUSH_REACH: f32 = 0.6;
/// One push rolls a bale one lawn cell.
pub const BALE_STEP: f32 = CELL;
/// The goat rings the bell from this close.
pub const BELL_REACH: f32 = 1.4;
/// Before a gust the grass lies down this long.
const GUST_WARNING: f32 = 1.;
/// This far downwind of a rock or a hut, the föhn doesn't reach.
const LEE: f32 = 2.5;
/// The goat stands firmer in the wind than the sheep.
const GOAT_GRIP: f32 = 0.6;
/// The goat scrapes the snow away this far around it.
const SCRAPE: f32 = 0.8;
/// How fast the sheep slides over ice.
const SLIDE_SPEED: f32 = 5.2;
/// The first flakes fall this long before the snow covers the grass again.
const SNOW_WARNING: f32 = 2.;
/// Routes keep the sheep this far from the ice, so cutting a corner never puts it on it.
const ICE_MARGIN: f32 = 0.3;
/// This close to a fir, no snow reaches the ground.
const FIR_SHELTER: f32 = 2.;
/// A dandelion sows a seed spot this far away.
const SEED_REACH: f32 = 7.;
/// The first seeds drift this long before they land.
const SEED_WARNING: f32 = 2.;
/// The sheep calls a waiting lamb from this close.
pub const LAMB_CALL: f32 = 1.8;
/// Lambs run faster than the sheep, so they catch up with their place beside it.
const LAMB_SPEED: f32 = 5.8;
/// A lamb takes its time while it grazes a pen.
const LAMB_GRAZE_SPEED: f32 = 2.6;
/// A lamb's mouth is this far ahead of it and mows this far around.
pub(crate) const LAMB_MUZZLE: f32 = 0.2;
pub(crate) const LAMB_BITE: f32 = 0.62;
/// Spacing and number of the points of the sheep's trail that the lambs run along.
const TRAIL_STEP: f32 = 0.2;
const TRAIL_POINTS: usize = 64;
/// From this close to a creep the sheep sends its lambs into the pen.
pub const CREEP_REACH: f32 = 1.6;
/// The goat shakes a cherry tree from this far outside its trunk.
pub const SHAKE_REACH: f32 = 1.;
/// A cherry lands on a lawn cell this far from every flower and this close to where it was thrown.
const CHERRY_FLOWER_CLEAR: f32 = 1.5;
const CHERRY_SNAP: f32 = 1.;
/// The sheep eats a lying cherry from this close to its mouth.
pub const CHERRY_EAT: f32 = 0.55;
/// Seconds of cherry luck per cherry, and at most.
const GLEE_PER_CHERRY: f32 = 2.;
pub const GLEE_MAX: f32 = 12.;
/// How far the sheep's mouth reaches while its cherry luck lasts.
pub const GLEE_BITE: f32 = 1.45;
/// The goat's mouth for the thorny seams: how far ahead of it, and how far around.
pub const GOAT_MUZZLE: f32 = 0.45;
pub const GOAT_BITE: f32 = 0.6;
/// A gate's plates lie at least this far from its opening, so nobody lets itself in.
#[cfg(test)]
const PLATE_GAP: f32 = 2.5;
/// A goat landing this close to an end of a seesaw lands on it.
const SEESAW_SNAP: f32 = 1.;
/// The sheep stands on an end of a seesaw from this close.
pub const SEESAW_STAND: f32 = 0.7;
/// Seconds a flight over the hedge takes, and how high it goes.
pub const FLIGHT: f32 = 1.;
const FLIGHT_HEIGHT: f32 = 2.;
/// A sheep never lands this close to a flower.
const LANDING_CLEAR: f32 = 1.4;
/// Blocker ids of the closed gates start here.
const GATE_IDS: usize = 9000;
/// Animals walk this far inside the fence at most.
const FENCE_INSET: f32 = 0.01;
/// Gulls take off when the goat comes this close to the rim of their spot.
const GULL_FRIGHT: f32 = 1.;
/// How fast gulls fly to their next spot, and how long a flight lasts at least.
const GULL_SPEED: f32 = 7.;
const GULL_FLIGHT: f32 = 1.2;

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
            * JUMP_HEIGHT
    }
}

/// A cow on the pasture. It walks its round, is in the way of both animals, pushes them aside
/// and tramples flowers. A goat that comes close scares it off for a while.
#[derive(Clone, Debug, PartialEq)]
pub struct Cow {
    pub pos: Vec2,
    pub facing: Vec2,
    /// How fast it moved in the last step, for the walk.
    pub speed: f32,
    /// Seconds it still runs from the goat.
    pub scared: f32,
    /// Where it walks, in turn. A cow without a round keeps to its starting spot.
    round: Vec<Vec2>,
    next: usize,
    /// Seconds it still grazes before walking on.
    graze: f32,
    /// Seconds without getting anywhere.
    stuck: f32,
    /// Called by the bell: on its way to the stall, its round is that way.
    pub homing: bool,
    /// Heard the bell while its way to the stall was blocked: it sets off once the way is clear.
    /// Only the host knows; the guest hears the moo through `Garden::moos`.
    pub called: bool,
    /// In the stall: out of the way and out of sight.
    pub stabled: bool,
}

impl Cow {
    fn new(path: &CowPath) -> Self {
        let round = if path.round.is_empty() {
            vec![path.start]
        } else {
            path.round.clone()
        };
        Self {
            pos: path.start,
            facing: path.facing.normalize_or(Vec2::Y),
            speed: 0.,
            scared: 0.,
            round,
            next: 0,
            graze: GRAZE_SECONDS,
            stuck: 0.,
            homing: false,
            called: false,
            stabled: false,
        }
    }

    /// Sets off home along `way`, minding nothing else any more.
    fn head_home(&mut self, way: Vec<Vec2>) {
        self.round = way;
        (self.next, self.graze, self.scared, self.stuck) = (0, 0., 0., 0.);
        (self.homing, self.called) = (true, false);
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
    /// Direction of the last bite in eighths of a turn, starting at +Z.
    pub cut_heading: u8,
    /// Under snow: the sheep can't get at it until the goat has scraped it free.
    pub snow: bool,
    /// In a snow area of the level: a snowfall covers it again.
    pub drift: bool,
    /// In the seam around a rose bush: only the goat trims it, with one bite.
    pub thorny: bool,
    rest: f32,
}

impl Cell {
    fn new(pos: Vec2, kind: CellKind) -> Self {
        Self {
            pos,
            kind,
            bites: if kind == CellKind::Tall { 2 } else { 1 },
            cut_heading: 0,
            snow: false,
            drift: false,
            thorny: false,
            rest: 0.,
        }
    }

    pub fn cut(&self) -> bool {
        self.bites == 0
    }

    pub fn cut_yaw(&self) -> f32 {
        f32::from(self.cut_heading) * std::f32::consts::FRAC_PI_4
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
pub enum Gust {
    Calm,
    /// The grass lies down: a gust is coming.
    Soon,
    Blowing,
}

/// What the goat's button does where it stands.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum GoatAction {
    Jump,
    /// Push this bale; it may not budge.
    Push(usize),
    Ring,
    /// Open the sluice and drain the koogs.
    Open,
    /// Shake this cherry tree of the level, so its cherries fall.
    Shake(usize),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CherryState {
    Hanging,
    /// In the grass, for the sheep to eat.
    Lying,
    Gone,
}

/// A cherry of a cherry tree of the level, and the lawn cell it falls onto.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cherry {
    pub tree: usize,
    pub pos: Vec2,
    pub state: CherryState,
}

/// The sheep flying over a hedge from a seesaw, with `left` seconds to go.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Flight {
    pub from: Vec2,
    pub to: Vec2,
    pub left: f32,
}

/// Whose mouth mows a cell.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Mouth {
    Sheep,
    Lamb(usize),
    /// The goat, in the thorny seams only.
    Goat,
}

/// What a lamb is doing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LambState {
    /// Stands where it is until the sheep comes close.
    Waiting,
    /// Runs beside the sheep at this place of the flock, the first at 0.
    Following(usize),
    /// Grazes this pen of the level on its own.
    Grazing(usize),
}

/// A lamb. It waits for the sheep, then runs beside it and mows along. Nothing is in its way.
#[derive(Clone, Debug, PartialEq)]
pub struct Lamb {
    pub pos: Vec2,
    pub facing: Vec2,
    pub stride: f32,
    pub nibble: f32,
    pub state: LambState,
    /// The sheep has fetched it at least once.
    pub found: bool,
}

/// Where the lamb at `rank` runs: metres behind the sheep and to its side (left is positive).
fn flock_slot(rank: usize) -> (f32, f32) {
    let row = (rank / 2) as f32;
    let side = if rank.is_multiple_of(2) { 1. } else { -1. };
    (0.9 + 0.55 * row, side * (1.3 + row))
}

/// A flock of gulls: on a spot of the level, or on its way there.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Flock {
    /// The spot it sits on or flies to.
    pub spot: usize,
    /// Seconds of flight left; a flying flock is in nobody's way.
    pub flight: f32,
    /// Where the flight started.
    pub from: Vec2,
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
    pub cows: Vec<Cow>,
    /// Where each hay bale of the level lies now.
    pub bales: Vec<Vec2>,
    /// Bale pushes and bell rings so far, so both players hear them.
    pub pushes: u32,
    pub rings: u32,
    /// Bell rings that left a cow behind, so the guest hears its moo too.
    pub moos: u32,
    /// The sluice is open: the koogs are dry.
    pub drained: bool,
    pub gulls: Vec<Flock>,
    pub lambs: Vec<Lamb>,
    /// Where the sheep came from, newest point first: the lambs run along it.
    trail: std::collections::VecDeque<Vec2>,
    /// Seed spots that have sprouted. Each does so only once. The guest learns them from the
    /// snapshots.
    pub(crate) spent: Vec<bool>,
    pub cherries: Vec<Cherry>,
    /// Seconds of cherry luck left: the sheep mows a wider swath.
    pub glee: f32,
    /// Which end of each seesaw is down: false for the first end.
    pub tilts: Vec<bool>,
    pub flight: Option<Flight>,
    /// Whether each gate stood open at the last look, to hear it open and shut.
    gates_open: Vec<bool>,
    /// The way the sheep is sliding over ice, until it is off the ice or bumps into something.
    slide: Option<Vec2>,
    /// A cow that couldn't go home moos at the next step.
    pending_moo: Option<Vec2>,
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
    /// Index of the damaged plant, so both peers show its own petals or seeds.
    pub flower: Option<usize>,
    pub weed: Option<(Vec2, WeedKind)>,
    /// A cow that just took fright.
    pub moo: Option<Vec2>,
    /// A flock of gulls that just took off.
    pub gulls: Option<Vec2>,
    /// Snow the goat just scraped away.
    pub snow: Option<Vec2>,
    /// It just snowed on everything unmown.
    pub snowfall: bool,
    /// A lamb that just joined the sheep, or the creep the flock just went through.
    pub lamb: Option<Vec2>,
    /// A dandelion that just sprouted.
    pub sown: Option<Vec2>,
    /// The grass of the lush hollows just shot up.
    pub grown: bool,
    /// A cherry the sheep just ate.
    pub cherry: Option<Vec2>,
    /// A thorny tuft the goat just trimmed.
    pub trim: Option<Vec2>,
    /// A gate that just opened (true) or shut.
    pub creak: Option<(Vec2, bool)>,
    /// The end of a seesaw the goat just landed on.
    pub seesaw: Option<Vec2>,
    /// The sheep just took off from a seesaw, or landed.
    pub launch: Option<Vec2>,
    pub landed: Option<Vec2>,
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
                    || def.bare.iter().any(|r| r.contains(p))
                    || def.ice.iter().any(|r| r.contains(p))
                    || def.swing_gates.iter().any(|g| g.opening.contains(p));
                if blocked {
                    continue;
                }
                let flower = def.flowers.iter().any(|c| c.contains(p));
                // A thorny seam always takes one bite, even where tall grass would grow.
                let thorny = !flower
                    && def.roses.iter().any(|rose| {
                        let bush = def.trees[rose.tree];
                        bush.pos.distance(p) < bush.r + rose.seam
                    });
                let kind = if flower {
                    CellKind::Flower
                } else if !thorny && def.tall.iter().any(|r| r.contains(p)) {
                    CellKind::Tall
                } else {
                    CellKind::Grass
                };
                let mut cell = Cell::new(p, kind);
                cell.thorny = thorny;
                // Flowerbeds stand clear of the snow.
                let sheltered = def.snowfall.is_some()
                    && def
                        .trees
                        .iter()
                        .any(|tree| tree.pos.distance(p) < FIR_SHELTER);
                cell.drift = kind != CellKind::Flower && def.snow.iter().any(|r| r.contains(p));
                cell.snow = cell.drift && !sheltered;
                cells.push(cell);
            }
        }
        let lawn = cells.iter().filter(|c| c.kind != CellKind::Flower).count();
        let cherries = cherry_spots(def, &cells);
        let mut garden = Self {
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
            // Seed spots are empty until a dandelion sows them.
            weeds: (def.weeds.iter())
                .map(|w| if w.seed { 0. } else { 1. })
                .collect(),
            cows: def.cows.iter().map(Cow::new).collect(),
            bales: def.bales.iter().map(|b| b.pos).collect(),
            pushes: 0,
            rings: 0,
            moos: 0,
            drained: false,
            gulls: (def.gulls.iter().enumerate())
                .filter(|(_, g)| g.taken)
                .map(|(i, g)| Flock {
                    spot: i,
                    flight: 0.,
                    from: g.spot.pos,
                })
                .collect(),
            lambs: (def.lambs.iter())
                .map(|&pos| Lamb {
                    pos,
                    facing: Vec2::Y,
                    stride: 0.,
                    nibble: 0.,
                    state: LambState::Waiting,
                    found: false,
                })
                .collect(),
            trail: Default::default(),
            spent: vec![false; def.weeds.len()],
            cherries,
            glee: 0.,
            tilts: vec![false; def.seesaws.len()],
            flight: None,
            gates_open: Vec::new(),
            pending_moo: None,
            slide: None,
            lane: None,
            time: 0.,
        };
        for i in 0..garden.bales.len() {
            garden.pack_snow(i);
        }
        // A waypoint where no cow fits (inside a hut, at the fence) is left out.
        for i in 0..garden.cows.len() {
            let round = &garden.cows[i].round;
            let fits: Vec<Vec2> = round
                .iter()
                .copied()
                .filter(|&p| garden.cow_fits(p))
                .collect();
            if !fits.is_empty() {
                garden.cows[i].round = fits;
            }
        }
        garden.gates_open = (0..def.swing_gates.len())
            .map(|i| garden.swing_gate_open(i))
            .collect();
        garden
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

    /// The standing plant closest to the goat within browsing reach.
    pub fn browse_target(&self) -> Option<usize> {
        let goat = &self.animals[Kind::Goat.index()];
        if goat.height() >= 0.25 {
            return None;
        }
        self.level()
            .weeds
            .iter()
            .zip(&self.weeds)
            .enumerate()
            .filter_map(|(i, (plant, &left))| {
                let distance_squared = plant.spot.pos.distance_squared(goat.pos);
                (left > 0. && distance_squared.sqrt() < plant.reach)
                    .then_some((i, distance_squared))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(i, _)| i)
    }

    /// Weeds eaten so far.
    pub fn cleared(&self) -> usize {
        self.weeds.iter().filter(|w| **w <= 0.).count()
    }

    pub fn weeds_cleared(&self) -> bool {
        self.weeds.iter().all(|w| *w <= 0.)
    }

    /// Weeds standing right now. Dandelions come and go.
    pub fn weeds_standing(&self) -> usize {
        self.weeds.iter().filter(|w| **w > 0.).count()
    }

    /// Lambs the sheep has not fetched yet.
    pub fn lambs_missing(&self) -> usize {
        self.lambs.iter().filter(|l| !l.found).count()
    }

    /// Inside a pen, where only lambs get.
    pub fn in_pen(&self, p: Vec2) -> bool {
        self.level().pens.iter().any(|pen| pen.area.contains(p))
    }

    /// Unmown lawn left in a pen of the level.
    pub fn pen_left(&self, pen: usize) -> usize {
        let area = self.level().pens[pen].area;
        let lawn = self.cells.iter().filter(|c| area.contains(c.pos));
        lawn.filter(|c| c.kind != CellKind::Flower && !c.cut() && !c.snow)
            .count()
    }

    pub fn percent(&self) -> usize {
        (self.cut * 100).checked_div(self.lawn).unwrap_or(100)
    }

    /// The lawn still to mow once most of it is done, so the last tufts can be pointed out.
    pub fn leftover(&self) -> Vec<Vec2> {
        self.leftover_cells().map(|c| c.pos).collect()
    }

    /// The last tufts the sheep could mow right now: not under snow, sitting gulls or a flooded
    /// koog, not on a thorny seam only the goat trims, and not in a pen its lambs are grazing.
    pub fn leftover_now(&self) -> Vec<Vec2> {
        (self.leftover_cells())
            .filter(|c| !c.snow && !c.thorny && !self.covered(c.pos) && !self.grazed_pen(c.pos))
            .map(|c| c.pos)
            .collect()
    }

    fn leftover_cells(&self) -> impl Iterator<Item = &Cell> {
        let shown = !self.finished && self.percent() >= LEFTOVER_PERCENT;
        let cells = if shown { &self.cells[..] } else { &[] };
        (cells.iter()).filter(|c| c.kind != CellKind::Flower && !c.cut())
    }

    /// Inside a pen that lambs are grazing right now: they mow it, the sheep can't.
    fn grazed_pen(&self, p: Vec2) -> bool {
        (self.level().pens.iter().enumerate()).any(|(i, pen)| {
            pen.area.contains(p) && (self.lambs.iter()).any(|l| l.state == LambState::Grazing(i))
        })
    }

    /// The job is done: the player may finish now or keep mowing for the clean star.
    pub fn goal_reached(&self) -> bool {
        self.weeds_cleared() && self.lambs_missing() == 0 && self.percent() >= self.level().goal
    }

    /// Ends the garden if the job is done. Returns whether it ended.
    pub fn finish(&mut self) -> bool {
        if self.finished || self.paused || !self.goal_reached() {
            return false;
        }
        // A sheep in the air comes down where it was flying to.
        if let Some(flight) = self.flight.take() {
            self.animals[0].pos = flight.to;
        }
        self.finished = true;
        self.lane = None;
        true
    }

    pub fn stars(&self) -> Stars {
        Stars {
            done: self.finished,
            // The clock shows whole seconds: 1:05.9 still reads 1:05.
            fast: self.time.floor() <= self.level().par,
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
            Kind::Goat => match self.goat_action() {
                GoatAction::Ring => self.ring_bell(),
                GoatAction::Open => self.drained = true,
                GoatAction::Push(i) => self.push_bale(i),
                GoatAction::Shake(t) => self.shake(t),
                GoatAction::Jump if self.animals[1].jump_left == 0. => {
                    self.animals[1].jump_left = JUMP_TIME;
                }
                GoatAction::Jump => {}
            },
        }
    }

    /// The bell when the goat stands at it, else a bale it stands at and looks at, else a jump.
    pub fn goat_action(&self) -> GoatAction {
        let goat = &self.animals[1];
        if goat.height() > 0.25 {
            return GoatAction::Jump;
        }
        let level = self.level();
        if level
            .bell
            .is_some_and(|b| b.distance(goat.pos) < BELL_REACH)
        {
            return GoatAction::Ring;
        }
        if !self.drained
            && level
                .sluice
                .is_some_and(|s| s.distance(goat.pos) < BELL_REACH)
        {
            return GoatAction::Open;
        }
        if let Some(tree) = self.shake_target() {
            return GoatAction::Shake(tree);
        }
        let near = (0..self.bales.len())
            .map(|i| (i, self.bales[i] - goat.pos))
            .filter(|(i, to)| {
                to.length() < level.bales[*i].r + BALE_MARGIN + PUSH_REACH
                    && goat.facing.dot(to.normalize_or_zero()) > 0.6
            })
            .min_by(|a, b| a.1.length().total_cmp(&b.1.length()));
        near.map_or(GoatAction::Jump, |(i, _)| GoatAction::Push(i))
    }

    /// The nearest cherry tree with cherries left that the goat stands at and looks at.
    fn shake_target(&self) -> Option<usize> {
        let level = self.level();
        let goat = &self.animals[1];
        (0..level.cherry_trees.len())
            .filter(|&t| {
                (self.cherries.iter()).any(|c| c.tree == t && c.state == CherryState::Hanging)
            })
            .filter_map(|t| {
                let trunk = level.trees[level.cherry_trees[t].tree];
                let to = trunk.pos - goat.pos;
                (to.length() < trunk.r + SHAKE_REACH
                    && goat.facing.dot(to.normalize_or_zero()) > 0.3)
                    .then_some((t, to.length()))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(t, _)| t)
    }

    /// Every cherry still on the tree falls. One that lands under a bale rolls away for good.
    fn shake(&mut self, tree: usize) {
        let level = self.level();
        for cherry in self.cherries.iter_mut().filter(|c| c.tree == tree) {
            if cherry.state != CherryState::Hanging {
                continue;
            }
            let under = (self.bales.iter().zip(&level.bales))
                .any(|(b, spot)| b.distance(cherry.pos) < spot.r + BALE_MARGIN);
            cherry.state = if under {
                CherryState::Gone
            } else {
                CherryState::Lying
            };
        }
    }

    /// Cherries the goat has shaken down and that are still in the grass.
    pub fn cherries_lying(&self) -> impl Iterator<Item = &Cherry> {
        (self.cherries.iter()).filter(|c| c.state == CherryState::Lying)
    }

    /// The sheep is trying to bite into a thorny seam: it is walking and an untrimmed thorny
    /// tuft is right at its mouth. It shakes its head.
    pub fn pricked(&self) -> Option<Vec2> {
        let sheep = &self.animals[0];
        if self.paused || self.finished || self.flight.is_some() || sheep.speed < 1. {
            return None;
        }
        let muzzle = sheep.pos + sheep.facing * MUZZLE;
        (self.cells.iter())
            .any(|c| c.thorny && !c.cut() && c.pos.distance_squared(muzzle) < BITE * BITE)
            .then_some(muzzle)
    }

    /// The animal stands on the ground: not in a jump, not flying over a hedge.
    pub(crate) fn grounded(&self, kind: Kind) -> bool {
        self.animals[kind.index()].height() < 0.25
            && !(kind == Kind::Sheep && self.flight.is_some())
    }

    pub fn plate_weighed(&self, plate: Circle) -> bool {
        [Kind::Sheep, Kind::Goat]
            .into_iter()
            .any(|kind| self.grounded(kind) && plate.contains(self.animals[kind.index()].pos))
            || self.bales.iter().any(|&pos| plate.contains(pos))
    }

    /// A gate stands open while an animal on the ground or a bale weighs down one of its plates,
    /// and while an animal stands in its opening, so it never shuts on one.
    pub fn swing_gate_open(&self, gate: usize) -> bool {
        let gate = &self.level().swing_gates[gate];
        gate.plates.iter().any(|&plate| self.plate_weighed(plate))
            || self
                .animals
                .iter()
                .any(|animal| gate.opening.contains(animal.pos))
    }

    /// Notes which gates opened or shut since the last look.
    pub fn note_gates(&mut self, harvest: &mut Harvest) {
        let gates = &self.level().swing_gates;
        if self.gates_open.len() != gates.len() {
            self.gates_open = vec![false; gates.len()];
        }
        for (i, gate) in gates.iter().enumerate() {
            let open = self.swing_gate_open(i);
            if open != self.gates_open[i] {
                self.gates_open[i] = open;
                harvest.creak = Some((gate.opening.pos, open));
            }
        }
    }

    /// Where a sheep on the far end of seesaw `s` lands when the goat jumps onto `end`: as far as
    /// the seesaw throws, or shorter where something is in the way. Never in the flowers.
    pub fn landing(&self, s: usize, end: Vec2) -> Option<Vec2> {
        let seesaw = self.level().seesaws[s];
        let dir = (end - seesaw.pivot).normalize_or_zero();
        let mut reach = seesaw.reach;
        while reach >= 0.7 {
            let q = end + dir * reach;
            let clear = (self.cells.iter()).all(|c| {
                c.kind != CellKind::Flower || c.cut() || c.pos.distance(q) >= LANDING_CLEAR
            });
            if clear
                && self.passable(Kind::Sheep, q)
                && self.blockers(Kind::Sheep, 0., q, true).is_empty()
            {
                return Some(q);
            }
            reach -= 0.2;
        }
        None
    }

    /// How high the flying sheep is above the ground.
    pub fn flight_height(&self) -> f32 {
        self.flight.map_or(0., |f| {
            (std::f32::consts::PI * (1. - f.left / FLIGHT)).sin() * FLIGHT_HEIGHT
        })
    }

    /// The goat came down from a jump. On an end of a seesaw it tips the plank, and a sheep
    /// standing on the other end flies over the hedge.
    fn land_on_seesaw(&mut self, harvest: &mut Harvest) {
        let level = self.level();
        let goat = self.animals[1].pos;
        let hit = (level.seesaws.iter().enumerate())
            .flat_map(|(s, w)| (w.ends().into_iter().enumerate()).map(move |(e, p)| (s, e, p)))
            .filter(|(_, _, p)| p.distance(goat) < SEESAW_SNAP)
            .min_by(|a, b| a.2.distance(goat).total_cmp(&b.2.distance(goat)));
        let Some((s, e, end)) = hit else {
            return;
        };
        if self.passable(Kind::Goat, end) {
            self.animals[1].pos = end;
        }
        // The plank clunks only when it tips, as the guest sees it.
        if self.tilts[s] != (e == 1) {
            harvest.seesaw = Some(end);
        }
        self.tilts[s] = e == 1;
        let seesaw = level.seesaws[s];
        let far = seesaw.ends()[1 - e];
        if self.flight.is_some()
            || self.slide.is_some()
            || self.animals[0].pos.distance(far) >= SEESAW_STAND
        {
            return;
        }
        if let Some(to) = self.landing(s, end) {
            let sheep = &mut self.animals[0];
            self.flight = Some(Flight {
                from: sheep.pos,
                to,
                left: FLIGHT,
            });
            self.lane = None;
            sheep.facing = (end - seesaw.pivot).normalize_or(sheep.facing);
            harvest.launch = Some(sheep.pos);
        }
    }

    /// The sheep flies on: nothing steers it and nothing stops it until it lands.
    fn fly(&mut self, dt: f32, harvest: &mut Harvest) {
        let Some(mut flight) = self.flight else {
            return;
        };
        let sheep = &mut self.animals[0];
        sheep.nibble = (sheep.nibble - dt).max(0.);
        sheep.speed = 0.;
        flight.left -= dt;
        if flight.left <= 0. {
            sheep.pos = flight.to;
            self.flight = None;
            harvest.landed = Some(flight.to);
        } else {
            sheep.pos = flight.from.lerp(flight.to, 1. - flight.left / FLIGHT);
            self.flight = Some(flight);
        }
    }

    /// The sheep eats the cherries at its mouth, and its luck runs down.
    fn eat_cherries(&mut self, dt: f32, harvest: &mut Harvest) {
        self.glee = (self.glee - dt).max(0.);
        if self.flight.is_some() {
            return;
        }
        let sheep = &self.animals[0];
        let muzzle = sheep.pos + sheep.facing * MUZZLE;
        for cherry in &mut self.cherries {
            if cherry.state == CherryState::Lying && cherry.pos.distance(muzzle) < CHERRY_EAT {
                cherry.state = CherryState::Gone;
                self.glee = (self.glee + GLEE_PER_CHERRY).min(GLEE_MAX);
                harvest.cherry = Some(cherry.pos);
            }
        }
    }

    /// The way a push sends a bale: along the axis from the goat to it.
    fn push_dir(&self, bale: usize) -> Vec2 {
        let to = self.bales[bale] - self.animals[1].pos;
        if to.x.abs() > to.y.abs() {
            Vec2::new(to.x.signum(), 0.)
        } else {
            Vec2::new(0., to.y.signum())
        }
    }

    /// Rolls a bale one cell away from the goat, if there is room behind it.
    fn push_bale(&mut self, i: usize) {
        let to = self.bales[i] + self.push_dir(i) * BALE_STEP;
        if self.bale_fits(i, to) {
            self.bales[i] = to;
            self.pushes += 1;
            self.pack_snow(i);
        }
    }

    /// A bale or snowball takes the snow under it along: nobody could scrape there.
    fn pack_snow(&mut self, i: usize) {
        let reach = self.level().bales[i].r + BALE_MARGIN + 0.15;
        let at = self.bales[i];
        for cell in &mut self.cells {
            if cell.pos.distance(at) < reach {
                cell.snow = false;
            }
        }
    }

    /// May bale `i` lie at `p`? Not in walls, fences, trees or the other bales, not on an
    /// animal or a cow, and inside the pasture.
    pub fn bale_fits(&self, i: usize, p: Vec2) -> bool {
        let level = self.level();
        let r = level.bales[i].r;
        p.abs().cmple(level.half - r).all()
            && !level.walls.iter().any(|w| w.body.grown(r).contains(p))
            && !level.blocks.iter().any(|b| b.grown(r).contains(p))
            && !level.trees.iter().any(|t| t.pos.distance(p) < t.r + r)
            && !(level.swing_gates.iter()).any(|g| g.opening.grown(r).contains(p))
            && (0..self.bales.len())
                .all(|j| j == i || self.bales[j].distance(p) >= r + level.bales[j].r)
            && self
                .animals
                .iter()
                .all(|a| a.pos.distance(p) >= r + BALE_MARGIN - 0.05)
            && self
                .cows
                .iter()
                .all(|c| c.stabled || c.pos.distance(p) >= r + COW_REACH - BALE_MARGIN)
    }

    /// Calls every cow home to the stall. A cow whose way there is blocked moos and stays
    /// until its way is clear (`herd`).
    fn ring_bell(&mut self) {
        self.rings += 1;
        let Some(stall) = self.level().stall else {
            return;
        };
        let mut left_behind = false;
        for i in 0..self.cows.len() {
            if self.cows[i].stabled || self.cows[i].homing {
                continue;
            }
            match self.cow_way(self.cows[i].pos, stall) {
                Some(way) => self.cows[i].head_home(way),
                None => {
                    self.pending_moo = Some(self.cows[i].pos);
                    self.cows[i].called = true;
                    left_behind = true;
                }
            }
        }
        if left_behind {
            self.moos += 1;
        }
    }

    /// A cow's way from `start` to `target`, in walking order, if it can get there.
    fn cow_way(&self, start: Vec2, target: Vec2) -> Option<Vec<Vec2>> {
        let route = self.route_by(start, target, &|p| self.cow_open(p));
        let arrives = route.first().is_some_and(|end| end.distance(target) < 0.5);
        arrives.then(|| route.into_iter().rev().collect())
    }

    /// Where a cow's way home may lead: room for its body between fences, trees and bales,
    /// and over a footbridge once its scrub is gone.
    fn cow_open(&self, p: Vec2) -> bool {
        const BODY: f32 = 0.6;
        let level = self.level();
        let walls_clear = level.walls.iter().enumerate().all(|(i, w)| {
            if !w.body.grown(BODY).contains(p) {
                return true;
            }
            w.gap.is_some_and(|gap| {
                // Onto the bridge from either bank, but not along its edges.
                let across = if w.body.half.x < w.body.half.y {
                    Vec2::X
                } else {
                    Vec2::Y
                };
                let reach = gap.half + across * BODY - (Vec2::ONE - across) * 0.2;
                self.gate_open(i) && (p - gap.pos).abs().cmple(reach).all()
            })
        });
        p.abs().cmple(level.half - BODY).all()
            && walls_clear
            && self.roof_distance(p) >= COW_NOSE + COW_HEAD_RADIUS
            && !level.blocks.iter().any(|b| b.grown(BODY).contains(p))
            && !level.trees.iter().any(|t| t.pos.distance(p) < t.r + BODY)
            && self
                .bales
                .iter()
                .zip(&level.bales)
                .all(|(b, spot)| b.distance(p) >= spot.r + BODY)
    }

    /// Lawn cells still under snow.
    pub fn snow_left(&self) -> usize {
        self.cells.iter().filter(|c| c.snow).count()
    }

    pub fn on_ice(&self, p: Vec2) -> bool {
        self.level().ice.iter().any(|r| r.contains(p))
    }

    /// The first flakes are falling: soon everything unmown is under snow again.
    pub fn snow_soon(&self) -> bool {
        self.level()
            .snowfall
            .is_some_and(|period| self.time.rem_euclid(period) >= period - SNOW_WARNING)
    }

    /// Seconds until the next snowfall covers the unmown drifts again.
    pub fn next_snowfall(&self) -> Option<f32> {
        (self.level().snowfall).map(|period| period - self.time.rem_euclid(period))
    }

    /// Where the goat walks it scrapes the snow away. At the end of every snowfall period the
    /// unmown lawn of the snow areas is covered again, except under the firs.
    fn snow(&mut self, dt: f32, harvest: &mut Harvest) {
        let level = self.level();
        if let Some(period) = level.snowfall
            && self.time.rem_euclid(period) < (self.time - dt).rem_euclid(period)
        {
            for cell in &mut self.cells {
                if cell.drift
                    && !cell.cut()
                    && level
                        .trees
                        .iter()
                        .all(|tree| tree.pos.distance(cell.pos) >= FIR_SHELTER)
                {
                    cell.snow = true;
                }
            }
            harvest.snowfall = true;
        }
        let goat = &self.animals[1];
        if goat.height() > 0.25 {
            return;
        }
        for cell in &mut self.cells {
            if cell.snow && cell.pos.distance_squared(goat.pos) < SCRAPE * SCRAPE {
                cell.snow = false;
                harvest.snow = Some(cell.pos);
            }
        }
    }

    /// The first seeds are drifting: soon every dandelion sows a new one.
    pub fn seeds_soon(&self) -> bool {
        let level = self.level();
        let dandelions = level.weeds.iter().zip(&self.weeds);
        level
            .seeding
            .is_some_and(|period| self.time.rem_euclid(period) >= period - SEED_WARNING)
            && (dandelions.clone()).any(|(w, left)| w.kind == WeedKind::Dandelion && *left > 0.)
            && (level.weeds.iter().zip(&self.spent)).any(|(w, spent)| w.seed && !spent)
    }

    /// At the end of every seeding period each standing dandelion sows the nearest free seed
    /// spot in its reach. A spot sprouts only once, so the meadow never overgrows for good.
    fn sow(&mut self, dt: f32, harvest: &mut Harvest) {
        let level = self.level();
        let Some(period) = level.seeding else {
            return;
        };
        if self.time.rem_euclid(period) >= (self.time - dt).rem_euclid(period) {
            return;
        }
        let standing: Vec<usize> = (0..self.weeds.len())
            .filter(|&i| level.weeds[i].kind == WeedKind::Dandelion && self.weeds[i] > 0.)
            .collect();
        for mother in standing {
            let from = level.weeds[mother].spot.pos;
            let far = |i: &usize| level.weeds[*i].spot.pos.distance_squared(from);
            let spot = (0..self.weeds.len())
                .filter(|&i| level.weeds[i].seed && !self.spent[i])
                .filter(|&i| {
                    let spot = level.weeds[i].spot;
                    // Nothing sprouts under an animal: the seed waits for the next flight.
                    spot.pos.distance(from) < SEED_REACH
                        && (self.animals.iter())
                            .all(|a| a.pos.distance(spot.pos) > spot.r + BODY_RADIUS)
                })
                .min_by(|a, b| far(a).total_cmp(&far(b)));
            if let Some(i) = spot {
                self.weeds[i] = 1.;
                self.spent[i] = true;
                harvest.sown = Some(level.weeds[i].spot.pos);
            }
        }
    }

    /// A shower is passing. When it stops, the lush hollows have grown.
    pub fn raining(&self) -> bool {
        self.level()
            .rain
            .is_some_and(|r| self.time.rem_euclid(r.period) >= r.period - r.shower)
    }

    /// When a shower ends, everything unmown in the lush hollows has shot up: it takes two
    /// bites again. What is mown stays mown.
    fn rain(&mut self, dt: f32, harvest: &mut Harvest) {
        let level = self.level();
        let Some(rain) = level.rain else {
            return;
        };
        if self.time.rem_euclid(rain.period) >= (self.time - dt).rem_euclid(rain.period) {
            return;
        }
        for cell in &mut self.cells {
            if cell.kind != CellKind::Flower
                && cell.bites == 1
                && level.lush.iter().any(|r| r.contains(cell.pos))
            {
                cell.bites = 2;
                harvest.grown = true;
            }
        }
    }

    /// Nothing solid stands between two points: no wall, hedge, tree, water or pen. Weeds
    /// don't count, a lamb is called across them.
    fn clear_between(&self, a: Vec2, b: Vec2) -> bool {
        let steps = (a.distance(b) / 0.15).ceil().max(1.) as usize;
        (0..=steps).all(|s| {
            let p = a.lerp(b, s as f32 / steps as f32);
            (self.blockers(Kind::Sheep, 0., p, false).iter())
                .all(|(id, _)| (2000..3000).contains(id))
        })
    }

    /// The point `back` metres behind the sheep on the way it came, and the way it went there.
    fn trail_point(&self, back: f32) -> (Vec2, Vec2) {
        let sheep = &self.animals[0];
        let (mut from, mut left, mut dir) = (sheep.pos, back, sheep.facing);
        for &p in &self.trail {
            let leg = from.distance(p);
            if leg > 1e-4 {
                dir = (from - p) / leg;
            }
            if leg >= left {
                return (from.lerp(p, left / leg.max(1e-4)), dir);
            }
            left -= leg;
            from = p;
        }
        // The trail is shorter than that: carry on straight.
        (from - dir * left, dir)
    }

    /// Waiting lambs join the sheep when it comes close and run beside it along its trail. At
    /// a creep the whole flock goes grazing in the pen, and waits there once the pen is mown.
    fn lead_lambs(&mut self, dt: f32, harvest: &mut Harvest) {
        if self.lambs.is_empty() {
            return;
        }
        let level = self.level();
        let sheep = self.animals[0].clone();
        if (self.trail.front()).is_none_or(|p| p.distance(sheep.pos) >= TRAIL_STEP) {
            self.trail.push_front(sheep.pos);
            self.trail.truncate(TRAIL_POINTS);
        }
        let following = |l: &Lamb| matches!(l.state, LambState::Following(_));
        let mut flock = self.lambs.iter().filter(|l| following(l)).count();
        for i in 0..self.lambs.len() {
            let lamb = &self.lambs[i];
            if lamb.state == LambState::Waiting
                && lamb.pos.distance(sheep.pos) < LAMB_CALL
                && self.clear_between(sheep.pos, lamb.pos)
            {
                harvest.lamb = Some(lamb.pos);
                self.lambs[i].state = LambState::Following(flock);
                self.lambs[i].found = true;
                flock += 1;
            }
        }
        // The sheep at a creep sends the whole flock into the pen.
        let pen = (0..level.pens.len()).find(|&p| {
            level.pens[p].creep.distance(sheep.pos) < CREEP_REACH && self.pen_left(p) > 0
        });
        if let (Some(pen), true) = (pen, flock > 0) {
            for lamb in self.lambs.iter_mut().filter(|l| following(l)) {
                lamb.state = LambState::Grazing(pen);
            }
            harvest.lamb = Some(level.pens[pen].creep);
        }
        let mut claimed: Vec<usize> = Vec::new();
        for i in 0..self.lambs.len() {
            let mut lamb = self.lambs[i].clone();
            lamb.nibble = (lamb.nibble - dt).max(0.);
            let mut heading = None;
            let (target, speed) = match lamb.state {
                LambState::Waiting => (lamb.pos, 0.),
                LambState::Following(rank) => {
                    let (back, side) = flock_slot(rank);
                    let (at, dir) = self.trail_point(back);
                    heading = Some(dir);
                    // Where there is no room beside the sheep, the lamb falls in behind it.
                    let across = Vec2::new(dir.y, -dir.x) * side;
                    let spot = [1., 0.6, 0.25, 0.]
                        .into_iter()
                        .map(|share| at + across * share)
                        .find(|&p| self.passable(Kind::Sheep, p))
                        .unwrap_or(sheep.pos);
                    (spot, LAMB_SPEED)
                }
                LambState::Grazing(pen) => {
                    let area = level.pens[pen].area;
                    let far = |c: &usize| self.cells[*c].pos.distance_squared(lamb.pos);
                    let tuft = (0..self.cells.len())
                        .filter(|&c| {
                            let cell = &self.cells[c];
                            cell.kind != CellKind::Flower
                                && !cell.cut()
                                && !cell.snow
                                && area.contains(cell.pos)
                                && !claimed.contains(&c)
                        })
                        .min_by(|a, b| far(a).total_cmp(&far(b)));
                    match tuft {
                        Some(c) => {
                            claimed.push(c);
                            (self.cells[c].pos, LAMB_GRAZE_SPEED)
                        }
                        // The others are at the last tufts.
                        None if self.pen_left(pen) > 0 => (lamb.pos, 0.),
                        None => {
                            // Done: out to the creep, to wait for the sheep.
                            let creep = level.pens[pen].creep;
                            if lamb.pos.distance(creep) < 0.15 {
                                lamb.state = LambState::Waiting;
                            }
                            (creep, LAMB_GRAZE_SPEED * 1.5)
                        }
                    }
                }
            };
            let to = target - lamb.pos;
            let step = to.clamp_length_max(speed * dt);
            if step.length_squared() > 1e-8 {
                lamb.pos += step;
                lamb.stride += step.length() * 9.;
                // Catching up it looks where it runs, in its place it looks ahead like the sheep.
                lamb.facing = match heading {
                    Some(dir) if to.length() < 0.3 => dir,
                    _ => to.normalize(),
                };
            }
            self.lambs[i] = lamb;
        }
    }

    /// High water: the creeks are full. It comes at the end of every tide period. Once the
    /// garden is finished the water runs off, so the crew gets to the picnic.
    pub fn high_tide(&self) -> bool {
        !self.finished
            && self
                .level()
                .tide
                .is_some_and(|tide| self.time.rem_euclid(tide.period) >= tide.period - tide.high)
    }

    /// Grass the sheep and lambs can't get at: under sitting gulls or a flooded koog.
    pub fn covered(&self, p: Vec2) -> bool {
        under_cover(self.level(), &self.gulls, self.drained, p)
    }

    /// Flock `i` sits on lawn the sheep still has to mow.
    pub fn flock_on_grass(&self, i: usize) -> bool {
        self.gulls[i].flight <= 0. && self.bound_for_grass(i)
    }

    /// Flock `i` sits on, or is flying to, lawn the sheep still has to mow: in the air
    /// `spot` is already where it lands.
    fn bound_for_grass(&self, i: usize) -> bool {
        let spot = self.level().gulls[self.gulls[i].spot].spot;
        (self.cells.iter())
            .any(|c| c.bites > 0 && c.kind != CellKind::Flower && !c.thorny && spot.contains(c.pos))
    }

    /// Some flock sits on lawn the sheep still has to mow: a job for the goat.
    pub fn gulls_on_grass(&self) -> bool {
        (0..self.gulls.len()).any(|i| self.flock_on_grass(i))
    }

    /// Some flock sits on or flies to lawn the sheep still has to mow. For the tips, so a
    /// flock in the air does not tell the goat it is done.
    pub fn gulls_bound_for_grass(&self) -> bool {
        (0..self.gulls.len()).any(|i| self.bound_for_grass(i))
    }

    /// Gulls fly; a flock the goat comes close to takes off for the free spot farthest from it
    /// that the sheep isn't standing on.
    fn shoo_gulls(&mut self, dt: f32, harvest: &mut Harvest) {
        let goat = self.animals[1].pos;
        let sheep = self.animals[0].pos;
        let spots = &self.level().gulls;
        for i in 0..self.gulls.len() {
            let flock = &mut self.gulls[i];
            flock.flight = (flock.flight - dt).max(0.);
            let here = spots[flock.spot].spot;
            if flock.flight > 0. || goat.distance(here.pos) > here.r + GULL_FRIGHT {
                continue;
            }
            let taken: Vec<usize> = self.gulls.iter().map(|f| f.spot).collect();
            let far = |j: &usize| spots[*j].spot.pos.distance(goat);
            let farther = |a: &usize, b: &usize| far(a).total_cmp(&far(b));
            let free = || (0..spots.len()).filter(|j| !taken.contains(j));
            let clear = |j: &usize| {
                let spot = spots[*j].spot;
                spot.pos.distance(sheep) > spot.r + BODY_RADIUS
            };
            // Only when the sheep stands on every free spot do they land on it after all.
            let next = (free().filter(clear).max_by(farther)).or_else(|| free().max_by(farther));
            if let Some(next) = next {
                let to = spots[next].spot.pos;
                self.gulls[i] = Flock {
                    spot: next,
                    flight: (here.pos.distance(to) / GULL_SPEED).max(GULL_FLIGHT),
                    from: here.pos,
                };
                harvest.gulls = Some(here.pos);
            }
        }
    }

    /// Whether the föhn is about to blow or blowing, from the time like the sprinklers.
    pub fn gust(&self) -> Gust {
        let Some(wind) = self.level().wind else {
            return Gust::Calm;
        };
        let t = self.time.rem_euclid(wind.period);
        if t >= wind.period - wind.gust {
            Gust::Blowing
        } else if t >= wind.period - wind.gust - GUST_WARNING {
            Gust::Soon
        } else {
            Gust::Calm
        }
    }

    /// Is `p` in the lee of a rock, a hut or a wall, so the wind along `dir` doesn't reach it?
    pub fn sheltered(&self, p: Vec2, dir: Vec2) -> bool {
        let level = self.level();
        (1..=10).any(|s| {
            let q = p - dir * (s as f32 * LEE / 10.);
            level.blocks.iter().any(|b| b.contains(q))
                || level.trees.iter().any(|t| t.contains(q))
                || level.walls.iter().any(|w| !w.water && w.body.contains(q))
        })
    }

    /// Gusts drive the animals that are on the move (walking, holding a lane, sliding, jumping
    /// or flying, as `steered` says) downwind unless they are in the lee. An animal standing
    /// still braces itself and stays put. A held lane breaks.
    fn blow(&mut self, dt: f32, steered: [bool; 2]) {
        let Some(wind) = self.level().wind else {
            return;
        };
        if self.gust() != Gust::Blowing {
            return;
        }
        let half = self.level().half;
        for kind in [Kind::Sheep, Kind::Goat] {
            let a = &self.animals[kind.index()];
            if !steered[kind.index()] || self.sheltered(a.pos, wind.dir) {
                continue;
            }
            let grip = if kind == Kind::Goat { GOAT_GRIP } else { 1. };
            let delta = wind.dir * wind.strength * grip * dt;
            let (mut pos, height) = (a.pos, a.height());
            for shift in [Vec2::new(delta.x, 0.), Vec2::new(0., delta.y)] {
                let to = (pos + shift).clamp(-half, half);
                if self.can_move(kind, height, pos, to, a.facing) {
                    pos = to;
                }
            }
            if kind == Kind::Sheep && pos != a.pos {
                self.lane = None;
            }
            self.animals[kind.index()].pos = pos;
        }
    }

    fn gate_open(&self, wall: usize) -> bool {
        let Some(gap) = self.level().walls[wall].gap else {
            return true;
        };
        let weeds = self.level().weeds.iter().zip(&self.weeds);
        weeds
            .filter(|(w, _)| !w.kind.stops_sheep() && gap.contains(w.spot.pos))
            .all(|(_, left)| *left <= 0.)
    }

    /// Everything that stops `kind` at `p`, as (obstacle id, how deep `p` is inside it).
    /// Cows and running sprinklers count only with `live`, since they move on or stop again.
    fn blockers(&self, kind: Kind, height: f32, p: Vec2, live: bool) -> Vec<(usize, f32)> {
        let level = self.level();
        let mut found = Vec::new();
        let flood = self.high_tide();
        for (i, wall) in level.walls.iter().enumerate() {
            // A creek is dry mud at low tide.
            if !wall.body.contains(p) || (wall.tidal && !flood) {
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
                if weed.kind.stops_sheep() && *left > 0. && weed.spot.contains(p) {
                    found.push((2000 + i, weed.spot.depth(p)));
                }
            }
            for (i, s) in level.sprinklers.iter().enumerate() {
                if live && self.spray(i) == Spray::On && s.spot.contains(p) {
                    found.push((3000 + i, s.spot.depth(p)));
                }
            }
            // Sitting gulls keep the sheep off their spot; they fly off soon enough.
            for (i, flock) in self.gulls.iter().enumerate() {
                let spot = level.gulls[flock.spot].spot;
                if live && flock.flight <= 0. && spot.contains(p) {
                    found.push((7000 + i, spot.depth(p)));
                }
            }
        }
        if !self.drained {
            for (i, koog) in level.koogs.iter().enumerate() {
                if koog.contains(p) {
                    found.push((6000 + i, koog.depth(p)));
                }
            }
        }
        if live {
            for (i, cow) in self.cows.iter().enumerate().filter(|(_, c)| !c.stabled) {
                let depth = COW_REACH - cow.pos.distance(p);
                if depth > 0. {
                    found.push((4000 + i, depth));
                }
            }
        }
        for (i, (bale, spot)) in self.bales.iter().zip(&level.bales).enumerate() {
            let depth = spot.r + BALE_MARGIN - bale.distance(p);
            if depth > 0. {
                found.push((5000 + i, depth));
            }
        }
        // A pen is fenced all round. Only lambs get in, and nothing stops those anyway.
        for (i, pen) in level.pens.iter().enumerate() {
            if pen.area.contains(p) {
                found.push((8000 + i, pen.area.depth(p)));
            }
        }
        // A closed gate stops both animals, jumping or not. Routes pass it: by the time the
        // animal gets there, someone may stand on the plate.
        if live {
            for (i, gate) in level.swing_gates.iter().enumerate() {
                if gate.opening.contains(p) && !self.swing_gate_open(i) {
                    found.push((GATE_IDS + i, gate.opening.depth(p)));
                }
            }
        }
        found
    }

    /// Signed distance to the nearest roof, with round clearance around its outside corners.
    fn roof_distance(&self, p: Vec2) -> f32 {
        self.level()
            .roofs
            .iter()
            .map(|roof| {
                let d = (p - roof.pos).abs() - roof.half;
                d.max(Vec2::ZERO).length() + d.max_element().min(0.)
            })
            .fold(f32::INFINITY, f32::min)
    }

    fn animal_roof_clearance(&self, p: Vec2, facing: Vec2) -> f32 {
        (self.roof_distance(p) - BODY_RADIUS)
            .min(self.roof_distance(p + facing * HEAD_OFFSET) - HEAD_RADIUS)
            .min(self.roof_distance(p - facing * 0.34) - HEAD_RADIUS)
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
            && self.roof_distance(p) >= BODY_RADIUS
            // Routes keep the sheep clear of the ice, where it can't steer.
            && !(kind == Kind::Sheep
                && (self.level().ice.iter()).any(|r| r.grown(ICE_MARGIN).contains(p)))
            && self.blockers(kind, height, p, false).is_empty()
    }

    /// Would the goat walking from `pos` along `dir` run into something it has to jump?
    pub fn jump_ahead(&self, pos: Vec2, dir: Vec2) -> bool {
        let ahead = pos + dir.normalize_or_zero() * 0.4;
        !self.passable(Kind::Goat, ahead) && self.open(Kind::Goat, ahead, true)
    }

    /// Nothing may move deeper into what blocks it. An animal that ends up inside anyway (a goat
    /// landing on a wall, a sheep caught by a sprinkler) can always walk back out.
    fn can_move(&self, kind: Kind, height: f32, from: Vec2, to: Vec2, facing: Vec2) -> bool {
        let clearance = self.animal_roof_clearance(to, facing);
        if clearance < 0. && clearance <= self.animal_roof_clearance(from, facing) {
            return false;
        }
        let before = self.blockers(kind, height, from, true);
        // A gate always lets an animal out of its room.
        let gates = &self.level().swing_gates;
        let latched = |id: usize| {
            (GATE_IDS..GATE_IDS + gates.len()).contains(&id)
                && (to - from).dot(gates[id - GATE_IDS].out) > 1e-4
        };
        self.blockers(kind, height, to, true)
            .iter()
            .filter(|(id, _)| !latched(*id))
            .all(|(id, depth)| before.iter().any(|(was, deep)| was == id && depth < deep))
    }

    /// Breadth-first search over a coarse grid of walkable points, starting next to `start`.
    /// Returns the start point and the predecessor of every point it reached.
    fn grid(&self) -> Grid {
        Grid::of(self.level().half)
    }

    #[cfg(test)]
    fn flood(&self, kind: Kind, start: Vec2, leaps: bool) -> (usize, Vec<usize>) {
        self.flood_by(start, &|p| self.open(kind, p, leaps))
    }

    fn flood_by(&self, start: Vec2, open: &dyn Fn(Vec2) -> bool) -> (usize, Vec<usize>) {
        let grid = self.grid();
        // Fences thinner than a step could slip between two route points: check the step too.
        let fences: Vec<Rect> = (self.level().blocks.iter())
            .filter(|r| r.half.min_element() < STEP)
            .copied()
            .collect();
        let crosses_fence = |a: Vec2, b: Vec2| {
            fences
                .iter()
                .any(|r| [0.25, 0.5, 0.75].iter().any(|t| r.contains(a.lerp(b, *t))))
        };
        let source = (0..grid.len())
            .filter(|&id| open(grid.point(id)))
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
                if previous[next] == usize::MAX
                    && open(grid.point(next))
                    && !crosses_fence(grid.point(id), grid.point(next))
                {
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

    /// The route a click or a held pointer gives. The sheep walks round the unmown flowers,
    /// never closer than it already stands, when that still gets it (almost) where it was sent;
    /// the last step to a target at a bed's edge is the player's. Otherwise, and for the goat,
    /// it is the plain route.
    pub fn walk_route(&self, kind: Kind, target: Vec2) -> Vec<Vec2> {
        let flowers: Vec<Vec2> = (self.cells.iter())
            .filter(|c| c.kind == CellKind::Flower && !c.cut())
            .map(|c| c.pos)
            .collect();
        if kind != Kind::Sheep || flowers.is_empty() {
            return self.route_to(kind, target);
        }
        let clearance = |p: Vec2| {
            (flowers.iter())
                .map(|f| f.distance_squared(p))
                .fold(f32::INFINITY, f32::min)
                .sqrt()
        };
        let berth = FLOWER_BERTH.min(clearance(self.animals[0].pos) - 0.05);
        if berth <= 0. {
            return self.route_to(kind, target);
        }
        let mut safe = self.route_with(kind, target, false, &|p| clearance(p) >= berth);
        // The last step to the target must be one the plain route allows: a click onto the ice
        // or behind a hedge gets the plain route, which stops short of it.
        let walkable = |end: Vec2| {
            let steps = (end.distance(target) / 0.10).ceil().max(1.0) as usize;
            (1..=steps).all(|s| self.open(kind, end.lerp(target, s as f32 / steps as f32), false))
        };
        // Routes are kept last point first.
        match safe.first() {
            Some(&end) if end == target => safe,
            Some(&end) if end.distance(target) <= BERTH_SLACK && walkable(end) => {
                safe.insert(0, target);
                safe
            }
            _ => self.route_to(kind, target),
        }
    }

    /// A route for the goat that jumps the walls and narrow streams it can on the way. Whoever
    /// follows it has to jump there, see `jump_ahead`.
    pub fn leaping_route(&self, target: Vec2) -> Vec<Vec2> {
        self.route(Kind::Goat, target, true)
    }

    /// A route around the gates that are shut right now (the goat leaping as it can), for an
    /// animal that must not get stuck on its way, like one walking to a plate.
    pub fn route_now(&self, kind: Kind, target: Vec2) -> Vec<Vec2> {
        let gates = &self.level().swing_gates;
        let start = self.animals[kind.index()].pos;
        let shut = |p: Vec2| {
            (gates.iter().enumerate())
                .any(|(i, g)| g.opening.grown(0.2).contains(p) && !self.swing_gate_open(i))
        };
        self.route_by(start, target, &|p| {
            self.open(kind, p, kind == Kind::Goat) && !shut(p)
        })
    }

    /// Which lawn cells the sheep could mow walking from `from`, through any gate (someone can
    /// hold it), but not over the hedges a seesaw crosses.
    pub fn sheep_mows_from(&self, from: Vec2) -> Vec<bool> {
        let (_, previous) = self.flood_by(from, &|p| self.passable(Kind::Sheep, p));
        let grid = self.grid();
        let reach = MUZZLE + BITE - 0.05;
        let span = (reach / STEP).ceil() as isize;
        (self.cells.iter())
            .map(|cell| {
                let x = (cell.pos.x / STEP).round() as isize + (grid.cols / 2) as isize;
                let z = (cell.pos.y / STEP).round() as isize + (grid.rows / 2) as isize;
                (-span..=span).any(|dz| {
                    (-span..=span).any(|dx| {
                        let (x, z) = (x + dx, z + dz);
                        if !(0..grid.cols as isize).contains(&x)
                            || !(0..grid.rows as isize).contains(&z)
                        {
                            return false;
                        }
                        let id = z as usize * grid.cols + x as usize;
                        previous[id] != usize::MAX && grid.point(id).distance(cell.pos) < reach
                    })
                })
            })
            .collect()
    }

    fn route(&self, kind: Kind, target: Vec2, leaps: bool) -> Vec<Vec2> {
        self.route_with(kind, target, leaps, &|_| true)
    }

    /// Like `route`, over points where `extra` holds too.
    fn route_with(
        &self,
        kind: Kind,
        target: Vec2,
        leaps: bool,
        extra: &dyn Fn(Vec2) -> bool,
    ) -> Vec<Vec2> {
        let start = self.animals[kind.index()].pos;
        // The cow at the trough has no next waypoint. Steer around its body on the way to grass.
        let resting: Vec<Vec2> = self
            .cows
            .iter()
            .filter(|c| c.round.len() == 1 && c.scared <= 0. && !c.homing && !c.stabled)
            .map(|c| c.pos)
            .collect();
        self.route_by(start, target, &|p| {
            resting
                .iter()
                .all(|cow| cow.distance_squared(p) >= (COW_REACH + 0.06).powi(2))
                && extra(p)
                && self.open(kind, p, leaps)
        })
    }

    /// A route from `start` towards `target` over points where `open` holds, last point first.
    /// It ends as close to `target` as it gets.
    fn route_by(&self, start: Vec2, target: Vec2, open: &dyn Fn(Vec2) -> bool) -> Vec<Vec2> {
        let clear_line = |from: Vec2, to: Vec2| {
            let steps = (from.distance(to) / 0.10).ceil().max(1.0) as usize;
            (1..=steps).all(|s| open(from.lerp(to, s as f32 / steps as f32)))
        };
        if clear_line(start, target) {
            return vec![target];
        }
        let (source, previous) = self.flood_by(start, open);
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
        let mut speed = if kind == Kind::Goat { 4.65 } else { 4.05 };
        // On ice the sheep keeps sliding the way it stepped on, whatever it is told.
        let sliding = kind == Kind::Sheep && self.on_ice(a.pos);
        let mut dir = dir;
        if sliding {
            if self.slide.is_none() && dir.length_squared() > 0.01 {
                self.slide = Some(dir.normalize());
            }
            dir = self.slide.unwrap_or(Vec2::ZERO);
            speed = SLIDE_SPEED;
        } else if kind == Kind::Sheep {
            self.slide = None;
        }
        a.jump_left = (a.jump_left - dt).max(0.);
        a.nibble = (a.nibble - dt).max(0.);
        let start = a.pos;
        let delta = dir.clamp_length_max(1.) * speed * dt;
        let facing = if dir.length_squared() > 0.01 {
            dir.normalize()
        } else {
            a.facing
        };
        for shift in [Vec2::new(delta.x, 0.), Vec2::new(0., delta.y)] {
            // A centimetre inside the fence: on the fence line itself a wall that ends flush
            // with it would not block, and the animal would slip round its end.
            let half = self.level().half - FENCE_INSET;
            let p = (a.pos + shift).clamp(-half, half);
            if self.can_move(kind, a.height(), a.pos, p, facing) {
                a.pos = p;
            }
        }
        let distance = a.pos.distance(start);
        a.speed = distance / dt;
        a.stride += distance * 6.;
        if self.animal_roof_clearance(a.pos, facing) >= 0. {
            a.facing = facing;
        }
        if kind == Kind::Sheep && self.lane.is_some() && distance < delta.length() * 0.45 {
            self.lane = None;
        }
        // Bumped into something on the ice: it stands and can push off another way.
        if sliding && distance < delta.length() * 0.5 {
            self.slide = None;
        }
        self.animals[kind.index()] = a;
    }

    /// Is there room for a cow at `p`, whichever way it looks?
    fn cow_fits(&self, p: Vec2) -> bool {
        let inside = self.level().half - COW_FENCE;
        let around = [Vec2::ZERO, Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y];
        p.abs().cmple(inside).all()
            && around.iter().all(|d| {
                self.blockers(Kind::Goat, 0., p + *d * COW_NOSE, false)
                    .is_empty()
            })
    }

    fn cow_clears_roof(&self, p: Vec2, facing: Vec2) -> bool {
        self.roof_distance(p) >= COW_BODY_RADIUS
            && self.roof_distance(p + facing * COW_NOSE) >= COW_HEAD_RADIUS
    }

    /// May cow `i` stand at `p`, looking along `dir`? Walls, trees, blocks and the fence stop
    /// it, and it keeps its distance from the other cows.
    fn cow_room(&self, i: usize, from: Vec2, p: Vec2, dir: Vec2) -> bool {
        let inside = self.level().half - COW_FENCE;
        // A cow on its way home follows a way checked for its body; it only minds its middle.
        let nose = if self.cows[i].homing {
            p
        } else {
            p + dir * COW_NOSE
        };
        p.abs().cmple(inside).all()
            && self.cow_clears_roof(p, dir)
            && self.cow_clears_roof(p, self.cows[i].facing)
            && [p, nose]
                .iter()
                .all(|&q| self.blockers(Kind::Goat, 0., q, false).is_empty())
            && self.cows.iter().enumerate().all(|(j, c)| {
                j == i
                    || c.stabled
                    || c.pos.distance(p) >= COW_SPACE
                    || c.pos.distance(p) > c.pos.distance(from)
            })
    }

    /// Moves the animals out of the way of cow `i` stepping to `p`. Returns false if one of them
    /// has nowhere to go; then the cow waits.
    fn make_room(&mut self, i: usize, p: Vec2, dir: Vec2, dt: f32) -> bool {
        for kind in [Kind::Sheep, Kind::Goat] {
            let at = self.animals[kind.index()].pos;
            let offset = at - p;
            if offset.length() >= COW_REACH {
                continue;
            }
            // Out to the cow's side, and a little further aside each step.
            let mut side = Vec2::new(-dir.y, dir.x);
            if offset.dot(side) < 0. {
                side = -side;
            }
            let to = p + offset.normalize_or(side) * COW_REACH + side * COW_NUDGE * dt;
            let others = self.cows.iter().enumerate();
            let others = others.filter(|(j, c)| *j != i && !c.stabled);
            let clear = self.passable(kind, to)
                && self.animal_roof_clearance(to, self.animals[kind.index()].facing) >= 0.
                && others
                    .map(|(_, c)| c.pos)
                    .all(|c| c.distance(to) >= COW_REACH - 0.01);
            if !clear {
                return false;
            }
            self.animals[kind.index()].pos = to;
        }
        true
    }

    /// Is an unharmed flower close enough to `p` for a cow standing there to trample it?
    fn near_flowers(&self, p: Vec2) -> bool {
        (self.cells.iter()).any(|c| {
            c.kind == CellKind::Flower && !c.cut() && c.pos.distance_squared(p) < TRAMPLE * TRAMPLE
        })
    }

    /// Cows walk their rounds, trot away from a goat that comes close, push the animals aside
    /// and trample the flowers they walk over. A startled cow shies away from the flowerbeds.
    /// A cow that heard the bell while its way was blocked sets off as soon as the way is clear.
    fn herd(&mut self, dt: f32, harvest: &mut Harvest) {
        let goat = self.animals[1].pos;
        if let Some(pos) = self.pending_moo.take() {
            harvest.moo = Some(pos);
        }
        // The way home of a called cow is looked for about once a second.
        let look = (self.time - dt).floor() != self.time.floor();
        for i in 0..self.cows.len() {
            let mut cow = self.cows[i].clone();
            if cow.stabled {
                continue;
            }
            if cow.called
                && !cow.homing
                && look
                && let Some(stall) = self.level().stall
                && let Some(way) = self.cow_way(cow.pos, stall)
            {
                cow.head_home(way);
            }
            // A cow on its way home doesn't mind the goat any more.
            if !cow.homing && cow.pos.distance(goat) < SCARE_DISTANCE {
                if cow.scared <= 0. {
                    harvest.moo = Some(cow.pos);
                }
                cow.scared = SCARE_SECONDS;
            }
            let trotting = cow.scared > 0.;
            let (dir, speed) = if trotting {
                cow.scared = (cow.scared - dt).max(0.);
                cow.graze = 0.;
                ((cow.pos - goat).normalize_or(cow.facing), COW_TROT)
            } else if cow.graze > 0. {
                cow.graze = (cow.graze - dt).max(0.);
                (Vec2::ZERO, 0.)
            } else {
                let target = cow.round[cow.next];
                let last = cow.next + 1 == cow.round.len();
                if cow.homing && last && cow.pos.distance(target) < STALL_REACH {
                    cow.stabled = true;
                    (Vec2::ZERO, 0.)
                } else if cow.pos.distance(target) < 0.15 {
                    if cow.homing {
                        cow.next += 1;
                    } else if cow.round.len() > 1 {
                        cow.next = (cow.next + 1) % cow.round.len();
                        cow.graze = GRAZE_SECONDS;
                    }
                    (Vec2::ZERO, 0.)
                } else {
                    ((target - cow.pos).normalize(), COW_WALK)
                }
            };
            let start = cow.pos;
            let delta = dir * speed * dt;
            for shift in [Vec2::new(delta.x, 0.), Vec2::new(0., delta.y)] {
                let to = cow.pos + shift;
                // Trotting off, it slides along the edge of a bed or stops short of it.
                if shift != Vec2::ZERO
                    && !(trotting && self.near_flowers(to))
                    && self.cow_room(i, cow.pos, to, dir)
                    && self.make_room(i, to, dir, dt)
                {
                    cow.pos = to;
                }
            }
            let moved = cow.pos.distance(start);
            cow.speed = moved / dt;
            if dir != Vec2::ZERO {
                let facing = cow
                    .facing
                    .lerp(dir, 1. - (-dt * 4.).exp())
                    .normalize_or(dir);
                if self.cow_clears_roof(cow.pos, facing) {
                    cow.facing = facing;
                }
            }
            if cow.scared <= 0. && dir != Vec2::ZERO && moved < speed * dt * 0.2 {
                cow.stuck += dt;
                if cow.stuck > COW_PATIENCE {
                    if !cow.homing {
                        cow.next = (cow.next + 1) % cow.round.len();
                        cow.graze = GRAZE_SECONDS;
                    } else if let Some(stall) = self.level().stall {
                        // Close to the door it squeezes in, otherwise it looks for a new way.
                        if cow.pos.distance(stall) < STALL_REACH * 2. {
                            cow.stabled = true;
                        } else if let Some(way) = self.cow_way(cow.pos, stall) {
                            (cow.round, cow.next) = (way, 0);
                        }
                    }
                    cow.stuck = 0.;
                }
            } else {
                cow.stuck = 0.;
            }
            for (index, cell) in self.cells.iter_mut().enumerate() {
                if cell.kind == CellKind::Flower
                    && !cell.cut()
                    && cell.pos.distance_squared(cow.pos) < TRAMPLE * TRAMPLE
                {
                    cell.bites = 0;
                    self.flowers_eaten += 1;
                    harvest.flower = Some(index);
                }
            }
            self.cows[i] = cow;
        }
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
        // Whether each animal is on the move this step; one that stands braces against the föhn.
        let mut sheep_steered = self.flight.is_some();
        if self.flight.is_some() {
            self.fly(dt, &mut harvest);
        } else {
            let mut sheep_dir = self.lane.unwrap_or(sheep_input);
            if let Some(away) = self.flee(self.animals[0].pos) {
                sheep_dir = away;
                self.lane = None;
            }
            self.walk(Kind::Sheep, sheep_dir, dt);
            sheep_steered = sheep_dir != Vec2::ZERO || self.slide.is_some();
        }
        let jumping = self.animals[1].jump_left > 0.;
        self.walk(Kind::Goat, goat_input, dt);
        if jumping && self.animals[1].jump_left == 0. {
            self.land_on_seesaw(&mut harvest);
        }
        self.blow(dt, [sheep_steered, goat_input != Vec2::ZERO || jumping]);
        self.shoo_gulls(dt, &mut harvest);
        self.herd(dt, &mut harvest);
        self.snow(dt, &mut harvest);
        self.sow(dt, &mut harvest);
        self.rain(dt, &mut harvest);
        self.lead_lambs(dt, &mut harvest);
        self.eat_cherries(dt, &mut harvest);

        // Every mouth on the pasture: the sheep's (not while it flies), those of the lambs that
        // are with it or in a pen, and in a rose garden the goat's. A mouth is where it bites,
        // how far around, which way it looks and whose it is.
        let mut mouths = Vec::new();
        if self.flight.is_none() {
            let sheep = &self.animals[0];
            let reach = if self.glee > 0. { GLEE_BITE } else { BITE };
            let mouth = sheep.pos + sheep.facing * MUZZLE;
            mouths.push((mouth, reach, sheep.facing, Mouth::Sheep));
        }
        for (i, lamb) in self.lambs.iter().enumerate() {
            if lamb.state != LambState::Waiting {
                let mouth = lamb.pos + lamb.facing * LAMB_MUZZLE;
                mouths.push((mouth, LAMB_BITE, lamb.facing, Mouth::Lamb(i)));
            }
        }
        if !self.level().roses.is_empty() && self.grounded(Kind::Goat) {
            let goat = &self.animals[1];
            let mouth = goat.pos + goat.facing * GOAT_MUZZLE;
            mouths.push((mouth, GOAT_BITE, goat.facing, Mouth::Goat));
        }
        // Sitting gulls and a flooded koog keep their grass, even from a mouth at their rim.
        let (level, gulls, drained) = (self.level(), &self.gulls, self.drained);
        let covered = |p: Vec2| under_cover(level, gulls, drained, p);
        for (index, cell) in self.cells.iter_mut().enumerate() {
            cell.rest = (cell.rest - dt).max(0.);
            if cell.bites == 0 || cell.snow || cell.rest > 0. {
                continue;
            }
            let Some(&(_, _, facing, owner)) = mouths.iter().find(|(mouth, reach, _, owner)| {
                let near = cell.pos.distance_squared(*mouth);
                near < reach * reach
                    && match owner {
                        // The wide bite of the cherry luck never takes a flower.
                        Mouth::Sheep => {
                            !cell.thorny
                                && (cell.kind != CellKind::Flower || near < BITE * BITE)
                                && !covered(cell.pos)
                        }
                        // Lambs leave the flowers alone.
                        Mouth::Lamb(_) => {
                            !cell.thorny && cell.kind != CellKind::Flower && !covered(cell.pos)
                        }
                        Mouth::Goat => cell.thorny,
                    }
            }) else {
                continue;
            };
            cell.bites -= 1;
            cell.rest = TALL_REST;
            match owner {
                Mouth::Sheep => self.animals[0].nibble = 0.25,
                Mouth::Lamb(i) => self.lambs[i].nibble = 0.25,
                Mouth::Goat => self.animals[1].nibble = 0.25,
            }
            if cell.kind == CellKind::Flower {
                self.flowers_eaten += 1;
                harvest.flower = Some(index);
            } else {
                if cell.bites == 0 {
                    let yaw = facing.x.atan2(facing.y);
                    cell.cut_heading =
                        ((yaw / std::f32::consts::FRAC_PI_4).round() as i32).rem_euclid(8) as u8;
                    self.cut += 1;
                }
                if owner == Mouth::Goat {
                    harvest.trim = Some(cell.pos);
                } else {
                    harvest.grass = Some(cell.pos);
                }
            }
        }

        if let Some(i) = self.browse_target() {
            let plant = &self.level().weeds[i];
            self.weeds[i] = (self.weeds[i] - dt / plant.chew).max(0.);
            self.animals[Kind::Goat.index()].nibble = 0.15;
            if self.weeds[i] <= 0. {
                harvest.weed = Some((plant.spot.pos, plant.kind));
            }
        }
        self.note_gates(&mut harvest);
        // Mowing every last blade ends the garden by itself.
        if self.cut == self.lawn && self.finish() {
            harvest.won = true;
        }
        harvest
    }
}

/// `Garden::covered`, from the parts of the garden it needs, so the mowing loop can ask too.
fn under_cover(level: &Level, gulls: &[Flock], drained: bool, p: Vec2) -> bool {
    let sitting = (gulls.iter()).any(|f| f.flight <= 0. && level.gulls[f.spot].spot.contains(p));
    sitting || (!drained && level.koogs.iter().any(|k| k.contains(p)))
}

/// Where the cherries of every cherry tree fall: around the trunk, each on its own lawn cell
/// free of thorns and well away from the flowers. A cherry with no such cell nearby is left out.
fn cherry_spots(level: &Level, cells: &[Cell]) -> Vec<Cherry> {
    let flowers: Vec<Vec2> = (cells.iter())
        .filter(|c| c.kind == CellKind::Flower)
        .map(|c| c.pos)
        .collect();
    let free: Vec<Vec2> = (cells.iter())
        .filter(|c| c.kind != CellKind::Flower && !c.thorny)
        .map(|c| c.pos)
        .filter(|p| {
            flowers
                .iter()
                .all(|f| f.distance(*p) >= CHERRY_FLOWER_CLEAR)
        })
        .collect();
    let mut cherries: Vec<Cherry> = Vec::new();
    for (t, tree) in level.cherry_trees.iter().enumerate() {
        let trunk = level.trees[tree.tree];
        for k in 0..tree.count {
            let turn = k as f32 * std::f32::consts::TAU / f32::from(tree.count) + 0.4 * t as f32;
            let reach = tree.throw * (0.55 + 0.45 * (k as f32 * 0.618).fract());
            let thrown = trunk.pos + Vec2::new(turn.sin(), turn.cos()) * reach;
            let spot = (free.iter())
                .filter(|p| cherries.iter().all(|c| c.pos != **p))
                .min_by(|a, b| a.distance(thrown).total_cmp(&b.distance(thrown)))
                .filter(|p| p.distance(thrown) < CHERRY_SNAP);
            if let Some(&pos) = spot {
                cherries.push(Cherry {
                    tree: t,
                    pos,
                    state: CherryState::Hanging,
                });
            }
        }
    }
    cherries
}

/// Spacing of the lawn cells.
pub const CELL: f32 = 0.87;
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

    /// Walks the sheep along a click route like main.rs `step` does: it steers at the last
    /// point, drops it within 0.14 m and gives up when it gets stuck. `each` looks at the
    /// garden after every tick. Returns whether the sheep walked the whole route.
    fn follow(g: &mut Garden, mut route: Vec<Vec2>, seconds: f32, each: &dyn Fn(&Garden)) -> bool {
        for _ in 0..(seconds / DT) as usize {
            let Some(&next) = route.last() else {
                return true;
            };
            let before = g.animals[0].pos;
            let mut input = Vec2::ZERO;
            if (next - before).length() < 0.14 {
                route.pop();
            } else {
                input = (next - before).normalize();
            }
            g.tick(DT, input, Vec2::ZERO);
            each(g);
            if input != Vec2::ZERO && before.distance(g.animals[0].pos) < DT * 0.08 {
                return false;
            }
        }
        route.is_empty()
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

    /// A garden with one cow on the given round, and the animals out of its way.
    fn with_cow(level: usize, start: Vec2, round: Vec<Vec2>) -> Garden {
        let mut g = Garden::new(level);
        g.cows = vec![Cow::new(&CowPath {
            start,
            facing: Vec2::X,
            round,
        })];
        g.animals[0].pos = Vec2::new(6., 3.);
        g.animals[1].pos = Vec2::new(6.5, -3.);
        g
    }

    #[test]
    fn the_last_tufts_show_up_from_ninety_percent() {
        let mut g = Garden::default();
        assert!(g.leftover().is_empty());
        let lawn: Vec<usize> = (0..g.cells.len())
            .filter(|&i| g.cells[i].kind != CellKind::Flower)
            .collect();
        for &i in &lawn[3..] {
            g.cells[i].bites = 0;
        }
        g.cut = lawn.len() - 3;
        let left: Vec<Vec2> = lawn[..3].iter().map(|&i| g.cells[i].pos).collect();
        assert_eq!(g.leftover(), left);
        g.finished = true;
        assert!(g.leftover().is_empty());
    }

    /// Mows every lawn cell but the cells `keep`, and returns where those are.
    fn mow_all_but(g: &mut Garden, keep: &[usize]) -> Vec<Vec2> {
        for (i, cell) in g.cells.iter_mut().enumerate() {
            if cell.kind != CellKind::Flower && !keep.contains(&i) {
                cell.bites = 0;
            }
        }
        g.cut = g.lawn - keep.len();
        keep.iter().map(|&i| g.cells[i].pos).collect()
    }

    #[test]
    fn the_last_tufts_now_leave_out_snow() {
        let mut g = garden_named("Der Tannenhof");
        let free = (g.cells.iter())
            .position(|c| !c.snow && c.kind != CellKind::Flower)
            .unwrap();
        let snowy = g.cells.iter().rposition(|c| c.snow).unwrap();
        let mut keep = [free, snowy];
        keep.sort();
        let both = mow_all_but(&mut g, &keep);
        assert_eq!(g.leftover(), both);
        assert_eq!(g.leftover_now(), vec![g.cells[free].pos]);
        // With only snow left, the sheep can mow nothing right now.
        g.cells[free].bites = 0;
        g.cut += 1;
        assert_eq!(g.leftover(), vec![g.cells[snowy].pos]);
        assert!(g.leftover_now().is_empty());
    }

    #[test]
    fn the_last_tufts_now_leave_out_the_thorny_seams() {
        let mut g = garden_named("Der Rosengarten");
        let free = (g.cells.iter())
            .position(|c| !c.thorny && c.kind != CellKind::Flower)
            .unwrap();
        let thorny = g.cells.iter().position(|c| c.thorny).unwrap();
        let mut keep = [free, thorny];
        keep.sort();
        let both = mow_all_but(&mut g, &keep);
        assert_eq!(g.leftover(), both);
        assert_eq!(g.leftover_now(), vec![g.cells[free].pos]);
    }

    #[test]
    fn the_last_tufts_now_leave_out_a_pen_the_lambs_graze() {
        let mut g = garden_named("Der Lämmerpferch");
        let pen = g.level().pens[0].area;
        let lawn = |c: &Cell| c.kind != CellKind::Flower && !c.snow && !g.covered(c.pos);
        let inside = (g.cells.iter())
            .position(|c| lawn(c) && pen.contains(c.pos))
            .unwrap();
        let outside = (g.cells.iter())
            .rposition(|c| lawn(c) && !g.in_pen(c.pos))
            .unwrap();
        let mut keep = [inside, outside];
        keep.sort();
        let both = mow_all_but(&mut g, &keep);
        // No lamb grazes the pen yet: the sheep still has to bring them there.
        assert_eq!(g.leftover_now(), both);
        g.lambs[0].state = LambState::Grazing(1);
        assert_eq!(g.leftover_now(), both);
        // Once they graze it, the pen is theirs.
        g.lambs[1].state = LambState::Grazing(0);
        assert_eq!(g.leftover_now(), vec![g.cells[outside].pos]);
        assert_eq!(g.leftover(), both);
    }

    #[test]
    fn the_last_tufts_now_leave_out_the_grass_under_the_gulls() {
        let mut g = garden_named("Der Seedeich");
        let spot = g.level().gulls[g.gulls[0].spot].spot;
        let lawn = |c: &Cell| c.kind != CellKind::Flower && !c.thorny;
        let under = (g.cells.iter())
            .position(|c| lawn(c) && spot.contains(c.pos))
            .unwrap();
        let free = (g.cells.iter())
            .position(|c| lawn(c) && !g.covered(c.pos))
            .unwrap();
        let mut keep = [under, free];
        keep.sort();
        mow_all_but(&mut g, &keep);
        assert_eq!(g.leftover().len(), 2);
        assert_eq!(g.leftover_now(), vec![g.cells[free].pos]);
    }

    fn garden_named(name: &str) -> Garden {
        Garden::new(levels().iter().position(|l| l.name == name).unwrap())
    }

    #[test]
    fn the_goat_scrapes_the_snow_off_before_the_sheep_can_mow() {
        let mut g = garden_named("Die Winterweide");
        let i = g.cells.iter().position(|c| c.snow && c.pos.x > 0.).unwrap();
        let spot = g.cells[i].pos;
        assert!(g.snow_left() > 100);
        // The sheep stands right at it and gets nothing.
        g.animals[0].pos = spot - Vec2::X * MUZZLE;
        g.animals[0].facing = Vec2::X;
        run(&mut g, 0.5, Vec2::ZERO, Vec2::ZERO);
        assert_eq!((g.cut, g.cells[i].bites), (0, 1));
        // The goat walks up and scrapes it free; now the sheep mows it.
        g.animals[1].pos = spot + Vec2::new(0.3, 0.5);
        let harvest = g.tick(DT, Vec2::ZERO, Vec2::ZERO);
        assert!(harvest.snow.is_some() && !g.cells[i].snow);
        run(&mut g, 0.3, Vec2::ZERO, Vec2::ZERO);
        assert!(g.cells[i].cut());
        // Flowerbeds have no snow.
        assert!(
            g.cells
                .iter()
                .all(|c| !(c.snow && c.kind == CellKind::Flower))
        );
    }

    #[test]
    fn a_rolling_snowball_takes_the_snow_along() {
        let mut g = garden_named("Der Rodelhang");
        let ball = g.bales[0];
        g.animals[1].pos = ball - Vec2::new(1.15, 0.);
        g.animals[1].facing = Vec2::X;
        g.command(Kind::Goat);
        g.animals[1].pos += Vec2::X * BALE_STEP;
        g.command(Kind::Goat);
        assert!(g.bales[0].distance(ball + Vec2::X * 2. * BALE_STEP) < 1e-4);
        let under = |c: &&Cell| c.pos.distance(g.bales[0]) < 0.9;
        assert!(g.cells.iter().filter(under).count() >= 2);
        assert!(g.cells.iter().filter(under).all(|c| !c.snow));
        // Right beside it the snow still lies.
        assert!(
            g.cells
                .iter()
                .any(|c| c.snow && c.pos.distance(g.bales[0]) < 2.5)
        );
    }

    #[test]
    fn the_sheep_slides_straight_across_the_ice() {
        let mut g = garden_named("Der Dorfteich");
        let ice = g.level().ice[0];
        let lane = ice.pos.y + 3.;
        g.animals[0].pos = Vec2::new(ice.pos.x - ice.half.x + 0.2, lane);
        // One push east, then it wants to turn: on the ice it can't.
        g.tick(DT, Vec2::X, Vec2::ZERO);
        let mut left_ice = false;
        for _ in 0..(4. / DT) as usize {
            g.tick(DT, Vec2::Y, Vec2::ZERO);
            let pos = g.animals[0].pos;
            if g.on_ice(pos) {
                assert!(!left_ice && (pos.y - lane).abs() < 0.01, "{pos}");
            } else {
                left_ice = true;
            }
        }
        assert!(left_ice && g.animals[0].pos.x > ice.pos.x + ice.half.x);
        // A stone in the ice stops the slide; then it can push off another way.
        let stone = g
            .level()
            .trees
            .iter()
            .find(|t| g.on_ice(t.pos))
            .copied()
            .unwrap();
        g.animals[0].pos = Vec2::new(ice.pos.x - ice.half.x + 0.2, stone.pos.y);
        run(&mut g, 3., Vec2::X, Vec2::ZERO);
        assert!(g.animals[0].pos.x < stone.pos.x - stone.r + 0.05);
        assert!(g.on_ice(g.animals[0].pos));
        run(&mut g, 0.5, Vec2::Y, Vec2::ZERO);
        assert!(g.animals[0].pos.y > stone.pos.y + 1.);
        // The goat is sure-footed: it turns on the ice.
        g.animals[1].pos = Vec2::new(ice.pos.x, lane);
        run(&mut g, 0.3, Vec2::ZERO, Vec2::X);
        run(&mut g, 0.3, Vec2::ZERO, Vec2::NEG_Y);
        assert!(g.on_ice(g.animals[1].pos) && g.animals[1].pos.y < lane - 1.);
        // Routes lead the sheep around the ice.
        let mut g = garden_named("Der Dorfteich");
        let across = Vec2::new(ice.pos.x + ice.half.x + 2.5, ice.pos.y - 5.);
        let mut route = g.route_to(Kind::Sheep, across);
        route.push(g.animals[0].pos);
        assert_eq!(route.first(), Some(&across));
        for pair in route.windows(2) {
            for step in 0..=20 {
                assert!(!g.on_ice(pair[0].lerp(pair[1], step as f32 / 20.)));
            }
        }
        g.weeds.fill(0.);
    }

    #[test]
    fn click_routes_never_put_the_sheep_on_the_ice() {
        // From beside one edge of an ice sheet round its corner to beside the other edge and
        // back, this far out from each edge, the way the game follows a click route.
        let outs = [(0.4, 0.4), (0.4, 0.8), (0.8, 0.8)];
        for name in ["Der Dorfteich", "Der Rodelhang", "Der Winterhof"] {
            let fresh = || {
                let mut g = garden_named(name);
                g.bales.clear();
                g.animals[1].pos = -g.level().half + 0.5;
                g
            };
            let g = fresh();
            let mut corners = 0;
            for ice in &g.level().ice {
                for side in [
                    Vec2::ONE,
                    Vec2::new(1., -1.),
                    Vec2::new(-1., 1.),
                    Vec2::NEG_ONE,
                ] {
                    let corner = ice.pos + ice.half * side;
                    let mut walked = false;
                    for (out_a, out_b) in outs {
                        let a = corner + side * Vec2::new(out_a, -2.5);
                        let b = corner + side * Vec2::new(-2.5, out_b);
                        if !g.passable(Kind::Sheep, a) || !g.passable(Kind::Sheep, b) {
                            continue;
                        }
                        for (from, to) in [(a, b), (b, a)] {
                            let mut walker = fresh();
                            walker.animals[0].pos = from;
                            let route = walker.walk_route(Kind::Sheep, to);
                            follow(&mut walker, route, 10., &|w| {
                                let pos = w.animals[0].pos;
                                assert!(!w.on_ice(pos), "{name}: {from} to {to} slid at {pos}");
                            });
                        }
                        walked = true;
                    }
                    corners += usize::from(walked);
                }
            }
            assert!(corners >= 4, "{name}: only {corners} corners to walk round");
            // A click just onto the ice stops the sheep short of it.
            let mut clicks = 0;
            for ice in &g.level().ice {
                for side in [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y] {
                    let edge = ice.pos + ice.half * side;
                    let (from, to) = (edge + side * 3., edge - side * 0.5);
                    if !g.passable(Kind::Sheep, from) {
                        continue;
                    }
                    let mut walker = fresh();
                    walker.animals[0].pos = from;
                    let route = walker.walk_route(Kind::Sheep, to);
                    follow(&mut walker, route, 6., &|w| {
                        let pos = w.animals[0].pos;
                        assert!(!w.on_ice(pos), "{name}: click on {to} slid at {pos}");
                    });
                    clicks += 1;
                }
            }
            assert!(clicks >= 3, "{name}: only {clicks} clicks onto the ice");
        }
    }

    #[test]
    fn snowfall_covers_what_is_scraped_but_not_mown() {
        let mut g = garden_named("Der Tannenhof");
        let period = g.level().snowfall.unwrap();
        let fir = g.level().trees[0].pos;
        let open = |c: &Cell| g.level().trees.iter().all(|t| t.pos.distance(c.pos) > 4.);
        let scraped = g.cells.iter().position(|c| c.snow && open(c)).unwrap();
        let mown = g.cells.iter().rposition(|c| c.snow && open(c)).unwrap();
        let under_fir = (g.cells.iter())
            .position(|c| c.drift && c.pos.distance(fir) < 1.5)
            .unwrap();
        assert!(!g.cells[under_fir].snow);
        for i in [scraped, mown] {
            g.cells[i].snow = false;
        }
        g.cells[mown].bites = 0;
        g.time = period - 1.;
        assert!(g.snow_soon());
        let mut fell = false;
        for _ in 0..(1.5 / DT) as usize {
            fell |= g.tick(DT, Vec2::ZERO, Vec2::ZERO).snowfall;
        }
        assert!(fell && !g.snow_soon());
        assert!(
            g.cells[scraped].snow,
            "scraped but not mown: snowed in again"
        );
        assert!(!g.cells[mown].snow, "mown stays mown");
        // The strip that was free from the start stays free.
        assert!(g.cells.iter().any(|c| !c.drift && !c.snow && !c.cut()));
        assert!(!g.cells[under_fir].snow, "under the fir it stays clear");
    }

    #[test]
    fn next_snowfall_counts_down_to_the_cover() {
        let mut g = garden_named("Der Tannenhof");
        let period = g.level().snowfall.unwrap();
        assert_eq!(g.next_snowfall(), Some(period));
        g.time = period - 0.5;
        assert!((g.next_snowfall().unwrap() - 0.5).abs() < 1e-3);
        // When the count runs out, a scraped drift away from the firs is snowed in again.
        let open = |c: &Cell| g.level().trees.iter().all(|t| t.pos.distance(c.pos) > 4.);
        let scraped = g.cells.iter().position(|c| c.snow && open(c)).unwrap();
        g.cells[scraped].snow = false;
        let mut fell = false;
        for _ in 0..(1. / DT) as usize {
            fell |= g.tick(DT, Vec2::ZERO, Vec2::ZERO).snowfall;
        }
        assert!(fell && g.cells[scraped].snow);
        let left = g.next_snowfall().unwrap();
        assert!(
            left > period - 0.6 && left <= period,
            "{left} s to the next snowfall"
        );
        // Without snowfall there is nothing to count down.
        assert_eq!(garden_named("Die Winterweide").next_snowfall(), None);
    }

    /// Cells cut by `run` that are not flowers.
    fn mown(g: &Garden) -> usize {
        (g.cells.iter())
            .filter(|c| c.kind != CellKind::Flower && c.cut())
            .count()
    }

    #[test]
    fn shaking_drops_cherries_on_safe_spots() {
        let mut g = garden_named("Der Kirschgarten");
        let level = g.level();
        let trunk = level.trees[level.cherry_trees[0].tree];
        g.animals[1].pos = trunk.pos + Vec2::new(1.2, 0.);
        g.animals[1].facing = Vec2::NEG_X;
        assert_eq!(g.goat_action(), GoatAction::Shake(0));
        // Looking away, the goat would jump instead.
        g.animals[1].facing = Vec2::X;
        assert_eq!(g.goat_action(), GoatAction::Jump);
        g.animals[1].facing = Vec2::NEG_X;
        g.command(Kind::Goat);
        let fallen: Vec<Cherry> = g.cherries.iter().filter(|c| c.tree == 0).copied().collect();
        assert!(fallen.len() >= 4, "only {} cherries", fallen.len());
        let flowers: Vec<Vec2> = (g.cells.iter())
            .filter(|c| c.kind == CellKind::Flower)
            .map(|c| c.pos)
            .collect();
        for cherry in &fallen {
            assert_eq!(cherry.state, CherryState::Lying);
            assert!(cherry.pos.distance(trunk.pos) < 3.4);
            assert!(flowers.iter().all(|f| f.distance(cherry.pos) >= 1.5));
        }
        // The other trees still hang full, and a tree shakes only once.
        assert!((g.cherries.iter()).any(|c| c.tree == 1 && c.state == CherryState::Hanging));
        assert_eq!(g.goat_action(), GoatAction::Jump);
    }

    #[test]
    fn cherries_give_luck_that_widens_the_bite() {
        let mut g = garden_named("Der Kirschgarten");
        let level = g.level();
        let trunk = level.trees[level.cherry_trees[0].tree];
        g.animals[1].pos = trunk.pos + Vec2::new(1.2, 0.);
        g.animals[1].facing = Vec2::NEG_X;
        g.command(Kind::Goat);
        let first = g.cherries_lying().next().unwrap().pos;
        mouth_on(&mut g, first);
        let harvest = g.tick(DT, Vec2::ZERO, Vec2::ZERO);
        assert_eq!(harvest.cherry, Some(first));
        assert!((g.glee - 2.).abs() < 0.05, "{}", g.glee);
        // Every cherry of the tree together fills the luck, and no more.
        let rest: Vec<Vec2> = g.cherries_lying().map(|c| c.pos).collect();
        for spot in rest {
            mouth_on(&mut g, spot);
            g.tick(DT, Vec2::ZERO, Vec2::ZERO);
        }
        assert!(g.glee <= GLEE_MAX && g.glee > GLEE_MAX - 3.);
        // With luck the sheep mows a wider swath than without.
        let swath = |glee: f32| {
            let mut g = garden_named("Der Kirschgarten");
            g.glee = glee;
            g.animals[0].pos = Vec2::new(-12., -1.);
            g.animals[0].facing = Vec2::X;
            run(&mut g, 1., Vec2::X, Vec2::ZERO);
            (g.cells.iter())
                .filter(|c| c.cut())
                .map(|c| (c.pos.y + 1.).abs())
                .fold(0., f32::max)
        };
        assert!(swath(GLEE_MAX) > 1.0);
        assert!(swath(0.) < 0.95);
    }

    #[test]
    fn luck_spares_the_flowers() {
        let mut g = garden_named("Der Kirschgarten");
        g.glee = GLEE_MAX;
        g.animals[0].pos = Vec2::new(-11., -2.7);
        g.animals[0].facing = Vec2::X;
        run(&mut g, 1.5, Vec2::X, Vec2::ZERO);
        // The bed at (-7.5, -5) reaches into the wide bite, but not into the normal one.
        assert_eq!(g.flowers_eaten, 0);
        assert!(g.cut > 10);
    }

    #[test]
    fn only_the_goat_trims_the_thorny_seam_and_it_counts() {
        let mut g = garden_named("Der Rosengarten");
        let level = g.level();
        let rose = level.roses[0];
        let bush = level.trees[rose.tree];
        let seam = |p: Vec2| p.distance(bush.pos) < bush.r + rose.seam;
        // A thorny cell west of the first bush.
        let c = (g.cells.iter())
            .position(|c| c.thorny && seam(c.pos) && c.pos.x < bush.pos.x - 1.)
            .expect("a thorny cell in the seam");
        let spot = g.cells[c].pos;
        assert!(seam(spot) && g.cells[c].bites == 1);
        // The sheep stands at it and gets nothing.
        mouth_on(&mut g, spot);
        run(&mut g, 1., Vec2::ZERO, Vec2::ZERO);
        assert!(!g.cells[c].cut());
        assert!(!g.cells.iter().any(|c| c.thorny && c.cut()));
        // The goat trims it, and it counts like any lawn.
        g.animals[0].pos = Vec2::new(13., 8.);
        g.animals[1].pos = spot - Vec2::X * GOAT_MUZZLE;
        g.animals[1].facing = Vec2::X;
        let mut trimmed = None;
        for _ in 0..6 {
            trimmed = g.tick(DT, Vec2::ZERO, Vec2::ZERO).trim.or(trimmed);
        }
        assert!(g.cells[c].cut() && trimmed.is_some());
        assert_eq!(g.cells[c].cut_heading, 2);
        assert_eq!(g.cut, mown(&g));
        // Plain grass and flowers are not the goat's.
        let plain = (g.cells.iter())
            .position(|o| !o.thorny && o.kind == CellKind::Grass && !o.cut() && o.pos.y > 6.)
            .unwrap();
        g.animals[1].pos = g.cells[plain].pos - Vec2::X * GOAT_MUZZLE;
        run(&mut g, 1., Vec2::ZERO, Vec2::ZERO);
        assert!(!g.cells[plain].cut());
        assert_eq!(g.flowers_eaten, 0);
    }

    #[test]
    fn one_lap_round_the_bush_trims_the_seam() {
        let mut g = garden_named("Der Rosengarten");
        let level = g.level();
        let rose = *level
            .roses
            .iter()
            .find(|r| level.trees[r.tree].pos == Vec2::new(-11., -5.5))
            .unwrap();
        let bush = level.trees[rose.tree];
        let ring: Vec<usize> = (0..g.cells.len())
            .filter(|&i| g.cells[i].pos.distance(bush.pos) < bush.r + rose.seam)
            .collect();
        assert!(ring.iter().all(|&i| g.cells[i].thorny));
        g.animals[1].pos = bush.pos + Vec2::X * 1.5;
        g.animals[1].facing = Vec2::Y;
        for _ in 0..(2.5 / DT) as usize {
            let out = g.animals[1].pos - bush.pos;
            let along = Vec2::new(-out.y, out.x).normalize();
            let steer = along + out.normalize() * (1.5 - out.length());
            g.tick(DT, Vec2::ZERO, steer);
        }
        let cut = ring.iter().filter(|&&i| g.cells[i].cut()).count();
        assert!(cut * 10 >= ring.len() * 9, "{cut} of {}", ring.len());
    }

    #[test]
    fn a_plate_holds_the_gate_and_the_latch_lets_out() {
        let mut g = garden_named("Die Heckenzimmer");
        let gate = g.level().swing_gates[0].clone();
        assert_eq!(
            (gate.opening.pos, gate.out),
            (Vec2::new(-10.67, -2.), Vec2::Y)
        );
        g.animals[0].pos = Vec2::new(-10.67, 0.5);
        g.animals[1].pos = Vec2::new(0., 6.);
        run(&mut g, 2., Vec2::NEG_Y, Vec2::ZERO);
        assert!(g.animals[0].pos.y > -1.8, "{}", g.animals[0].pos);
        assert!(!g.swing_gate_open(0));
        // The goat steps onto the plate: the gate opens and the sheep walks in.
        g.animals[1].pos = gate.plates[0].pos;
        let harvest = g.tick(DT, Vec2::ZERO, Vec2::ZERO);
        assert_eq!(harvest.creak, Some((gate.opening.pos, true)));
        run(&mut g, 2., Vec2::NEG_Y, Vec2::ZERO);
        assert!(g.animals[0].pos.y < -3., "{}", g.animals[0].pos);
        // The goat walks off: the gate shuts, and the sheep still gets out.
        g.animals[1].pos = Vec2::new(-2., 5.);
        assert_eq!(
            g.tick(DT, Vec2::ZERO, Vec2::ZERO).creak,
            Some((gate.opening.pos, false))
        );
        run(&mut g, 2.5, Vec2::Y, Vec2::ZERO);
        assert!(g.animals[0].pos.y > -1.4, "{}", g.animals[0].pos);
    }

    #[test]
    fn the_gate_never_shuts_on_an_animal_and_nobody_lets_itself_in() {
        let mut g = garden_named("Die Heckenzimmer");
        let gate = g.level().swing_gates[0].clone();
        g.animals[1].pos = gate.plates[0].pos;
        g.animals[0].pos = gate.opening.pos;
        g.animals[1].pos = Vec2::new(-2., 5.);
        assert!(g.swing_gate_open(0));
        run(&mut g, 1., Vec2::NEG_Y, Vec2::ZERO);
        assert!(g.animals[0].pos.y < -3., "{}", g.animals[0].pos);
        // Alone, the goat steps off the plate and finds the gate shut.
        let mut g = garden_named("Die Heckenzimmer");
        g.animals[0].pos = Vec2::new(-14., 6.);
        g.animals[1].pos = gate.plates[0].pos;
        for _ in 0..(2.5 / DT) as usize {
            let toward = (gate.opening.pos - g.animals[1].pos).normalize_or_zero();
            g.tick(DT, Vec2::ZERO, toward);
        }
        assert!(g.animals[1].pos.y > -1.8, "{}", g.animals[1].pos);
        // Every plate lies well away from its opening.
        for (i, level) in levels().iter().enumerate() {
            for gate in &level.swing_gates {
                for plate in &gate.plates {
                    let d = ((plate.pos - gate.opening.pos).abs() - gate.opening.half)
                        .max(Vec2::ZERO)
                        .length();
                    assert!(d >= PLATE_GAP, "garden {}: plate at {}", i + 1, plate.pos);
                }
            }
        }
    }

    #[test]
    fn nobody_slips_round_a_hedge_along_the_fence() {
        // Pressed against the fence, an animal still stops at every hedge and box hedge: the
        // far side of each stays out of reach.
        type Kept = fn(Vec2) -> bool;
        let cases: [(&str, Vec2, Vec2, Kept); 4] = [
            (
                "Die Heckenzimmer",
                Vec2::new(-15.5, 0.),
                Vec2::new(-0.3, -1.),
                |p| p.y > -2.25,
            ),
            (
                "Das Seegut",
                Vec2::new(-19.5, -7.),
                Vec2::new(-0.3, 1.),
                |p| p.y < -4.75,
            ),
            (
                "Der Kirschgarten",
                Vec2::new(0., 7.5),
                Vec2::new(1., 0.3),
                |p| p.x < 2.25,
            ),
            (
                "Der Spielplatz",
                Vec2::new(-8., -9.5),
                Vec2::new(1., -0.3),
                |p| p.x < -5.75,
            ),
        ];
        for (garden, from, steer, kept) in cases {
            let mut g = garden_named(garden);
            g.animals[0].pos = from;
            g.animals[1].pos = Vec2::new(10., 6.);
            run(&mut g, 4., steer, Vec2::ZERO);
            let at = g.animals[0].pos;
            assert!(kept(at), "{garden}: the sheep got round the hedge to {at}");
        }
    }

    /// Writes what every garden is made of, and a few derived numbers, to the file named by
    /// `GARDEN_DUMP`, for reviewing the layouts. `cargo test -- --ignored dump_gardens`
    #[test]
    #[ignore]
    fn dump_gardens() {
        use std::fmt::Write;
        let mut out = String::new();
        for (index, level) in levels().iter().enumerate() {
            let g = Garden::new(index);
            let count = |kind: CellKind| g.cells.iter().filter(|c| c.kind == kind).count();
            let flowers: Vec<Vec2> = (g.cells.iter())
                .filter(|c| c.kind == CellKind::Flower)
                .map(|c| c.pos)
                .collect();
            let near_flower = |p: Vec2| {
                flowers
                    .iter()
                    .map(|f| f.distance(p))
                    .fold(f32::INFINITY, f32::min)
            };
            writeln!(
                out,
                "## {} {} ({:?}, half {}, goal {} %, par {} s)",
                index + 1,
                level.name,
                level.world,
                level.half,
                level.goal,
                level.par
            )
            .unwrap();
            writeln!(
                out,
                "about: {} | sheep tip: {} | goat tip: {}",
                level.about, level.sheep_tip, level.goat_tip
            )
            .unwrap();
            writeln!(
                out,
                "cells: lawn {} grass {} tall {} flower {} thorny {} snow {} | cherries {}",
                g.lawn,
                count(CellKind::Grass),
                count(CellKind::Tall),
                count(CellKind::Flower),
                g.cells.iter().filter(|c| c.thorny).count(),
                g.snow_left(),
                g.cherries.len()
            )
            .unwrap();
            writeln!(
                out,
                "spawns: sheep {} facing {} (nearest flower cell {:.2} m), goat {} facing {}",
                level.spawns[0].0,
                level.spawns[0].1,
                near_flower(level.spawns[0].0),
                level.spawns[1].0,
                level.spawns[1].1
            )
            .unwrap();
            let rect = |r: &Rect| format!("{}±{}", r.pos, r.half);
            for w in &level.walls {
                writeln!(
                    out,
                    "wall {} gap {:?} jumpable {} water {} tidal {}",
                    rect(&w.body),
                    w.gap.as_ref().map(rect),
                    w.jumpable,
                    w.water,
                    w.tidal
                )
                .unwrap();
            }
            let list = |name: &str, items: Vec<String>, out: &mut String| {
                if !items.is_empty() {
                    writeln!(out, "{name}: {}", items.join(", ")).unwrap();
                }
            };
            let circle = |c: &crate::level::Circle| format!("{} r{}", c.pos, c.r);
            list("trees", level.trees.iter().map(circle).collect(), &mut out);
            list("blocks", level.blocks.iter().map(rect).collect(), &mut out);
            list("roofs", level.roofs.iter().map(rect).collect(), &mut out);
            list("beds", level.beds.iter().map(circle).collect(), &mut out);
            list(
                "flowers",
                level.flowers.iter().map(circle).collect(),
                &mut out,
            );
            list("bare", level.bare.iter().map(rect).collect(), &mut out);
            list("tall", level.tall.iter().map(rect).collect(), &mut out);
            list(
                "weeds",
                (level.weeds.iter())
                    .map(|w| {
                        format!(
                            "{:?}{} {} reach {} chew {}",
                            w.kind,
                            if w.seed { " seed" } else { "" },
                            circle(&w.spot),
                            w.reach,
                            w.chew
                        )
                    })
                    .collect(),
                &mut out,
            );
            list(
                "sprinklers",
                (level.sprinklers.iter())
                    .map(|s| {
                        format!(
                            "{} period {} on {} phase {}",
                            circle(&s.spot),
                            s.period,
                            s.on,
                            s.phase
                        )
                    })
                    .collect(),
                &mut out,
            );
            list(
                "cows",
                (level.cows.iter())
                    .map(|c| format!("start {} round {:?}", c.start, c.round))
                    .collect(),
                &mut out,
            );
            list("bales", level.bales.iter().map(circle).collect(), &mut out);
            if let Some(w) = level.wind {
                writeln!(out, "wind {:?}", w).unwrap();
            }
            for (name, spot) in [
                ("bell", level.bell),
                ("stall", level.stall),
                ("gate", level.gate),
                ("quay", level.quay),
                ("feast", level.feast),
                ("raft", level.raft),
                ("picnic", level.picnic),
                ("sluice", level.sluice),
            ] {
                if let Some(p) = spot {
                    writeln!(out, "{name} {p}").unwrap();
                }
            }
            if let Some(t) = level.tide {
                writeln!(out, "tide {:?}", t).unwrap();
            }
            list(
                "gulls",
                level
                    .gulls
                    .iter()
                    .map(|s| format!("{} taken {}", circle(&s.spot), s.taken))
                    .collect(),
                &mut out,
            );
            list("koogs", level.koogs.iter().map(rect).collect(), &mut out);
            list("snow", level.snow.iter().map(rect).collect(), &mut out);
            list("ice", level.ice.iter().map(rect).collect(), &mut out);
            if let Some(p) = level.snowfall {
                writeln!(out, "snowfall every {p} s").unwrap();
            }
            if let Some(p) = level.seeding {
                writeln!(out, "seeding every {p} s").unwrap();
            }
            list(
                "lambs",
                level.lambs.iter().map(|l| format!("{l}")).collect(),
                &mut out,
            );
            if let Some(r) = level.rain {
                writeln!(out, "rain {:?}", r).unwrap();
            }
            list("lush", level.lush.iter().map(rect).collect(), &mut out);
            list(
                "pens",
                level
                    .pens
                    .iter()
                    .map(|p| format!("{} creep {}", rect(&p.area), p.creep))
                    .collect(),
                &mut out,
            );
            writeln!(out).unwrap();
        }
        let path = std::env::var("GARDEN_DUMP").unwrap_or_else(|_| "gardens.txt".into());
        std::fs::write(path, out).unwrap();
    }

    #[test]
    fn no_sheep_slips_round_a_wall_end_at_the_fence() {
        // Every wall, hedge, block and pen that reaches the fence must stop a sheep pressed
        // against the fence on its way along it, in every garden.
        let mut slips = Vec::new();
        for (index, level) in levels().iter().enumerate() {
            let walls = (level.walls.iter())
                .filter(|w| !w.tidal)
                // A gap at the fence end is a way through by design.
                .filter(|w| w.gap.is_none_or(|gap| gap.grown(1.).contains(w.body.pos)))
                .map(|w| w.body);
            let rects: Vec<Rect> = walls
                .chain(level.blocks.iter().copied())
                .chain(level.pens.iter().map(|p| p.area))
                .collect();
            for r in rects {
                let (low, high) = (r.pos - r.half, r.pos + r.half);
                for (along, across, side) in [(0, 1, -1.), (0, 1, 1.), (1, 0, -1.), (1, 0, 1.)] {
                    let fence: f32 = level.half[across] * side;
                    let edge = if side < 0. { low[across] } else { high[across] };
                    // Only rects that reach the fence (or past it) on this side. A few
                    // centimetres short of it, like a bench, is an obstacle, not a barrier.
                    if (edge - fence) * side < -0.02 {
                        continue;
                    }
                    for dir in [-1., 1.] {
                        let mut g = Garden::new(index);
                        g.cows.clear();
                        g.gulls.clear();
                        let mut start = Vec2::ZERO;
                        start[along] = if dir > 0. {
                            low[along] - 0.9
                        } else {
                            high[along] + 0.9
                        };
                        start[across] = fence - side * 0.3;
                        if !g.passable(Kind::Sheep, start) {
                            continue;
                        }
                        g.animals[0].pos = start;
                        let mut steer = Vec2::ZERO;
                        steer[along] = dir;
                        steer[across] = side * 0.3;
                        run(&mut g, 3., steer, Vec2::ZERO);
                        let p = g.animals[0].pos[along];
                        if (dir > 0. && p > high[along]) || (dir < 0. && p < low[along]) {
                            slips.push(format!(
                                "{}: round {} to {}",
                                level.name, r.pos, g.animals[0].pos
                            ));
                        }
                    }
                }
            }
        }
        assert!(slips.is_empty(), "{slips:#?}");
    }

    #[test]
    fn no_hairline_slits() {
        // Two walls or blocks side by side either touch or leave room to walk between them.
        let mut slits = Vec::new();
        let slit = 1e-3..crate::layout::SLIT;
        for level in levels() {
            let rects: Vec<Rect> = (level.walls.iter().map(|w| w.body))
                .chain(level.blocks.iter().copied())
                .collect();
            for (i, a) in rects.iter().enumerate() {
                for b in &rects[i + 1..] {
                    let gap = (a.pos - b.pos).abs() - a.half - b.half;
                    for (along, across) in [(0, 1), (1, 0)] {
                        if gap[across] < 0. && slit.contains(&gap[along]) {
                            slits.push(format!("{}: {a:?} and {b:?}", level.name));
                        }
                    }
                }
            }
        }
        assert!(slits.is_empty(), "{slits:#?}");
        // The stall yard of the Gipfelalm: the fence meets the stream.
        let mut g = garden_named("Die Gipfelalm");
        g.animals[0].pos = Vec2::new(1.305, -5.2);
        run(&mut g, 1., Vec2::Y, Vec2::ZERO);
        assert!(g.animals[0].pos.y < -4.69, "{}", g.animals[0].pos);
    }

    #[test]
    fn a_bale_on_the_plate_holds_the_gate_for_good() {
        let mut g = garden_named("Die Heckenzimmer");
        let plate = g.level().swing_gates[2].plates[0];
        g.animals[0].pos = Vec2::new(10.67, 0.5);
        for _ in 0..2 {
            g.animals[1].pos = g.bales[0] - Vec2::Y * 1.25;
            g.animals[1].facing = Vec2::Y;
            assert_eq!(g.goat_action(), GoatAction::Push(0));
            g.command(Kind::Goat);
        }
        assert!(plate.contains(g.bales[0]), "{}", g.bales[0]);
        g.animals[1].pos = Vec2::new(-10., 6.);
        assert!(g.swing_gate_open(2));
        run(&mut g, 2., Vec2::NEG_Y, Vec2::ZERO);
        assert!(g.animals[0].pos.y < -3., "{}", g.animals[0].pos);
    }

    #[test]
    fn the_goat_sends_the_sheep_over_the_hedge_both_ways() {
        for (sheep, goat, landing) in [
            (
                Vec2::new(-7.8, 3.),
                Vec2::new(-4.2, 3.),
                Vec2::new(-1.8, 3.),
            ),
            (
                Vec2::new(-4.2, 3.),
                Vec2::new(-7.8, 3.),
                Vec2::new(-10.2, 3.),
            ),
        ] {
            let mut g = garden_named("Der Spielplatz");
            g.animals[0].pos = sheep;
            g.animals[0].facing = Vec2::Y;
            g.animals[1].pos = goat;
            assert_eq!(g.goat_action(), GoatAction::Jump);
            g.command(Kind::Goat);
            let (mut launched, mut cut_in_flight) = (false, false);
            for _ in 0..(2.2 / DT) as usize {
                let (flying, before) = (g.flight.is_some(), g.cut);
                // Steering does nothing in the air.
                let steer = if launched { Vec2::X } else { Vec2::ZERO };
                let harvest = g.tick(DT, steer, Vec2::ZERO);
                launched |= harvest.launch.is_some();
                // It may bite again in the tick it lands.
                cut_in_flight |= flying && g.flight.is_some() && g.cut != before;
                if launched && g.flight.is_none() {
                    break;
                }
            }
            assert!(launched && g.flight.is_none());
            assert!(!cut_in_flight, "the sheep mowed in the air");
            assert!(
                g.animals[0].pos.distance(landing) < 0.05,
                "{}",
                g.animals[0].pos
            );
        }
    }

    #[test]
    fn no_flight_without_the_sheep_on_the_far_end() {
        let mut g = garden_named("Der Spielplatz");
        g.animals[0].pos = Vec2::new(-9., -2.);
        g.animals[1].pos = Vec2::new(-4.3, 3.1);
        g.command(Kind::Goat);
        let mut tips = 0;
        for _ in 0..(2. / DT) as usize {
            tips += g.tick(DT, Vec2::ZERO, Vec2::ZERO).seesaw.is_some() as usize;
        }
        assert_eq!(tips, 1);
        assert!(g.flight.is_none() && g.tilts[0]);
        assert_eq!(g.animals[0].pos, Vec2::new(-9., -2.));
        // The goat landed on the end of the plank.
        assert_eq!(g.animals[1].pos, Vec2::new(-4.2, 3.));
    }

    #[test]
    fn dandelions_sow_the_nearest_free_seed_spot_only_once() {
        let mut g = garden_named("Die Löwenzahnwiese");
        let level = g.level();
        let period = level.seeding.expect("seeds fly here");
        let mothers = g.weeds_standing();
        let seedlings = |g: &Garden| -> Vec<usize> {
            (0..g.weeds.len())
                .filter(|&i| level.weeds[i].seed && g.weeds[i] > 0.)
                .collect()
        };
        assert!(mothers >= 3 && seedlings(&g).is_empty() && !g.seeds_soon());
        // Nothing sprouts under an animal: the spot nearest the first dandelion stays empty.
        let from = level.weeds[0].spot.pos;
        let far = |i: &usize| level.weeds[*i].spot.pos.distance(from);
        let nearest = (0..g.weeds.len())
            .filter(|&i| level.weeds[i].seed)
            .min_by(|a, b| far(a).total_cmp(&far(b)))
            .unwrap();
        g.animals[0].pos = level.weeds[nearest].spot.pos;
        // Just before the flight the first seeds drift.
        run(&mut g, period - 1., Vec2::ZERO, Vec2::ZERO);
        assert!(g.seeds_soon() && seedlings(&g).is_empty());
        let mut sown = None;
        for _ in 0..90 {
            sown = g.tick(DT, Vec2::ZERO, Vec2::ZERO).sown.or(sown);
        }
        // Every dandelion has sown one spot in its reach.
        let first = seedlings(&g);
        assert!(sown.is_some());
        assert_eq!(first.len(), mothers);
        assert!(!first.contains(&nearest));
        // The goat eats all but the first one. Eaten seedlings don't come back: the next
        // flight sows a new spot.
        for left in &mut g.weeds[1..] {
            *left = 0.;
        }
        g.animals[0].pos = Vec2::new(-12., -1.);
        run(&mut g, period, Vec2::ZERO, Vec2::ZERO);
        let second = seedlings(&g);
        assert_eq!(second, vec![nearest]);
        // With every dandelion eaten nothing sprouts any more.
        g.weeds.fill(0.);
        run(&mut g, 3. * period, Vec2::ZERO, Vec2::ZERO);
        assert!(g.weeds_cleared());
    }

    #[test]
    fn lambs_join_the_sheep_mow_beside_it_and_spare_the_flowers() {
        let mut g = garden_named("Die Lämmerweide");
        assert_eq!(g.lambs_missing(), 3);
        // A hedge between them: the lamb doesn't hear the sheep.
        g.animals[0].pos = Vec2::new(2.2, -4.);
        g.lambs[2].pos = Vec2::new(3.8, -4.);
        g.tick(DT, Vec2::ZERO, Vec2::ZERO);
        assert_eq!(g.lambs[2].state, LambState::Waiting);
        // Two lambs wait right beside the sheep, north of the tulip bed.
        let start = Vec2::new(-12., -4.);
        g.animals[0].pos = start;
        g.animals[0].facing = Vec2::X;
        g.lambs[0].pos = start + Vec2::new(0.6, 0.9);
        g.lambs[1].pos = start + Vec2::new(0.6, -0.9);
        let harvest = g.tick(DT, Vec2::ZERO, Vec2::ZERO);
        assert!(harvest.lamb.is_some());
        assert_eq!(g.lambs[0].state, LambState::Following(0));
        assert_eq!(g.lambs[1].state, LambState::Following(1));
        assert_eq!(g.lambs_missing(), 1);
        // The sheep walks east past the bed. The lambs run on both sides and mow the rows it
        // can't reach itself; the one that brushes the tulips leaves them alone.
        run(&mut g, 2.2, Vec2::X, Vec2::ZERO);
        let mown_in_row = |g: &Garden, z: f32| {
            let row = g.cells.iter().filter(|c| (c.pos.y - z).abs() < 0.1);
            row.filter(|c| c.cut() && (-10.6..-9.4).contains(&c.pos.x))
                .count()
        };
        assert!(mown_in_row(&g, -5.655) > 0, "nothing mown on the left");
        assert!(mown_in_row(&g, -3.045) > 0, "nothing mown on the right");
        assert_eq!(g.flowers_eaten, 0);
        // The job is not done before the last lamb is fetched.
        g.weeds.fill(0.);
        for cell in g.cells.iter_mut().filter(|c| c.kind != CellKind::Flower) {
            cell.bites = 0;
        }
        g.cut = g.lawn;
        assert!(!g.goal_reached());
        g.animals[0].pos = g.lambs[2].pos + Vec2::X;
        g.tick(DT, Vec2::ZERO, Vec2::ZERO);
        assert!(g.goal_reached() && g.lambs_missing() == 0);
    }

    #[test]
    fn after_a_shower_the_lush_grass_takes_two_bites() {
        let mut g = garden_named("Der Aprilgarten");
        let level = g.level();
        let rain = level.rain.expect("it rains here");
        let sheep = g.animals[0].pos;
        let lush = |c: &Cell| level.lush.iter().any(|r| r.contains(c.pos));
        let grass = |c: &Cell| c.kind == CellKind::Grass && c.pos.distance(sheep) > 3.;
        let damp = g.cells.iter().position(|c| grass(c) && lush(c)).unwrap();
        let mown = g.cells.iter().rposition(|c| grass(c) && lush(c)).unwrap();
        let dry = g.cells.iter().position(|c| grass(c) && !lush(c)).unwrap();
        g.cells[mown].bites = 0;
        g.cut = 1;
        assert!(!g.raining());
        run(
            &mut g,
            rain.period - rain.shower + 0.5,
            Vec2::ZERO,
            Vec2::ZERO,
        );
        assert!(g.raining());
        assert_eq!(g.cells[damp].bites, 1);
        let mut grown = false;
        for _ in 0..(rain.shower / DT) as usize {
            grown |= g.tick(DT, Vec2::ZERO, Vec2::ZERO).grown;
        }
        // The shower is over: what stood in the hollow has shot up, the rest is as it was.
        assert!(grown && !g.raining());
        assert_eq!(
            (g.cells[damp].bites, g.cells[dry].bites, g.cells[mown].bites),
            (2, 1, 0)
        );
        let spot = g.cells[damp].pos;
        mouth_on(&mut g, spot);
        g.tick(DT, Vec2::ZERO, Vec2::ZERO);
        assert!(g.cells[damp].bites == 1 && !g.cells[damp].cut());
    }

    #[test]
    fn only_lambs_get_into_the_pen_and_graze_it_on_their_own() {
        let mut g = garden_named("Der Lämmerpferch");
        let pen = g.level().pens[0];
        assert!(g.pen_left(0) > 20);
        // Neither the sheep nor the jumping goat gets over the fence.
        g.animals[0].pos = pen.creep;
        g.animals[1].pos = pen.creep + Vec2::X * 1.6;
        g.animals[1].jump_left = JUMP_TIME;
        run(&mut g, 0.7, Vec2::NEG_Y, Vec2::NEG_Y);
        assert!(!g.in_pen(g.animals[0].pos) && !g.in_pen(g.animals[1].pos));
        g.animals[1].pos = Vec2::new(14., -2.);
        // The sheep comes to the creep with two lambs: both go in.
        g.animals[0].pos = pen.creep + Vec2::Y * 0.4;
        g.lambs[0].pos = g.animals[0].pos + Vec2::new(0.7, 0.5);
        g.lambs[1].pos = g.animals[0].pos + Vec2::new(-0.7, 0.5);
        g.tick(DT, Vec2::ZERO, Vec2::ZERO);
        assert_eq!(g.lambs[0].state, LambState::Grazing(0));
        assert_eq!(g.lambs[1].state, LambState::Grazing(0));
        // The sheep leaves them to it. Once the pen is mown they wait at the creep.
        g.animals[0].pos = Vec2::new(-14., 8.);
        run(&mut g, 45., Vec2::ZERO, Vec2::ZERO);
        assert_eq!(g.pen_left(0), 0);
        for lamb in &g.lambs[..2] {
            assert_eq!(lamb.state, LambState::Waiting);
            assert!(lamb.pos.distance(pen.creep) < 0.2);
        }
        // The sheep fetches them again.
        g.animals[0].pos = pen.creep + Vec2::Y * 0.6;
        g.tick(DT, Vec2::ZERO, Vec2::ZERO);
        assert!(
            g.lambs[..2]
                .iter()
                .all(|l| matches!(l.state, LambState::Following(_)))
        );
    }

    #[test]
    fn creeks_fill_at_high_tide_and_only_the_goat_jumps_them() {
        let mut g = garden_named("Die Salzwiese");
        let tide = g.level().tide.unwrap();
        let creek = g.level().walls.iter().find(|w| w.tidal).unwrap().body.pos;
        assert!(!g.high_tide());
        assert!(g.passable(Kind::Sheep, creek));
        g.time = tide.period - tide.high;
        assert!(g.high_tide());
        assert!(!g.passable(Kind::Sheep, creek) && !g.passable(Kind::Goat, creek));
        assert!(g.open(Kind::Goat, creek, true), "the goat jumps a creek");
        // Out again at low tide.
        g.time = tide.period + 0.5;
        assert!(!g.high_tide() && g.passable(Kind::Sheep, creek));
    }

    #[test]
    fn seaweed_stops_the_sheep_until_the_goat_eats_it() {
        let mut g = garden_named("Der Strand");
        let (i, weed) = (g.level().weeds.iter().enumerate())
            .find(|(_, w)| w.kind == WeedKind::Seaweed)
            .map(|(i, w)| (i, w.spot))
            .unwrap();
        assert!(!g.passable(Kind::Sheep, weed.pos) && g.passable(Kind::Goat, weed.pos));
        g.weeds[i] = 0.;
        assert!(g.passable(Kind::Sheep, weed.pos));
    }

    #[test]
    fn gulls_keep_the_sheep_away_until_the_goat_shoos_them() {
        let mut g = garden_named("Der Seedeich");
        let flock = g.gulls[0];
        let spot = g.level().gulls[flock.spot].spot;
        assert!(!g.blockers(Kind::Sheep, 0., spot.pos, true).is_empty());
        assert!(g.blockers(Kind::Goat, 0., spot.pos, true).is_empty());
        // The goat comes close: off they fly, to the free spot farthest from it. The sheep
        // stands on none of the free spots at its start.
        g.animals[1].pos = spot.pos + Vec2::new(spot.r + 0.5, 0.);
        let harvest = g.tick(DT, Vec2::ZERO, Vec2::ZERO);
        assert_eq!(harvest.gulls, Some(spot.pos));
        let flying = g.gulls[0];
        assert!(flying.flight > 0. && flying.spot != flock.spot);
        let goat = g.animals[1].pos;
        let far = |j: usize| g.level().gulls[j].spot.pos.distance(goat);
        let taken: Vec<usize> = g.gulls.iter().map(|f| f.spot).collect();
        assert!(
            (0..g.level().gulls.len())
                .filter(|j| !taken.contains(j))
                .all(|j| far(j) <= far(flying.spot))
        );
        assert!(g.blockers(Kind::Sheep, 0., spot.pos, true).is_empty());
        // They land and sit again.
        g.animals[1].pos = Vec2::new(-15., 8.);
        run(&mut g, flying.flight + 0.1, Vec2::ZERO, Vec2::ZERO);
        let landed = g.level().gulls[flying.spot].spot.pos;
        assert_eq!(g.gulls[0].flight, 0.);
        assert!(!g.blockers(Kind::Sheep, 0., landed, true).is_empty());
    }

    #[test]
    fn sitting_gulls_keep_their_grass_from_the_sheep() {
        let mut g = garden_named("Der Seedeich");
        let spot = g.level().gulls[g.gulls[0].spot].spot;
        // A lawn cell under the flock, so near its rim that the sheep's mouth gets there while
        // the sheep itself stands outside the spot.
        let cell = (0..g.cells.len())
            .find(|&i| {
                let c = &g.cells[i];
                let off = c.pos.distance(spot.pos);
                c.kind != CellKind::Flower && off > spot.r - MUZZLE + 0.05 && off < spot.r
            })
            .unwrap();
        let pos = g.cells[cell].pos;
        let sheep = pos + (pos - spot.pos).normalize() * MUZZLE;
        g.animals[0].pos = sheep;
        g.animals[0].facing = (spot.pos - sheep).normalize();
        assert!(!spot.contains(sheep) && g.passable(Kind::Sheep, sheep));
        assert!(g.covered(pos));
        run(&mut g, 1., Vec2::ZERO, Vec2::ZERO);
        assert!(!g.cells[cell].cut(), "the sheep mows under the gulls");
        // The goat shoos them: now the sheep gets at the grass.
        g.animals[1].pos = spot.pos + Vec2::new(spot.r + 0.5, 0.);
        g.tick(DT, Vec2::ZERO, Vec2::ZERO);
        assert!(g.gulls[0].flight > 0. && !g.covered(pos));
        g.animals[1].pos = Vec2::new(-15., 8.);
        run(&mut g, 1., Vec2::ZERO, Vec2::ZERO);
        assert!(g.cells[cell].cut());
    }

    #[test]
    fn gulls_on_grass_until_their_grass_is_mown() {
        let mut g = garden_named("Der Seedeich");
        assert!(g.gulls_on_grass());
        for f in 0..g.gulls.len() {
            let spot = g.level().gulls[g.gulls[f].spot].spot;
            for c in g.cells.iter_mut() {
                if c.kind != CellKind::Flower && spot.contains(c.pos) {
                    c.bites = 0;
                }
            }
        }
        assert!(!g.gulls_on_grass());
    }

    #[test]
    fn shooed_gulls_dont_land_on_the_sheep() {
        let mut g = garden_named("Der Seedeich");
        let spots = &g.level().gulls;
        let s = (0..spots.len())
            .find(|&j| spots[j].spot.pos.distance(Vec2::new(13., -4.5)) < 0.1)
            .unwrap();
        let here = spots[g.gulls[0].spot].spot;
        let goat = here.pos + Vec2::new(here.r + 0.5, 0.);
        // Without the sheep there they would fly to that spot, the farthest from the goat.
        let taken: Vec<usize> = g.gulls.iter().map(|f| f.spot).collect();
        let far = |j: &usize| spots[*j].spot.pos.distance(goat);
        let farthest = (0..spots.len())
            .filter(|j| !taken.contains(j))
            .max_by(|a, b| far(a).total_cmp(&far(b)));
        assert_eq!(farthest, Some(s));
        g.animals[0].pos = spots[s].spot.pos;
        g.animals[1].pos = goat;
        g.tick(DT, Vec2::ZERO, Vec2::ZERO);
        let flock = g.gulls[0];
        assert!(flock.flight > 0. && flock.spot != s);
        let landing = spots[flock.spot].spot;
        assert!(landing.pos.distance(g.animals[0].pos) > landing.r + BODY_RADIUS);
    }

    #[test]
    fn the_sluice_drains_the_koog() {
        let mut g = garden_named("Der Koog");
        let koog = g.level().koogs[0].pos;
        let sluice = g.level().sluice.unwrap();
        assert!(!g.passable(Kind::Sheep, koog) && !g.open(Kind::Goat, koog, true));
        g.animals[1].pos = sluice + Vec2::new(0.8, 0.);
        assert_eq!(g.goat_action(), GoatAction::Open);
        g.command(Kind::Goat);
        assert!(g.drained && g.passable(Kind::Sheep, koog));
        assert_eq!(g.goat_action(), GoatAction::Jump);
    }

    #[test]
    fn a_flooded_koog_keeps_its_grass() {
        let mut g = garden_named("Der Koog");
        let koog = g.level().koogs[0];
        let shore = koog.pos.x - koog.half.x;
        // A lawn cell under the water just off the western shore.
        let cell = (0..g.cells.len())
            .filter(|&i| {
                let c = &g.cells[i];
                c.kind != CellKind::Flower && koog.contains(c.pos) && c.pos.x < shore + 1.
            })
            .min_by(|&a, &b| (g.cells[a].pos.y.abs()).total_cmp(&g.cells[b].pos.y.abs()))
            .unwrap();
        let pos = g.cells[cell].pos;
        // The sheep stands on dry land and looks into the koog: its mouth reaches the cell.
        let sheep = Vec2::new(shore - 0.3, pos.y);
        g.animals[0].pos = sheep;
        g.animals[0].facing = Vec2::X;
        assert!(g.passable(Kind::Sheep, sheep));
        assert!((sheep + Vec2::X * MUZZLE).distance(pos) < BITE);
        run(&mut g, 1., Vec2::ZERO, Vec2::ZERO);
        assert!(!g.cells[cell].cut(), "the sheep mows under water");
        // The goat opens the sluice: the koog runs dry and the sheep gets at the grass.
        g.animals[1].pos = g.level().sluice.unwrap() + Vec2::new(0.8, 0.);
        assert_eq!(g.goat_action(), GoatAction::Open);
        g.command(Kind::Goat);
        run(&mut g, 1., Vec2::ZERO, Vec2::ZERO);
        assert_eq!(g.animals[0].pos, sheep);
        assert!(g.cells[cell].cut());
    }

    #[test]
    fn the_goat_rolls_hay_bales_where_there_is_room() {
        let mut g = garden_named("Die Heuwiese");
        let bale = g.bales[0];
        // Standing at the bale and looking at it, the goat pushes instead of jumping.
        g.animals[1].pos = bale - Vec2::new(1.15, 0.);
        g.animals[1].facing = Vec2::X;
        assert_eq!(g.goat_action(), GoatAction::Push(0));
        g.command(Kind::Goat);
        assert_eq!(g.bales[0], bale + Vec2::X * BALE_STEP);
        assert_eq!((g.pushes, g.animals[1].jump_left), (1, 0.));
        // A bale doesn't roll into a fence.
        g.bales[0] = Vec2::new(-6., -1.);
        g.animals[1].pos = Vec2::new(-6., -2.2);
        g.animals[1].facing = Vec2::Y;
        g.command(Kind::Goat);
        assert_eq!((g.bales[0], g.pushes), (Vec2::new(-6., -1.), 1));
        // Looking away, the goat jumps.
        g.animals[1].facing = Vec2::NEG_Y;
        assert_eq!(g.goat_action(), GoatAction::Jump);
        // Both animals walk into a bale no further than its rim.
        g.animals[0].pos = Vec2::new(-8., -1.);
        run(&mut g, 2., Vec2::X, Vec2::ZERO);
        assert!(g.animals[0].pos.distance(g.bales[0]) > 0.55 + BALE_MARGIN - 0.02);
    }

    #[test]
    fn gusts_drive_the_animals_except_in_the_lee() {
        let mut g = garden_named("Der Föhnhang");
        let wind = g.level().wind.unwrap();
        assert_eq!(g.gust(), Gust::Calm);
        g.time = wind.period - wind.gust - 0.5;
        assert_eq!(g.gust(), Gust::Soon);
        g.time = wind.period - wind.gust;
        assert_eq!(g.gust(), Gust::Blowing);
        let (sheep, goat) = (g.animals[0].pos, g.animals[1].pos);
        assert!(!g.sheltered(sheep, wind.dir) && !g.sheltered(goat, wind.dir));
        let drift = |from: Vec2, to: Vec2| (to - from).dot(wind.dir);
        // A held lane breaks in the first gust.
        g.lane = Some(Vec2::NEG_X);
        g.tick(DT, Vec2::ZERO, Vec2::ZERO);
        assert_eq!(g.lane, None);
        // Both walk slowly across the wind, so it carries them off.
        let across = Vec2::new(-wind.dir.y, wind.dir.x) * 0.05;
        run(&mut g, 1., across, across);
        let (sheep_drift, goat_drift) = (
            drift(sheep, g.animals[0].pos),
            drift(goat, g.animals[1].pos),
        );
        assert!(sheep_drift > 1.5, "{sheep_drift}");
        assert!(goat_drift > 0.5 && goat_drift < sheep_drift, "{goat_drift}");
        // Downwind of a rock the gust doesn't reach.
        let rock = g
            .level()
            .blocks
            .iter()
            .find(|b| b.pos.x.abs() < 3.)
            .unwrap()
            .pos;
        let lee = rock + wind.dir * 2.;
        assert!(g.sheltered(lee, wind.dir));
        g.animals[0].pos = lee;
        g.time = wind.period - wind.gust;
        run(&mut g, 1., across, Vec2::ZERO);
        assert!(
            drift(lee, g.animals[0].pos).abs() < 0.01,
            "{}",
            g.animals[0].pos
        );
    }

    #[test]
    fn an_idle_animal_braces_against_the_foehn() {
        // Solo the animal not played stands where it was left, gusts or not.
        let mut g = garden_named("Die Gipfelalm");
        let spawns = (g.animals[0].pos, g.animals[1].pos);
        let wind = g.level().wind.unwrap();
        run(&mut g, 30., Vec2::ZERO, Vec2::ZERO);
        assert!(g.time > 3. * wind.period);
        assert!(
            g.animals[0].pos.distance(spawns.0) < 0.01,
            "{}",
            g.animals[0].pos
        );
        assert!(
            g.animals[1].pos.distance(spawns.1) < 0.01,
            "{}",
            g.animals[1].pos
        );
        assert_eq!(g.flowers_eaten, 0);
    }

    #[test]
    fn horns_and_muzzles_stay_clear_of_the_chalet_in_a_gust() {
        let mut g = garden_named("Der Föhnhang");
        let roof = g.level().roofs[0];
        let wind = g.level().wind.unwrap();
        let eave = roof.pos - Vec2::X * roof.half.x;
        let head_on = HEAD_OFFSET + HEAD_RADIUS;
        g.animals[1].pos = eave - Vec2::X * (head_on + 0.45);
        g.animals[1].facing = Vec2::X;
        g.time = wind.period - wind.gust;
        // A nudge too small to turn it, so the gust carries it head first to the eave.
        run(&mut g, 1., Vec2::ZERO, Vec2::Y * 0.05);
        assert_eq!(g.animals[1].facing, Vec2::X);
        let clearance = g.roof_distance(g.animals[1].pos);
        assert!(
            (head_on..head_on + 0.05).contains(&clearance),
            "{clearance}"
        );
        run(&mut g, 1.2, Vec2::ZERO, Vec2::X);
        assert!(g.roof_distance(g.animals[1].pos) >= head_on);
        assert!(g.animal_roof_clearance(eave - Vec2::X * 0.70, Vec2::Y) > 0.);
        assert!(!g.cow_clears_roof(eave - Vec2::X * 1.26, Vec2::X));
        assert!(g.cow_clears_roof(eave - Vec2::X * 1.26, Vec2::Y));
    }

    #[test]
    fn the_bell_calls_the_cows_once_the_bales_are_rolled_far_enough() {
        let mut g = garden_named("Die Gipfelalm");
        let bell = g.level().bell.unwrap();
        g.weeds.fill(0.);
        // The goat rolls a bale one cell south, out of the gap in the yard fence.
        let push_south = |g: &mut Garden, i: usize| {
            let from = g.bales[i];
            g.animals[1].pos = from + Vec2::Y * (g.level().bales[i].r + BALE_MARGIN + 0.3);
            g.animals[1].facing = Vec2::NEG_Y;
            assert_eq!(g.goat_action(), GoatAction::Push(i));
            g.command(Kind::Goat);
            let to = from + Vec2::NEG_Y * BALE_STEP;
            assert!(g.bales[i].distance(to) < 1e-4, "bale {i} at {}", g.bales[i]);
        };
        for i in [0, 1, 0, 1] {
            push_south(&mut g, i);
        }
        // Two cells out the bales still close the way to the stall: the cows stay and moo.
        g.animals[1].pos = bell - Vec2::new(0.8, 0.);
        assert_eq!(g.goat_action(), GoatAction::Ring);
        g.command(Kind::Goat);
        assert_eq!((g.rings, g.moos), (1, 1));
        assert!(g.tick(DT, Vec2::ZERO, Vec2::ZERO).moo.is_some());
        assert!(g.cows.iter().all(|c| c.called && !c.homing));
        // One cell more and they set off by themselves, without another ring.
        for i in [0, 1] {
            push_south(&mut g, i);
        }
        g.animals[1].pos = Vec2::new(-15., 10.);
        run(&mut g, 2., Vec2::ZERO, Vec2::ZERO);
        assert!(g.cows.iter().all(|c| c.homing && !c.called), "{:?}", g.cows);
        assert_eq!((g.rings, g.moos), (1, 1));
        run(&mut g, 120., Vec2::ZERO, Vec2::ZERO);
        let stall = g.level().stall.unwrap();
        for cow in &g.cows {
            assert!(cow.stabled, "{cow:?}");
            assert!(cow.pos.distance(stall) < 4., "{cow:?}");
        }
        // In the stall they are out of the way.
        g.animals[0].pos = g.cows[0].pos + Vec2::new(0.3, 0.);
        assert!(
            g.blockers(Kind::Sheep, 0., g.cows[0].pos, true)
                .iter()
                .all(|(id, _)| *id < 4000 || *id >= 5000)
        );
    }

    #[test]
    fn cows_walk_their_round() {
        let corners = vec![
            Vec2::new(-3., 1.),
            Vec2::new(-3., 4.),
            Vec2::new(-7., 4.),
            Vec2::new(-7., 1.),
        ];
        let mut g = with_cow(0, Vec2::new(-5., 1.), corners.clone());
        let mut visited = Vec::new();
        for _ in 0..(40. / DT) as usize {
            g.tick(DT, Vec2::ZERO, Vec2::ZERO);
            let cow = &g.cows[0];
            if let Some(i) = corners.iter().position(|c| c.distance(cow.pos) < 0.2)
                && visited.last() != Some(&i)
            {
                visited.push(i);
            }
            assert!(cow.speed <= COW_WALK + 0.01);
        }
        // One lap of 14 m takes under 13 s at a walk, plus a rest at each corner.
        assert_eq!(visited[..5], [0, 1, 2, 3, 0]);
        // Every exported stop of the second cow in the Kuhweg is usable.
        let kuhweg = levels().iter().position(|l| l.cows.len() == 3).unwrap();
        let g = Garden::new(kuhweg);
        assert_eq!(g.level().cows[1].round.len(), 5);
        assert_eq!(g.cows[1].round, g.level().cows[1].round);
        let route = &g.cows[1].round;
        for (&from, &to) in route.iter().zip(route.iter().cycle().skip(1)) {
            let steps = (from.distance(to) / 0.1).ceil() as usize;
            assert!((0..=steps).all(|n| g.cow_fits(from.lerp(to, n as f32 / steps as f32))));
        }
        // The walking cows fit at every stop; the third stands with its nose at the trough.
        assert!(
            g.cows[..2]
                .iter()
                .all(|c| c.round.iter().all(|&p| g.cow_fits(p)))
        );
        // A cow without a round stays where it is.
        let mut g = with_cow(0, Vec2::new(-5., 1.), vec![]);
        run(&mut g, 3., Vec2::ZERO, Vec2::ZERO);
        assert_eq!(g.cows[0].pos, Vec2::new(-5., 1.));
    }

    #[test]
    fn the_goat_scares_cows_off_for_a_while() {
        let spot = Vec2::new(-5., 1.);
        let mut g = with_cow(0, spot, vec![]);
        g.animals[1].pos = spot + Vec2::new(0., 1.3);
        let harvest = g.tick(DT, Vec2::ZERO, Vec2::ZERO);
        assert_eq!(harvest.moo, Some(spot));
        run(&mut g, 1., Vec2::ZERO, Vec2::ZERO);
        let cow = &g.cows[0];
        assert!(cow.scared > 0. && cow.pos.distance(spot) > 2., "{cow:?}");
        assert!(cow.pos.y < spot.y, "the cow runs away from the goat");
        // The goat leaves; the cow calms down and walks back to its spot.
        g.animals[1].pos = Vec2::new(6.5, -3.);
        run(&mut g, SCARE_SECONDS, Vec2::ZERO, Vec2::ZERO);
        assert_eq!(g.cows[0].scared, 0.);
        run(&mut g, 8., Vec2::ZERO, Vec2::ZERO);
        assert!(g.cows[0].pos.distance(spot) < 0.2, "{:?}", g.cows[0]);
    }

    #[test]
    fn a_startled_cow_shies_away_from_the_flowers() {
        // In the Kuhweg a goat west of the cow sends it trotting east, towards a gentian bed.
        let mut g = garden_named("Der Kuhweg");
        let spot = Vec2::new(6.2, 2.2);
        g.cows = vec![Cow::new(&CowPath {
            start: spot,
            facing: Vec2::X,
            round: vec![spot],
        })];
        let flowers: Vec<Vec2> = (g.cells.iter())
            .filter(|c| c.kind == CellKind::Flower)
            .map(|c| c.pos)
            .collect();
        assert!(flowers.iter().any(|f| f.distance(spot) < 2.));
        g.animals[1].pos = spot - Vec2::X * 1.6;
        assert!(g.tick(DT, Vec2::ZERO, Vec2::ZERO).moo.is_some());
        run(&mut g, SCARE_SECONDS + 0.5, Vec2::ZERO, Vec2::ZERO);
        let cow = &g.cows[0];
        assert_eq!(g.flowers_eaten, 0);
        assert!(
            flowers.iter().all(|f| f.distance(cow.pos) >= TRAMPLE),
            "{cow:?}"
        );
        // It did run, up to the edge of the bed.
        assert!(cow.pos.x > spot.x + 0.3, "{cow:?}");
    }

    #[test]
    fn cows_push_the_sheep_aside() {
        let mut g = with_cow(0, Vec2::new(-7., 2.), vec![Vec2::new(-2., 2.)]);
        g.animals[0].pos = Vec2::new(-5., 2.1);
        for _ in 0..(9. / DT) as usize {
            g.tick(DT, Vec2::ZERO, Vec2::ZERO);
            let gap = g.cows[0].pos.distance(g.animals[0].pos);
            assert!(
                gap >= COW_REACH - 0.02,
                "the sheep is inside the cow: {gap}"
            );
        }
        assert!(
            g.cows[0].pos.distance(Vec2::new(-2., 2.)) < 0.2,
            "the cow got through"
        );
        assert!((g.animals[0].pos.y - 2.).abs() > 0.8, "pushed aside");
        // The sheep can't walk into a standing cow either.
        let mut g = with_cow(0, Vec2::new(-3., 2.), vec![]);
        g.animals[0].pos = Vec2::new(-6., 2.);
        run(&mut g, 2., Vec2::X, Vec2::ZERO);
        assert!(g.animals[0].pos.distance(g.cows[0].pos) >= COW_REACH - 0.01);
    }

    #[test]
    fn cows_trample_flowers() {
        // The vicarage's flowerbed at (-4.8, 1.9) lies on the cow's way.
        let mut g = with_cow(1, Vec2::new(-8., 1.9), vec![Vec2::new(-1.5, 1.9)]);
        let mut trampled = None;
        for _ in 0..(8. / DT) as usize {
            trampled = trampled.or(g.tick(DT, Vec2::ZERO, Vec2::ZERO).flower);
        }
        assert!(g.flowers_eaten > 0 && trampled.is_some());
        assert!(!g.stars().clean);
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
    fn the_time_star_follows_the_clock() {
        let mut g = Garden::default();
        let par = g.level().par;
        // The clock shows whole seconds: up to just before the next one it still reads the par.
        g.time = par + 0.9;
        assert!(g.stars().fast);
        g.time = par + 1.;
        assert!(!g.stars().fast);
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

    #[test]
    fn click_routes_walk_round_the_flowerbeds() {
        let parish = Garden::new(1);
        assert_eq!(parish.level().name, "Der Pfarrgarten");
        let flowers: Vec<Vec2> = (parish.cells.iter())
            .filter(|c| c.kind == CellKind::Flower)
            .map(|c| c.pos)
            .collect();
        let clearance = |p: Vec2| (flowers.iter()).fold(f32::MAX, |d, f| d.min(f.distance(p)));
        // From the spawn past the first bed, and from right beside that bed across it.
        let bed = parish.level().flowers[0];
        let mut beside = bed.pos - Vec2::Y * bed.r;
        while clearance(beside) < 1. {
            beside.y -= 0.02;
        }
        let cases = [
            (parish.animals[0].pos, Vec2::new(-2., 3.)),
            (beside, bed.pos + Vec2::Y * (bed.r + 1.4)),
        ];
        for (start, target) in cases {
            assert!(clearance(target) > FLOWER_BERTH, "{target} lies at a bed");
            let walk = |plain: bool| {
                let mut g = Garden::new(1);
                g.animals[0].pos = start;
                g.animals[0].facing = Vec2::X;
                let route = if plain {
                    g.route_to(Kind::Sheep, target)
                } else {
                    g.walk_route(Kind::Sheep, target)
                };
                let done = follow(&mut g, route, 20., &|_| {});
                (done, g)
            };
            let (_, plain) = walk(true);
            assert!(
                plain.flowers_eaten > 0,
                "the plain route from {start} spares the bed"
            );
            let (done, g) = walk(false);
            let at = g.animals[0].pos;
            assert!(
                done && at.distance(target) < 0.2,
                "from {start}: stuck at {at}"
            );
            assert_eq!(g.flowers_eaten, 0, "from {start} to {target}");
        }
        // A click into the bed, and the goat, get the plain route.
        assert_eq!(
            parish.walk_route(Kind::Sheep, bed.pos),
            parish.route_to(Kind::Sheep, bed.pos)
        );
        let across = Vec2::new(-2., 3.);
        assert_eq!(
            parish.walk_route(Kind::Goat, across),
            parish.route_to(Kind::Goat, across)
        );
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
            // The goat may jump walls and narrow streams on its way, and opens the sluice.
            if let Some(sluice) = level.sluice {
                let (_, reach) = g.flood(Kind::Goat, g.animals[1].pos, true);
                let at = (0..grid.len())
                    .any(|id| reach[id] != usize::MAX && grid.point(id).distance(sluice) < 1.2);
                assert!(at, "{name}: the goat can't reach the sluice");
                g.drained = true;
            }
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
            // Bales get pushed out of the way; the bot test shows that they can be.
            g.bales.clear();
            // The sheep also gets where a seesaw sends it, and from there on.
            let reach = sheep_reach(&g, g.animals[0].pos);
            let sheep_reach: Vec<usize> = (0..grid.len())
                .map(|id| if reach[id] { id } else { usize::MAX })
                .collect();
            // The grass in the pens is the lambs' job, the thorny seams the goat's.
            let lawn = g
                .cells
                .iter()
                .filter(|c| c.kind != CellKind::Flower && !c.thorny);
            for cell in lawn.filter(|c| !g.in_pen(c.pos)) {
                let reachable = (0..grid.len()).any(|id| {
                    sheep_reach[id] != usize::MAX
                        && grid.point(id).distance(cell.pos) < MUZZLE + BITE - 0.05
                });
                assert!(reachable, "{name}: the sheep can't mow {:?}", cell.pos);
            }
            // The sheep gets close enough to call every lamb and to send them into every pen.
            let near = |spot: Vec2, reach: f32| {
                (0..grid.len()).any(|id| {
                    sheep_reach[id] != usize::MAX
                        && grid.point(id).distance(spot) < reach
                        && g.clear_between(grid.point(id), spot)
                })
            };
            for &lamb in &level.lambs {
                assert!(
                    near(lamb, LAMB_CALL - 0.3),
                    "{name}: no way to the lamb at {lamb:?}"
                );
            }
            for pen in &level.pens {
                assert!(
                    !pen.area.contains(pen.creep) && near(pen.creep, CREEP_REACH - 0.4),
                    "{name}: no way to the creep at {:?}",
                    pen.creep
                );
            }
            assert!(
                level.pens.is_empty() || !level.lambs.is_empty(),
                "{name}: a pen but no lambs"
            );
            summer_is_playable(&g, &goat_reach, &reach);
            // A seed spot no dandelion reaches, not even from seedling to seedling, would
            // never sprout.
            let mut sown: Vec<Vec2> = (level.weeds.iter())
                .filter(|w| w.kind == WeedKind::Dandelion && !w.seed)
                .map(|w| w.spot.pos)
                .collect();
            let mut seeds: Vec<Vec2> = (level.weeds.iter())
                .filter(|w| w.seed)
                .map(|w| w.spot.pos)
                .collect();
            while let Some(i) = (seeds.iter())
                .position(|seed| sown.iter().any(|from| from.distance(*seed) < SEED_REACH))
            {
                sown.push(seeds.swap_remove(i));
            }
            assert!(seeds.is_empty(), "{name}: no dandelion sows {seeds:?}");
        }
    }

    /// Grid points the sheep reaches from `start`, walking and flying from seesaws, with every
    /// gate open (someone can always stand on a plate) and the weeds and bales out of the way.
    fn sheep_reach(g: &Garden, start: Vec2) -> Vec<bool> {
        let grid = g.grid();
        let mut reach = vec![false; grid.len()];
        let mut starts = vec![start];
        let mut flown = Vec::new();
        while let Some(from) = starts.pop() {
            let (_, previous) = g.flood(Kind::Sheep, from, false);
            for id in 0..grid.len() {
                reach[id] |= previous[id] != usize::MAX;
            }
            for (s, seesaw) in g.level().seesaws.iter().enumerate() {
                for (e, end) in seesaw.ends().into_iter().enumerate() {
                    let stands = (0..grid.len())
                        .any(|id| reach[id] && grid.point(id).distance(end) < SEESAW_STAND - 0.1);
                    if stands && !flown.contains(&(s, e)) {
                        flown.push((s, e));
                        let goat_end = seesaw.ends()[1 - e];
                        starts.extend(g.landing(s, goat_end));
                    }
                }
            }
        }
        reach
    }

    /// What the summer needs on top: cherries the sheep gets to, trunks and seams the goat gets
    /// to, gates with plates both can stand on, and seesaws that never strand the sheep.
    fn summer_is_playable(g: &Garden, goat_reach: &[usize], sheep: &[bool]) {
        let level = g.level();
        let name = level.name;
        let grid = g.grid();
        let near = |reach: &dyn Fn(usize) -> bool, spot: Vec2, within: f32| {
            (0..grid.len()).any(|id| reach(id) && grid.point(id).distance(spot) < within)
        };
        let goat = |id: usize| goat_reach[id] != usize::MAX;
        let sheep = |id: usize| sheep[id];
        for cell in g.cells.iter().filter(|c| c.thorny) {
            assert!(
                near(&goat, cell.pos, GOAT_MUZZLE + GOAT_BITE - 0.05),
                "{name}: the goat can't trim {:?}",
                cell.pos
            );
        }
        for cherry in &g.cherries {
            assert!(
                near(&sheep, cherry.pos, MUZZLE + CHERRY_EAT - 0.05),
                "{name}: the sheep can't eat the cherry at {:?}",
                cherry.pos
            );
        }
        let mut things: Vec<Vec2> = level.bales.iter().map(|b| b.pos).collect();
        things.extend(
            level
                .swing_gates
                .iter()
                .flat_map(|g| g.plates.iter().map(|p| p.pos)),
        );
        things.extend(level.seesaws.iter().flat_map(|s| s.ends()));
        for (t, tree) in level.cherry_trees.iter().enumerate() {
            let trunk = level.trees[tree.tree];
            assert!(
                near(&goat, trunk.pos, trunk.r + SHAKE_REACH - 0.1),
                "{name}: the goat can't shake the tree at {:?}",
                trunk.pos
            );
            let kept = g.cherries.iter().filter(|c| c.tree == t).count();
            assert!(
                kept * 2 >= usize::from(tree.count),
                "{name}: tree {t} lost its cherries"
            );
            // The goat's button must not shake where it should push or jump.
            assert!(
                things.iter().all(|p| p.distance(trunk.pos) >= 3.),
                "{name}: the tree at {:?} is in the way",
                trunk.pos
            );
        }
        for gate in &level.swing_gates {
            let o = gate.opening;
            let long = if o.half.x > o.half.y {
                Vec2::X
            } else {
                Vec2::Y
            };
            for side in [-1., 1.] {
                let post = o.pos + long * side * (o.half.dot(long) + 0.1);
                assert!(
                    level.blocks.iter().any(|b| b.contains(post)),
                    "{name}: the gate at {:?} has no hedge beside it",
                    o.pos
                );
            }
            assert!(
                gate.plates
                    .iter()
                    .any(|p| (p.pos - o.pos).dot(gate.out) > 0.),
                "{name}: the gate at {:?} has no plate outside",
                o.pos
            );
            for plate in &gate.plates {
                assert!(
                    near(&sheep, plate.pos, plate.r - 0.1) && near(&goat, plate.pos, plate.r - 0.1),
                    "{name}: nobody gets onto the plate at {:?}",
                    plate.pos
                );
            }
        }
        // A hedge or wall ending right at the fence could be walked round along the fence.
        if level.world == crate::level::World::Sommer {
            let rects = level
                .blocks
                .iter()
                .chain(level.walls.iter().map(|w| &w.body));
            for r in rects {
                let (low, high) = (r.pos - r.half, r.pos + r.half);
                let flush = |a: f32, b: f32| (a - b).abs() < 0.05;
                assert!(
                    !(flush(low.x, -level.half.x)
                        || flush(high.x, level.half.x)
                        || flush(low.y, -level.half.y)
                        || flush(high.y, level.half.y)),
                    "{name}: the hedge at {:?} ends flush with the fence",
                    r.pos
                );
            }
        }
        for (s, seesaw) in level.seesaws.iter().enumerate() {
            assert!(
                (level.walls.iter()).any(|w| w.jumpable && w.body.contains(seesaw.pivot)),
                "{name}: the seesaw at {:?} lies on no low hedge",
                seesaw.pivot
            );
            for end in seesaw.ends() {
                assert!(
                    g.passable(Kind::Sheep, end) && near(&goat, end, 0.4),
                    "{name}: the seesaw end at {end:?} is out of reach"
                );
                let dir = (end - seesaw.pivot).normalize();
                let landing = g.landing(s, end);
                assert_eq!(
                    landing,
                    Some(end + dir * seesaw.reach),
                    "{name}: landing at {end:?}"
                );
                // No flight strands the sheep: from where it lands it gets back to the start.
                let back = sheep_reach(g, landing.unwrap());
                let home = g.animals[0].pos;
                assert!(
                    (0..grid.len()).any(|id| back[id] && grid.point(id).distance(home) < 0.5),
                    "{name}: a flight to {landing:?} strands the sheep"
                );
            }
        }
    }

    #[test]
    fn both_animals_can_reach_each_finished_picnic() {
        for (index, level) in levels().iter().enumerate() {
            let mut garden = Garden::new(index);
            // Finished means weeds eaten and bales rolled aside.
            garden.weeds.fill(0.);
            garden.bales.clear();
            // The parade and the two boat departures have their own cast.
            if level.picnic.is_none()
                && (level.gate.is_some() || level.quay.is_some() || level.raft.is_some())
            {
                continue;
            }
            let picnic = level
                .feast
                .or(level.mayfest)
                .or(level.picnic)
                .expect("a gathering place");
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
            // A garden finished at high water runs dry, so the crew still gets to the picnic
            // from the far side of a creek.
            if let Some(tide) = level.tide {
                garden.time = tide.period - tide.high + 1.;
                assert!(garden.high_tide());
                garden.finished = true;
                assert!(!garden.high_tide(), "{}: tide after the finish", level.name);
                for (kind, seat) in crate::meadow::PICNIC_SEATS {
                    let seat = picnic + seat;
                    assert_eq!(
                        garden.route_to(kind, seat).first(),
                        Some(&seat),
                        "{}: {kind:?} route at high water",
                        level.name
                    );
                }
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
        assert_eq!(harvest.flower, Some(flower));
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
        // The last bite, taken from the opposite side, sets the permanent lay of the stubble.
        g.animals[0].facing = Vec2::NEG_X;
        g.animals[0].pos = spot + Vec2::X * MUZZLE;
        run(&mut g, 0.5, Vec2::ZERO, Vec2::ZERO);
        assert!(g.cells[tall].cut());
        assert_eq!(g.cells[tall].cut_heading, 6);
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

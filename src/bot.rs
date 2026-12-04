//! The time bot: plays a garden with the real rules and controls, without a window, and measures
//! how long the job takes. `cargo run --release -- --bot` prints a table with a par time
//! suggestion for every garden.
//!
//! The goat opens a sluice first, walks to the nearest weed and eats it, jumping walls and
//! narrow streams on the way, then rolls the hay bales out of their passages (far enough for the
//! cows where there is a stall) and rings the bell for the cows. In co-op it then shoos the gulls
//! sitting nearest the sheep; solo it shoos the nearest flock sitting on grass whenever the sheep
//! has nothing else left to mow. The sheep heads for the nearest unmown cell not under gulls or
//! water and mows everything on its way. Before
//! that it fetches its lambs and takes them to the pens, whose grass is theirs. In summer the goat
//! shakes the cherry trees, trims the thorny seams and rolls bales onto plates; the sheep eats
//! cherries close by when its luck runs low. When one animal walks into a shut gate, the other
//! stands on a plate for it, and when the sheep has mown everything it can walk to, the goat sends
//! it over a hedge with a seesaw. It plays twice: solo (first the goat clears everything, then
//! the sheep mows, like one player switching once) and in co-op (both at the same time).

use crate::{
    garden::{
        BALE_MARGIN, BALE_STEP, BELL_REACH, CLEAN_PERCENT, CellKind, CherryState, Garden,
        GoatAction, Kind, LAMB_CALL, LambState, SEESAW_STAND, SHAKE_REACH,
    },
    level::{HALF, levels},
};
use bevy::math::Vec2;

const DT: f32 = 1. / 60.;
/// Game seconds before the bot gives up on a garden.
const LIMIT: f32 = 900.;
/// A target the sheep can't get to is left alone for this long.
const SKIP_SECONDS: f32 = 4.;
/// A patch where something sits in the way (gulls, a cow, water) is left alone longer.
const PATCH_SECONDS: f32 = 20.;
/// Holding a gate or sending the sheep over a hedge is given up after this long.
const ERRAND_SECONDS: f32 = 25.;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Style {
    Solo,
    Coop,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Report {
    /// When the job was done: weeds gone and the goal mown.
    pub goal: Option<f32>,
    /// When `CLEAN_PERCENT` was mown.
    pub clean: Option<f32>,
    pub flowers_eaten: usize,
}

/// Follows a route from `Garden::route_to`, which lists its points last-first.
#[derive(Default)]
struct Walker {
    points: Vec<Vec2>,
    target: Option<Vec2>,
    /// Seconds without getting closer to the next point while there was somewhere to go.
    stuck: f32,
    /// The closest it has come to the next point.
    best: f32,
}

impl Walker {
    fn go(&mut self, g: &Garden, kind: Kind, target: Vec2) {
        if self.target != Some(target) {
            self.target = Some(target);
            self.points = match kind {
                // Where gates are, the goat jumps round a shut one if it can.
                Kind::Goat if !g.level().swing_gates.is_empty() => {
                    let around = g.route_now(kind, target);
                    if around.first().is_some_and(|end| end.distance(target) < 0.3) {
                        around
                    } else {
                        g.leaping_route(target)
                    }
                }
                Kind::Goat => g.leaping_route(target),
                Kind::Sheep => g.route_to(kind, target),
            };
            self.stuck = 0.;
            self.best = f32::MAX;
        }
    }

    /// The direction to walk this step, or none once the route is done.
    fn step(&mut self, pos: Vec2) -> Vec2 {
        while let Some(&next) = self.points.last() {
            let distance = next.distance(pos);
            if distance < 0.14 {
                self.points.pop();
                self.best = f32::MAX;
            } else {
                // Sliding along whatever is in the way is no progress either.
                if distance < self.best - 0.02 {
                    self.best = distance;
                    self.stuck = 0.;
                } else {
                    self.stuck += DT;
                }
                return (next - pos).normalize();
            }
        }
        Vec2::ZERO
    }

    /// Like `go`, but around the gates that are shut right now.
    fn go_now(&mut self, g: &Garden, kind: Kind, target: Vec2) {
        if self.target != Some(target) {
            self.target = Some(target);
            self.points = g.route_now(kind, target);
            self.stuck = 0.;
            self.best = f32::MAX;
        }
    }

    fn reset(&mut self) {
        self.points.clear();
        self.target = None;
        self.stuck = 0.;
        self.best = f32::MAX;
    }
}

/// The goat's jobs, in turn: eat the weeds, roll the bales out of their passages, ring the bell.
#[derive(Default)]
struct Goat {
    walker: Walker,
    /// The bale it works on and which way it rolls it.
    plan: Option<(usize, Vec2)>,
    /// Bales it can't get at or can't move; it leaves them.
    given_up: Vec<usize>,
    /// When it last rang the bell, and how often.
    rang: Option<f32>,
    rings: u32,
    /// In co-op the goat keeps the gulls off the sheep's grass once its other jobs are done.
    herds: bool,
    /// Solo the goat shoos the gulls off the grass while the sheep has nothing else to mow.
    shoos: bool,
    /// Solo in the snow the player takes turns: the goat scrapes a batch free, the sheep mows it.
    scraping: bool,
    /// The snowed cell it is heading for, since when, and cells it couldn't get free.
    snow_cell: Option<usize>,
    snow_since: f32,
    snow_skip: Vec<(usize, f32)>,
    /// Cherry trees it gave up on, and the one it is heading for: since when and where to stand.
    shake_given_up: Vec<usize>,
    tree: Option<(usize, f32, Vec2)>,
    /// The thorny cell it trims towards, since when, and cells it couldn't get to.
    trim_cell: Option<usize>,
    trim_since: f32,
    trim_skip: Vec<(usize, f32)>,
    /// Bales it rolls onto a plate, so that gate stays open.
    to_plate: Vec<usize>,
}

/// So many scraped cells are a batch worth switching to the sheep for.
const SNOW_BATCH: usize = 60;

/// How many cells the goat rolls a bale out of its passage: two make room for the animals, the
/// cows on their way to the stall need three.
fn clear_cells(g: &Garden) -> f32 {
    if g.level().stall.is_some() { 3. } else { 2. }
}

impl Goat {
    fn bale_done(&self, g: &Garden, i: usize) -> bool {
        let far = BALE_STEP * (clear_cells(g) - 0.5);
        let rolled = g.bales[i].distance(g.level().bales[i].pos) > far;
        self.given_up.contains(&i) || on_plate(g, i) || (rolled && !self.to_plate.contains(&i))
    }

    /// Cherry trees still to shake.
    fn trees_left(&self, g: &Garden) -> bool {
        (0..g.level().cherry_trees.len())
            .any(|t| !self.shake_given_up.contains(&t) && hanging(g, t))
    }

    /// Thorny tufts still to trim.
    fn seams_left(&self, g: &Garden) -> bool {
        (0..g.cells.len()).any(|i| {
            let c = &g.cells[i];
            c.thorny && !c.cut() && !self.trim_skip.iter().any(|(s, _)| *s == i)
        })
    }

    fn bell_done(&self, g: &Garden) -> bool {
        let level = g.level();
        level.bell.is_none()
            || level.stall.is_none()
            || self.rings >= 4
            || g.cows.iter().all(|c| c.stabled || c.homing)
    }

    /// Still work to do before the sheep has the pasture to itself.
    fn busy(&self, g: &Garden) -> bool {
        (g.level().sluice.is_some() && !g.drained)
            || !g.weeds_cleared()
            || (0..g.bales.len()).any(|i| !self.bale_done(g, i))
            || !self.bell_done(g)
            || self.scraping
            || self.trees_left(g)
            || self.seams_left(g)
    }

    /// Whose turn it is in the snow: the goat's while the sheep has nothing it can mow, the
    /// sheep's once a batch is scraped or the snow is gone.
    fn take_turns(&mut self, g: &Garden, sheep: &Sheep) {
        let free = |i: &usize| {
            let c = &g.cells[*i];
            c.kind != CellKind::Flower && !c.cut() && !c.snow
        };
        let waiting = |i: &usize| sheep.skip.iter().any(|(c, _)| c == i);
        let (free, to_mow) = (
            (0..g.cells.len()).filter(free).count(),
            (0..g.cells.len())
                .filter(free)
                .filter(|i| !waiting(i))
                .count(),
        );
        // Without snowfall the goat scrapes everything in one go.
        let batch = g.level().snowfall.is_some() && free >= SNOW_BATCH;
        if g.snow_left() == 0 || batch {
            self.scraping = false;
        } else if to_mow == 0 {
            self.scraping = true;
        }
    }
}

/// A bale lies on a plate and holds its gate open.
fn on_plate(g: &Garden, i: usize) -> bool {
    let gates = &g.level().swing_gates;
    (gates.iter()).any(|gate| gate.plates.iter().any(|p| p.contains(g.bales[i])))
}

/// Cherries still hang on tree `t`.
fn hanging(g: &Garden, t: usize) -> bool {
    (g.cherries.iter()).any(|c| c.tree == t && c.state == CherryState::Hanging)
}

/// A way to roll bale `i` straight onto a plate in at most four pushes, from a side the goat can
/// get to.
fn plate_way(g: &Garden, i: usize) -> Option<Vec2> {
    let b = g.bales[i];
    let plates: Vec<_> = (g.level().swing_gates.iter())
        .flat_map(|gate| gate.plates.iter().copied())
        .collect();
    [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y]
        .into_iter()
        .find(|&dir| {
            let lands = (1..=4).any(|k| {
                let end = b + dir * k as f32 * BALE_STEP;
                plates.iter().any(|p| p.pos.distance(end) < p.r - 0.05)
                    && (1..=k).all(|j| g.bale_fits(i, b + dir * j as f32 * BALE_STEP))
            });
            let at = stand(g, i, dir);
            lands
                && g.leaping_route(at)
                    .first()
                    .is_some_and(|end| end.distance(at) < 0.3)
        })
}

/// Walks the goat towards `target` along a route it may jump on.
fn goat_walk(g: &Garden, walker: &mut Walker, target: Vec2) -> (Vec2, bool) {
    let pos = g.animals[Kind::Goat.index()].pos;
    walker.go(g, Kind::Goat, target);
    let mut step = walker.step(pos);
    if step == Vec2::ZERO {
        // The route ended short of the target: walk straight on.
        step = (target - pos).normalize_or_zero();
    }
    (step, g.jump_ahead(pos, step))
}

/// Where to stand to roll bale `i` along `dir`.
fn stand(g: &Garden, i: usize, dir: Vec2) -> Vec2 {
    g.bales[i] - dir * (g.level().bales[i].r + BALE_MARGIN + 0.3)
}

/// A way to roll bale `i` clear by `clear_cells`, from a side the goat can get to: the nearest
/// one.
fn push_way(g: &Garden, i: usize) -> Option<Vec2> {
    let goat = g.animals[Kind::Goat.index()].pos;
    let b = g.bales[i];
    let cells = clear_cells(g) as usize;
    [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y]
        .into_iter()
        .filter(|&dir| (1..=cells).all(|k| g.bale_fits(i, b + dir * k as f32 * BALE_STEP)))
        .filter(|&dir| {
            let at = stand(g, i, dir);
            g.leaping_route(at)
                .first()
                .is_some_and(|end| end.distance(at) < 0.3)
        })
        .min_by(|&a, &b| {
            stand(g, i, a)
                .distance(goat)
                .total_cmp(&stand(g, i, b).distance(goat))
        })
}

/// The goat's direction this step, and whether it presses its button (jump, push or ring).
fn goat_input(g: &Garden, goat: &mut Goat) -> (Vec2, bool) {
    let pos = g.animals[Kind::Goat.index()].pos;
    let level = g.level();
    // The sluice first: the koog may hide weeds and grass.
    if !g.drained
        && let Some(sluice) = level.sluice
    {
        if g.goat_action() == GoatAction::Open {
            return (Vec2::ZERO, true);
        }
        return goat_walk(g, &mut goat.walker, sluice);
    }
    let weed = level
        .weeds
        .iter()
        .zip(&g.weeds)
        .filter(|(_, left)| **left > 0.)
        .min_by(|(a, _), (b, _)| {
            a.spot
                .pos
                .distance(pos)
                .total_cmp(&b.spot.pos.distance(pos))
        });
    if let Some((weed, _)) = weed {
        // Close enough: the goat eats by itself, it only has to stand still.
        if weed.spot.pos.distance(pos) < weed.reach * 0.8 {
            goat.walker.reset();
            return (Vec2::ZERO, false);
        }
        return goat_walk(g, &mut goat.walker, weed.spot.pos);
    }
    if let Some(step) = roll(g, goat) {
        return step;
    }
    if !goat.bell_done(g)
        && let Some(bell) = level.bell
    {
        if goat.rang.is_some_and(|t| g.time - t < 4.) {
            // Give the cows a moment to set off.
            return (Vec2::ZERO, false);
        }
        if pos.distance(bell) < BELL_REACH * 0.7 && g.goat_action() == GoatAction::Ring {
            goat.rang = Some(g.time);
            goat.rings += 1;
            return (Vec2::ZERO, true);
        }
        return goat_walk(g, &mut goat.walker, bell);
    }
    if let Some(step) = shake(g, goat) {
        return step;
    }
    if let Some(step) = trim(g, goat) {
        return step;
    }
    // Scrape on from where it stands, drifting towards the sheep: in co-op all the time, solo
    // while it is the goat's turn.
    let sheep = g.animals[Kind::Sheep.index()].pos;
    if goat.herds || goat.scraping {
        // It keeps to one cell until that is free, so its route isn't planned anew every step.
        goat.snow_skip.retain(|(_, until)| *until > g.time);
        if let Some(cell) = goat.snow_cell
            && g.cells[cell].snow
            && g.time - goat.snow_since > 6.
        {
            // It can't get at this one: try it again later.
            goat.snow_skip.push((cell, g.time + PATCH_SECONDS));
            goat.snow_cell = None;
        }
        if goat.snow_cell.is_none_or(|i| !g.cells[i].snow) {
            let far = |i: &usize| {
                let c = g.cells[*i].pos;
                c.distance(pos) + 0.3 * c.distance(sheep)
            };
            goat.snow_cell = (0..g.cells.len())
                .filter(|&i| g.cells[i].snow && !goat.snow_skip.iter().any(|(c, _)| *c == i))
                .min_by(|a, b| far(a).total_cmp(&far(b)));
            goat.snow_since = g.time;
        }
        if let Some(cell) = goat.snow_cell {
            return goat_walk(g, &mut goat.walker, g.cells[cell].pos);
        }
    }
    // In co-op shoo the sitting gulls closest to the sheep.
    let near_sheep = (g.gulls.iter())
        .filter(|f| f.flight <= 0.)
        .map(|f| level.gulls[f.spot].spot.pos)
        .filter(|spot| spot.distance(sheep) < 8.)
        .min_by(|a, b| a.distance(sheep).total_cmp(&b.distance(sheep)));
    if goat.herds
        && let Some(spot) = near_sheep
    {
        return goat_walk(g, &mut goat.walker, spot);
    }
    // Solo shoo the nearest flock that sits on grass, once the sheep has mown everything else.
    if goat.shoos
        && let Some(spot) = (0..g.gulls.len())
            .filter(|&i| g.flock_on_grass(i))
            .map(|i| level.gulls[g.gulls[i].spot].spot.pos)
            .min_by(|a, b| a.distance(pos).total_cmp(&b.distance(pos)))
    {
        return goat_walk(g, &mut goat.walker, spot);
    }
    goat.walker.reset();
    (Vec2::ZERO, false)
}

/// Shakes the next cherry tree: the nearest to the goat, in co-op the nearest to the sheep.
fn shake(g: &Garden, goat: &mut Goat) -> Option<(Vec2, bool)> {
    let level = g.level();
    let pos = g.animals[Kind::Goat.index()].pos;
    if goat.tree.is_some_and(|(t, _, _)| !hanging(g, t)) {
        goat.tree = None;
    }
    if goat.tree.is_none() {
        let from = if goat.herds {
            g.animals[Kind::Sheep.index()].pos
        } else {
            pos
        };
        let trunk = |t: usize| level.trees[level.cherry_trees[t].tree];
        let t = (0..level.cherry_trees.len())
            .filter(|&t| hanging(g, t) && !goat.shake_given_up.contains(&t))
            .min_by(|&a, &b| {
                (trunk(a).pos.distance(from)).total_cmp(&trunk(b).pos.distance(from))
            })?;
        let away = (pos - trunk(t).pos).normalize_or(Vec2::X);
        goat.tree = Some((t, g.time, trunk(t).pos + away * (trunk(t).r + 0.6)));
        // A walker stuck on the last job says nothing about this tree.
        goat.walker.reset();
    }
    let (t, since, at) = goat.tree?;
    if g.goat_action() == GoatAction::Shake(t) {
        return Some((Vec2::ZERO, true));
    }
    if g.time - since > 8. || goat.walker.stuck > 2. {
        goat.shake_given_up.push(t);
        goat.tree = None;
        goat.walker.reset();
        return None;
    }
    let trunk = level.trees[level.cherry_trees[t].tree];
    if pos.distance(trunk.pos) < trunk.r + SHAKE_REACH - 0.1 {
        // There: turn to the trunk.
        goat.walker.reset();
        return Some(((trunk.pos - pos).normalize_or_zero(), false));
    }
    Some(goat_walk(g, &mut goat.walker, at))
}

/// Trims the thorny seams, one cell after another, from where the goat is towards the sheep.
fn trim(g: &Garden, goat: &mut Goat) -> Option<(Vec2, bool)> {
    if g.level().roses.is_empty() {
        return None;
    }
    let pos = g.animals[Kind::Goat.index()].pos;
    let sheep = g.animals[Kind::Sheep.index()].pos;
    goat.trim_skip.retain(|(_, until)| *until > g.time);
    if let Some(c) = goat.trim_cell
        && !g.cells[c].cut()
        && g.time - goat.trim_since > 6.
    {
        goat.trim_skip.push((c, g.time + PATCH_SECONDS));
        goat.trim_cell = None;
    }
    if goat.trim_cell.is_none_or(|c| g.cells[c].cut()) {
        let far = |i: &usize| {
            let c = g.cells[*i].pos;
            c.distance(pos) + 0.3 * c.distance(sheep)
        };
        goat.trim_cell = (0..g.cells.len())
            .filter(|&i| g.cells[i].thorny && !g.cells[i].cut())
            .filter(|i| !goat.trim_skip.iter().any(|(c, _)| c == i))
            .min_by(|a, b| far(a).total_cmp(&far(b)));
        goat.trim_since = g.time;
    }
    let cell = goat.trim_cell?;
    Some(goat_walk(g, &mut goat.walker, g.cells[cell].pos))
}

/// Rolls the next bale out of its passage, if one is left.
fn roll(g: &Garden, goat: &mut Goat) -> Option<(Vec2, bool)> {
    let pos = g.animals[Kind::Goat.index()].pos;
    if goat.plan.is_some_and(|(i, _)| goat.bale_done(g, i)) {
        goat.plan = None;
    }
    if goat.plan.is_none() {
        let mut todo: Vec<usize> = (0..g.bales.len())
            .filter(|&i| !goat.bale_done(g, i))
            .collect();
        todo.sort_by(|&a, &b| {
            g.bales[a]
                .distance(pos)
                .total_cmp(&g.bales[b].distance(pos))
        });
        // A bale that fits onto a plate goes there; it holds the gate for good.
        let plated = todo
            .iter()
            .find_map(|&i| plate_way(g, i).map(|dir| (i, dir)));
        if let Some((i, _)) = plated
            && !goat.to_plate.contains(&i)
        {
            goat.to_plate.push(i);
        }
        goat.plan = plated.or_else(|| {
            todo.iter()
                .find_map(|&i| push_way(g, i).map(|dir| (i, dir)))
        });
        if goat.plan.is_none() {
            // Nothing the goat can get at now: leave the rest.
            goat.given_up.extend(todo);
            return None;
        }
    }
    let (i, dir) = goat.plan?;
    let to_bale = g.bales[i] - pos;
    let reach = g.level().bales[i].r + BALE_MARGIN + 0.5;
    if to_bale.length() < reach && to_bale.normalize_or_zero().dot(dir) > 0.9 {
        // Behind the bale: lean into it and push once it looks at it.
        let push = g.goat_action() == GoatAction::Push(i)
            && g.animals[Kind::Goat.index()].facing.dot(dir) > 0.9;
        return Some((dir, push));
    }
    let step = goat_walk(g, &mut goat.walker, stand(g, i, dir));
    if goat.walker.stuck > 2. {
        goat.given_up.push(i);
        goat.plan = None;
    }
    Some(step)
}

struct Sheep {
    walker: Walker,
    cell: Option<usize>,
    /// Cells left alone until the given time.
    skip: Vec<(usize, f32)>,
    waited: f32,
    /// Lambs and creeps it couldn't get to, left alone until the given time.
    errand_skip: Vec<(Vec2, f32)>,
    /// The cherry it walks to and since when, and cherries it couldn't get to.
    cherry: Option<(Vec2, f32)>,
    cherry_skip: Vec<(Vec2, f32)>,
}

impl Sheep {
    /// Leaves the patch around `target` alone for a while.
    fn skip_patch(&mut self, g: &Garden, target: Vec2) {
        let until = g.time + PATCH_SECONDS;
        let patch = (0..g.cells.len())
            .filter(|&i| !g.cells[i].cut() && g.cells[i].pos.distance(target) < 1.8);
        self.skip.extend(patch.map(|i| (i, until)));
        self.cell = None;
    }
}

/// One animal waits at a shut gate while the other stands on a plate.
struct Door {
    gate: usize,
    mover: Kind,
    plate: Vec2,
    since: f32,
    walker: Walker,
}

/// The sheep waits on one end of a seesaw for the goat to jump onto the other end.
struct Launch {
    seesaw: usize,
    sheep_end: Vec2,
    goat_end: Vec2,
    target: Vec2,
    since: f32,
    flying: bool,
    sheep_walker: Walker,
    goat_walker: Walker,
}

/// A shut gate a few metres ahead on the route of an animal walking into its room.
fn gate_ahead(g: &Garden, kind: Kind, walker: &Walker) -> Option<usize> {
    let pos = g.animals[kind.index()].pos;
    let next = *walker.points.last()?;
    let gates = &g.level().swing_gates;
    let steps = (pos.distance(next) / 0.1).ceil().max(1.) as usize;
    (0..=steps)
        .map(|s| pos.lerp(next, s as f32 / steps as f32))
        .take_while(|p| p.distance(pos) < 4.)
        .find_map(|p| {
            (0..gates.len()).find(|&i| {
                gates[i].opening.contains(p)
                    && (next - pos).dot(gates[i].out) < 0.
                    && !g.swing_gate_open(i)
            })
        })
}

/// The plate the helper should stand on: one inside if it is in the room already, else the
/// nearest outside plate it can walk to without a shut gate.
fn helper_plate(g: &Garden, helper: Kind, gate: usize) -> Option<Vec2> {
    let gate = &g.level().swing_gates[gate];
    let pos = g.animals[helper.index()].pos;
    let reachable = |p: Vec2| {
        g.route_now(helper, p)
            .first()
            .is_some_and(|end| end.distance(p) < 0.3)
    };
    let inside = |p: Vec2| (p - gate.opening.pos).dot(gate.out) < 0.;
    let nearest = |a: &Vec2, b: &Vec2| a.distance(pos).total_cmp(&b.distance(pos));
    let plates = gate.plates.iter().map(|p| p.pos);
    let inner = (plates.clone())
        .filter(|&p| inside(p) && inside(pos))
        .filter(|&p| reachable(p))
        .min_by(nearest);
    inner.or_else(|| {
        plates
            .filter(|&p| !inside(p) && reachable(p))
            .min_by(nearest)
    })
}

/// When the moving animal is about to walk into a shut gate, the other one goes to a plate.
fn find_door(g: &Garden, goat: &Goat, sheep: &Sheep, coop: bool, goat_busy: bool) -> Option<Door> {
    if g.level().swing_gates.is_empty() {
        return None;
    }
    let movers = match (coop, goat_busy) {
        (true, _) => vec![(Kind::Sheep, &sheep.walker), (Kind::Goat, &goat.walker)],
        (false, true) => vec![(Kind::Goat, &goat.walker)],
        (false, false) => vec![(Kind::Sheep, &sheep.walker)],
    };
    movers.into_iter().find_map(|(mover, walker)| {
        let gate = gate_ahead(g, mover, walker)?;
        let plate = helper_plate(g, mover.other(), gate)?;
        Some(Door {
            gate,
            mover,
            plate,
            since: 0.,
            walker: Walker::default(),
        })
    })
}

/// A seesaw that sends the sheep to where it can mow `target`, from an end it can walk to.
fn plan_launch(g: &Garden, target: usize) -> Option<Launch> {
    let pos = g.animals[Kind::Sheep.index()].pos;
    let goal = g.cells[target].pos;
    let level = g.level();
    (0..level.seesaws.len())
        .flat_map(|s| [(s, 0), (s, 1)])
        .filter_map(|(s, e)| {
            let ends = level.seesaws[s].ends();
            let (sheep_end, goat_end) = (ends[e], ends[1 - e]);
            let walks = (g.route_to(Kind::Sheep, sheep_end).first())
                .is_some_and(|end| end.distance(sheep_end) < 0.3);
            let landing = g.landing(s, goat_end).filter(|_| walks)?;
            g.sheep_mows_from(landing)[target].then_some(Launch {
                seesaw: s,
                sheep_end,
                goat_end,
                target: goal,
                since: 0.,
                flying: false,
                sheep_walker: Walker::default(),
                goat_walker: Walker::default(),
            })
        })
        .min_by(|a, b| {
            let cost = |l: &Launch| {
                let landing = g.landing(l.seesaw, l.goat_end).unwrap_or(l.goat_end);
                pos.distance(l.sheep_end) + landing.distance(goal)
            };
            cost(a).total_cmp(&cost(b))
        })
}

/// The sheep walks onto its end and waits; the goat walks to the other end and jumps once the
/// sheep stands. Solo the goat sets off only when the sheep is there, like one player switching.
fn launch_steps(g: &Garden, l: &mut Launch, coop: bool) -> (Vec2, Vec2, bool) {
    let sheep = g.animals[Kind::Sheep.index()].pos;
    let goat = g.animals[Kind::Goat.index()].pos;
    let there = sheep.distance(l.sheep_end) < 0.3;
    let sheep_step = if there {
        Vec2::ZERO
    } else {
        l.sheep_walker.go(g, Kind::Sheep, l.sheep_end);
        let step = l.sheep_walker.step(sheep);
        if step == Vec2::ZERO {
            (l.sheep_end - sheep).normalize_or_zero()
        } else {
            step
        }
    };
    if !coop && !there {
        return (sheep_step, Vec2::ZERO, false);
    }
    if goat.distance(l.goat_end) < 0.3 {
        let ready = sheep.distance(l.sheep_end) < SEESAW_STAND - 0.15
            && g.animals[Kind::Goat.index()].jump_left == 0.
            && g.goat_action() == GoatAction::Jump;
        return (sheep_step, Vec2::ZERO, ready);
    }
    let (step, jump) = goat_walk(g, &mut l.goat_walker, l.goat_end);
    (sheep_step, step, jump)
}

/// Walks to a cherry close by when the luck runs low.
fn cherry_errand(g: &Garden, s: &mut Sheep) -> Option<Vec2> {
    let pos = g.animals[Kind::Sheep.index()].pos;
    s.cherry_skip.retain(|(_, until)| *until > g.time);
    if let Some((cherry, since)) = s.cherry {
        let lying = g.cherries_lying().any(|c| c.pos == cherry);
        if !lying || g.time - since > 4. {
            if lying {
                s.cherry_skip.push((cherry, g.time + PATCH_SECONDS));
            }
            s.cherry = None;
            s.walker.reset();
        }
    }
    if s.cherry.is_none() && g.glee < 3. {
        let skipped = |c: Vec2| s.cherry_skip.iter().any(|(p, _)| *p == c);
        let near: Vec<Vec2> = (g.cherries_lying().map(|c| c.pos))
            .filter(|c| c.distance(pos) < 6. && !skipped(*c))
            .collect();
        for cherry in near {
            let walks = (g.route_to(Kind::Sheep, cherry).first())
                .is_some_and(|end| end.distance(cherry) < 0.3);
            if walks {
                s.cherry = Some((cherry, g.time));
                s.cell = None;
                s.walker.reset();
                break;
            }
            s.cherry_skip.push((cherry, g.time + PATCH_SECONDS));
        }
    }
    let (cherry, _) = s.cherry?;
    s.walker.go(g, Kind::Sheep, cherry);
    Some(s.walker.step(pos))
}

/// Where the sheep goes for its lambs before it mows on: to the nearest one waiting, then with
/// the flock to the creep of a pen with grass left.
fn flock_errand(g: &Garden, s: &Sheep) -> Option<Vec2> {
    let pos = g.animals[Kind::Sheep.index()].pos;
    let level = g.level();
    let open = |spot: &Vec2| !s.errand_skip.iter().any(|(p, _)| p == spot);
    let nearest = |a: &Vec2, b: &Vec2| a.distance(pos).total_cmp(&b.distance(pos));
    let waiting = g.lambs.iter().filter(|l| l.state == LambState::Waiting);
    let lamb = waiting.map(|l| l.pos).filter(open).min_by(nearest);
    let flock = (g.lambs.iter()).any(|l| matches!(l.state, LambState::Following(_)));
    let pens = (0..level.pens.len()).filter(|&p| flock && g.pen_left(p) > 0);
    lamb.or_else(|| {
        pens.map(|p| level.pens[p].creep)
            .filter(open)
            .min_by(nearest)
    })
}

fn sheep_input(g: &Garden, s: &mut Sheep, launch: &mut Option<Launch>) -> Vec2 {
    let pos = g.animals[Kind::Sheep.index()].pos;
    s.skip.retain(|(_, until)| *until > g.time);
    s.errand_skip.retain(|(_, until)| *until > g.time);
    if let Some(spot) = flock_errand(g, s) {
        s.cell = None;
        s.walker.go(g, Kind::Sheep, spot);
        let end = s.walker.points.first().copied();
        let step = s.walker.step(pos);
        // Something is in the way (a dandelion, a hedge): mow on and try again later.
        let short = end.is_some_and(|end| end.distance(spot) > LAMB_CALL * 0.6);
        if short || s.walker.stuck > 1. || step == Vec2::ZERO {
            s.errand_skip.push((spot, g.time + PATCH_SECONDS));
            s.walker.reset();
        }
        return step;
    }
    if let Some(step) = cherry_errand(g, s) {
        return step;
    }
    let done = |i: usize| g.cells[i].cut();
    if s.cell.is_none_or(done) {
        let candidates = (0..g.cells.len())
            .filter(|&i| g.cells[i].kind != CellKind::Flower && !done(i) && !g.cells[i].snow)
            // The grass in the pens is the lambs', the thorny seams the goat's. Under gulls or
            // water it can't get at the grass, not even from the rim.
            .filter(|&i| !g.in_pen(g.cells[i].pos) && !g.cells[i].thorny)
            .filter(|&i| !g.covered(g.cells[i].pos))
            .filter(|i| !s.skip.iter().any(|(c, _)| c == i));
        let nearest = |a: &usize, b: &usize| {
            (g.cells[*a].pos.distance(pos)).total_cmp(&g.cells[*b].pos.distance(pos))
        };
        s.cell = if g.level().seesaws.is_empty() {
            candidates.min_by(nearest)
        } else {
            // Over a hedge only a seesaw helps: first mow everything the sheep can walk to.
            let here = g.sheep_mows_from(pos);
            let all: Vec<usize> = candidates.collect();
            let local = all.iter().copied().filter(|&i| here[i]).min_by(nearest);
            if local.is_none()
                && let Some(far) = all.iter().copied().min_by(nearest)
            {
                *launch = plan_launch(g, far);
                if launch.is_some() {
                    return Vec2::ZERO;
                }
                Some(far)
            } else {
                local
            }
        };
        s.walker.reset();
        s.waited = 0.;
    }
    let Some(cell) = s.cell else {
        return Vec2::ZERO;
    };
    let target = g.cells[cell].pos;
    s.walker.go(g, Kind::Sheep, target);
    // A route that ends far from the cell means it can't be reached right now.
    let unreachable = s
        .walker
        .points
        .first()
        .is_some_and(|end| end.distance(target) > 0.6);
    let step = s.walker.step(pos);
    if step == Vec2::ZERO {
        // Arrived: tall grass needs a moment for its second bite.
        s.waited += DT;
    }
    if unreachable || s.walker.stuck > 1. {
        // Something sits there (gulls, a cow, water): leave the whole patch for a while.
        s.skip_patch(g, target);
    } else if s.waited > 1.2 {
        s.skip.push((cell, g.time + SKIP_SECONDS));
        s.cell = None;
    }
    step
}

/// Plays one garden until `CLEAN_PERCENT` is mown or the time runs out.
pub fn play(level: usize, style: Style) -> Report {
    play_out(level, style).0
}

/// Like `play`, and hands back the garden as the bot left it.
fn play_out(level: usize, style: Style) -> (Report, Garden) {
    let mut g = Garden::new(level);
    let mut report = Report::default();
    let mut goat = Goat {
        herds: style == Style::Coop,
        ..Goat::default()
    };
    let mut sheep = Sheep {
        walker: Walker::default(),
        cell: None,
        skip: Vec::new(),
        waited: 0.,
        errand_skip: Vec::new(),
        cherry: None,
        cherry_skip: Vec::new(),
    };
    let coop = style == Style::Coop;
    let mut door: Option<Door> = None;
    let mut launch: Option<Launch> = None;
    while g.time < LIMIT && !g.finished {
        goat.take_turns(&g, &sheep);
        let goat_busy = goat.busy(&g);
        let (goat_step, press, sheep_step);
        if let Some(l) = launch.as_mut() {
            l.since += DT;
            if g.flight.is_some() {
                l.flying = true;
            }
            if g.flight.is_none() && (l.flying || l.since > ERRAND_SECONDS) {
                // Landed, or it didn't work out: carry on from where the sheep is.
                if !l.flying {
                    sheep.skip_patch(&g, l.target);
                }
                launch = None;
                sheep.walker.reset();
                sheep.cell = None;
                goat.walker.reset();
                (sheep_step, goat_step, press) = (Vec2::ZERO, Vec2::ZERO, false);
            } else if g.flight.is_some() {
                (sheep_step, goat_step, press) = (Vec2::ZERO, Vec2::ZERO, false);
            } else {
                (sheep_step, goat_step, press) = launch_steps(&g, l, coop);
            }
        } else {
            if door.is_none() {
                door = find_door(&g, &goat, &sheep, coop, goat_busy);
            }
            if let Some(d) = door.as_mut() {
                d.since += DT;
                let gate = &g.level().swing_gates[d.gate];
                let mover = g.animals[d.mover.index()].pos;
                let depth = gate.opening.half.dot(gate.out.abs()) + 1.;
                let through = (mover - gate.opening.pos).dot(gate.out) < -depth;
                if through || d.since > ERRAND_SECONDS {
                    if !through
                        && d.mover == Kind::Sheep
                        && let Some(cell) = sheep.cell
                    {
                        sheep.skip_patch(&g, g.cells[cell].pos);
                    }
                    door = None;
                    goat.walker.reset();
                    sheep.walker.reset();
                }
            }
            match door.as_mut() {
                Some(d) => {
                    // The helper goes to its plate around the shut gates and stands there.
                    let helper = d.mover.other();
                    let at = g.animals[helper.index()].pos;
                    let help = if at.distance(d.plate) < 0.25 {
                        Vec2::ZERO
                    } else {
                        d.walker.go_now(&g, helper, d.plate);
                        let step = d.walker.step(at);
                        if step == Vec2::ZERO {
                            (d.plate - at).normalize_or_zero()
                        } else {
                            step
                        }
                    };
                    // The mover waits at the gate until it opens; solo it waits wherever it is.
                    let gate = &g.level().swing_gates[d.gate];
                    let mover = g.animals[d.mover.index()].pos;
                    let near = mover.distance(gate.opening.pos) < 1.6;
                    let waits = !g.swing_gate_open(d.gate) && (!coop || near);
                    if d.mover == Kind::Sheep {
                        sheep_step = if waits {
                            Vec2::ZERO
                        } else {
                            sheep_input(&g, &mut sheep, &mut launch)
                        };
                        (goat_step, press) = (help, g.jump_ahead(at, help));
                    } else {
                        sheep_step = help;
                        (goat_step, press) = if waits {
                            (Vec2::ZERO, false)
                        } else {
                            goat_input(&g, &mut goat)
                        };
                    }
                }
                None => {
                    (goat_step, press) = goat_input(&g, &mut goat);
                    sheep_step = if coop || !goat_busy {
                        sheep_input(&g, &mut sheep, &mut launch)
                    } else {
                        Vec2::ZERO
                    };
                    // Solo the player switches to the goat when the sheep runs out of grass
                    // and gulls sit on some, and back when the goat has made some free.
                    goat.shoos = !coop && !goat_busy && sheep.cell.is_none() && g.gulls_on_grass();
                }
            }
        }
        if press {
            g.command(Kind::Goat);
        }
        g.tick(DT, sheep_step, goat_step);
        if report.goal.is_none() && g.goal_reached() {
            report.goal = Some(g.time);
        }
        if g.percent() >= CLEAN_PERCENT {
            report.clean = Some(g.time);
            break;
        }
    }
    report.flowers_eaten = g.flowers_eaten;
    (report, g)
}

/// Minutes and seconds, like 1:05, or a dash.
fn clock(seconds: Option<f32>) -> String {
    seconds.map_or("–".into(), |s| {
        let s = s.max(0.) as u32;
        format!("{}:{:02}", s / 60, s % 60)
    })
}

/// A person against the bot, which steers perfectly and never hesitates. Fitted to real runs
/// (Obstwiese 0:52, Schrebergarten 1:03, Schlosspark 1:20 against bot solo times of about 0:19,
/// 0:30 and 0:52): some 37 seconds to find the way around a village garden, then 0.84 seconds
/// per bot second. Finding the way takes longer on a bigger pasture: the Almwiese, twice the
/// area, took 1:48 for 98 % on the first run.
pub const HUMAN_BASE: f32 = 37.;
pub const HUMAN_RATE: f32 = 0.84;
/// Par leaves this much room over a good run, so the time star takes effort but no luck.
pub const PAR_MARGIN: f32 = 1.15;

/// The time to find the way around grows with the side of the pasture, the square root of its
/// area against a village garden.
fn orientation(half: Vec2) -> f32 {
    HUMAN_BASE * ((half.x * half.y) / (HALF.x * HALF.y)).sqrt()
}

/// How long a good player takes, judged from the bot's solo time on a pasture this size.
pub fn human_time(solo_goal: f32, half: Vec2) -> f32 {
    orientation(half) + HUMAN_RATE * solo_goal
}

/// What the bot suggests as par time, in 5-second steps.
pub fn suggested_par(solo_goal: f32, half: Vec2) -> f32 {
    (human_time(solo_goal, half) * PAR_MARGIN / 5.).ceil() * 5.
}

/// Plays every garden in both styles and prints a table.
pub fn print_report() {
    println!("Zeit-Bot: jeder Garten solo und im Koop, Ziel und {CLEAN_PERCENT} % gemäht\n");
    println!(
        "{:<22} {:>7} {:>7}   {:>7} {:>7}   {:>6}   {:>7} {:>9} {:>9}",
        "Garten", "Solo", "95 %", "Koop", "95 %", "Blumen", "Mensch", "Zielzeit", "Vorschlag"
    );
    for (i, level) in levels().iter().enumerate() {
        let solo = play(i, Style::Solo);
        let coop = play(i, Style::Coop);
        let suggestion = solo.goal.map(|t| suggested_par(t, level.half));
        println!(
            "{:<22} {:>7} {:>7}   {:>7} {:>7}   {:>6}   {:>7} {:>9} {:>9}",
            format!("{} {}", i + 1, level.name),
            clock(solo.goal),
            clock(solo.clean),
            clock(coop.goal),
            clock(coop.clean),
            solo.flowers_eaten.max(coop.flowers_eaten),
            clock(solo.goal.map(|t| human_time(t, level.half))),
            clock(Some(level.par)),
            clock(suggestion),
        );
    }
    println!(
        "\nMensch = {HUMAN_BASE} s × √(Weidefläche / Dorfgarten) + {HUMAN_RATE} × Bot solo, geeicht an echten Runden. Vorschlag = Mensch × {PAR_MARGIN}, auf 5 s aufgerundet."
    );
    println!("Blumen = vom Bot gefressene Blumen; er weicht ihnen nicht aus.");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_bot_finishes_every_garden() {
        for (i, level) in levels().iter().enumerate() {
            let coop = play(i, Style::Coop);
            let goal = coop
                .goal
                .unwrap_or_else(|| panic!("{}: goal not reached", level.name));
            assert!(goal < LIMIT, "{}: {goal} s", level.name);
            let (solo, end) = play_out(i, Style::Solo);
            assert!(solo.goal.is_some(), "{}: solo goal not reached", level.name);
            // The goat rolls the bales far enough for the bell: every cow ends in the stall.
            if level.stall.is_some() {
                assert!(
                    end.cows.iter().all(|c| c.stabled),
                    "{}: cows left out",
                    level.name
                );
            }
            // The goat shoos every flock off the grass, so the sheep gets at all of it.
            if !level.gulls.is_empty() {
                assert!(
                    coop.clean.is_some(),
                    "{}: co-op stuck at the gulls",
                    level.name
                );
                assert!(
                    solo.clean.is_some(),
                    "{}: solo stuck at the gulls",
                    level.name
                );
            }
        }
    }

    #[test]
    fn par_suggestions_round_up_to_five_seconds() {
        // The three calibration runs come out within a second or two.
        for (bot, person) in [(19.4, 52.), (30.2, 63.), (52.5, 80.)] {
            assert!(
                (human_time(bot, HALF) - person).abs() < 2.,
                "{bot} s gives {}",
                human_time(bot, HALF)
            );
        }
        assert_eq!(suggested_par(19.4, HALF), 65.);
        assert_eq!(suggested_par(52.5, HALF), 95.);
        // The Almwiese, 28 × 16 m: half a minute more to find the way around.
        let alm = Vec2::new(14., 8.);
        assert!((orientation(alm) - 54.).abs() < 1., "{}", orientation(alm));
        assert_eq!(suggested_par(40.5, alm), 105.);
        assert_eq!(clock(Some(65.)), "1:05");
        assert_eq!(clock(None), "–");
    }
}

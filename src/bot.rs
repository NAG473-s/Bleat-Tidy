//! The time bot: plays a garden with the real rules and controls, without a window, and measures
//! how long the job takes. `cargo run --release -- --bot` prints a table with a par time
//! suggestion for every garden.
//!
//! The goat opens a sluice first, walks to the nearest weed and eats it, jumping walls and
//! narrow streams on the way, then rolls the hay bales out of their passages and rings the bell
//! for the cows. In co-op it then shoos the gulls sitting nearest the sheep. The sheep heads for
//! the nearest unmown cell and mows everything on its way. Before that it fetches its lambs and
//! takes them to the pens, whose grass is theirs. It plays twice: solo (first the goat clears everything, then
//! the sheep mows, like one player switching once) and in co-op (both at the same time).

use crate::{
    garden::{
        BALE_MARGIN, BALE_STEP, BELL_REACH, CLEAN_PERCENT, CellKind, Garden, GoatAction, Kind,
        LAMB_CALL, LambState,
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
    /// Solo in the snow the player takes turns: the goat scrapes a batch free, the sheep mows it.
    scraping: bool,
    /// The snowed cell it is heading for, since when, and cells it couldn't get free.
    snow_cell: Option<usize>,
    snow_since: f32,
    snow_skip: Vec<(usize, f32)>,
}

/// So many scraped cells are a batch worth switching to the sheep for.
const SNOW_BATCH: usize = 60;

impl Goat {
    fn bale_done(&self, g: &Garden, i: usize) -> bool {
        self.given_up.contains(&i) || g.bales[i].distance(g.level().bales[i].pos) > BALE_STEP * 1.5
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

/// A way to roll bale `i` two cells clear, from a side the goat can get to: the nearest one.
fn push_way(g: &Garden, i: usize) -> Option<Vec2> {
    let goat = g.animals[Kind::Goat.index()].pos;
    let b = g.bales[i];
    [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y]
        .into_iter()
        .filter(|&dir| {
            g.bale_fits(i, b + dir * BALE_STEP) && g.bale_fits(i, b + dir * 2. * BALE_STEP)
        })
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
    // Shoo the sitting gulls closest to the sheep.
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
    goat.walker.reset();
    (Vec2::ZERO, false)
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
        goat.plan = todo
            .iter()
            .find_map(|&i| push_way(g, i).map(|dir| (i, dir)));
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

fn sheep_input(g: &Garden, s: &mut Sheep) -> Vec2 {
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
    let done = |i: usize| g.cells[i].cut();
    if s.cell.is_none_or(done) {
        s.cell = (0..g.cells.len())
            .filter(|&i| g.cells[i].kind != CellKind::Flower && !done(i) && !g.cells[i].snow)
            // The grass in the pens is the lambs'.
            .filter(|&i| !g.in_pen(g.cells[i].pos))
            .filter(|i| !s.skip.iter().any(|(c, _)| c == i))
            .min_by(|&a, &b| {
                g.cells[a]
                    .pos
                    .distance(pos)
                    .total_cmp(&g.cells[b].pos.distance(pos))
            });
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
        let until = g.time + PATCH_SECONDS;
        let patch =
            (0..g.cells.len()).filter(|&i| !done(i) && g.cells[i].pos.distance(target) < 1.8);
        s.skip.extend(patch.map(|i| (i, until)));
        s.cell = None;
    } else if s.waited > 1.2 {
        s.skip.push((cell, g.time + SKIP_SECONDS));
        s.cell = None;
    }
    step
}

/// Plays one garden until `CLEAN_PERCENT` is mown or the time runs out.
pub fn play(level: usize, style: Style) -> Report {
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
    };
    while g.time < LIMIT && !g.finished {
        goat.take_turns(&g, &sheep);
        let goat_busy = goat.busy(&g);
        let (goat_step, press) = goat_input(&g, &mut goat);
        if press {
            g.command(Kind::Goat);
        }
        let sheep_step = if style == Style::Coop || !goat_busy {
            sheep_input(&g, &mut sheep)
        } else {
            Vec2::ZERO
        };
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
    report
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
            let solo = play(i, Style::Solo);
            assert!(solo.goal.is_some(), "{}: solo goal not reached", level.name);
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

//! The time bot: plays a garden with the real rules and controls, without a window, and measures
//! how long the job takes. `cargo run --release -- --bot` prints a table with a par time
//! suggestion for every garden.
//!
//! The goat walks to the nearest weed and eats it, jumping walls and narrow streams on the way.
//! The sheep heads for the nearest unmown cell and mows everything on its way. It plays twice: solo (first the goat clears everything, then
//! the sheep mows, like one player switching once) and in co-op (both at the same time).

use crate::{
    garden::{CLEAN_PERCENT, CellKind, Garden, Kind},
    level::{HALF, levels},
};
use bevy::math::Vec2;

const DT: f32 = 1. / 60.;
/// Game seconds before the bot gives up on a garden.
const LIMIT: f32 = 900.;
/// A target the sheep can't get to is left alone for this long.
const SKIP_SECONDS: f32 = 4.;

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
    /// Seconds without real progress while there was somewhere to go.
    stuck: f32,
    last: Vec2,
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
        }
    }

    /// The direction to walk this step, or none once the route is done.
    fn step(&mut self, pos: Vec2) -> Vec2 {
        while let Some(&next) = self.points.last() {
            if next.distance(pos) < 0.14 {
                self.points.pop();
            } else {
                let moved = pos.distance(self.last);
                self.last = pos;
                self.stuck = if moved < 0.01 { self.stuck + DT } else { 0. };
                return (next - pos).normalize();
            }
        }
        Vec2::ZERO
    }

    fn reset(&mut self) {
        self.points.clear();
        self.target = None;
        self.stuck = 0.;
    }
}

/// The goat's direction this step, and whether it jumps now.
fn goat_input(g: &Garden, walker: &mut Walker) -> (Vec2, bool) {
    let pos = g.animals[Kind::Goat.index()].pos;
    let level = g.level();
    let next = level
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
    let Some((weed, _)) = next else {
        walker.reset();
        return (Vec2::ZERO, false);
    };
    // Close enough: the goat eats by itself, it only has to stand still.
    if weed.spot.pos.distance(pos) < weed.reach * 0.8 {
        walker.reset();
        return (Vec2::ZERO, false);
    }
    walker.go(g, Kind::Goat, weed.spot.pos);
    let mut step = walker.step(pos);
    if step == Vec2::ZERO {
        // The route ended short of the weed: walk straight on.
        step = (weed.spot.pos - pos).normalize_or_zero();
    }
    (step, g.jump_ahead(pos, step))
}

struct Sheep {
    walker: Walker,
    cell: Option<usize>,
    /// Cells left alone until the given time.
    skip: Vec<(usize, f32)>,
    waited: f32,
}

fn sheep_input(g: &Garden, s: &mut Sheep) -> Vec2 {
    let pos = g.animals[Kind::Sheep.index()].pos;
    s.skip.retain(|(_, until)| *until > g.time);
    let done = |i: usize| g.cells[i].cut();
    if s.cell.is_none_or(done) {
        s.cell = (0..g.cells.len())
            .filter(|&i| g.cells[i].kind != CellKind::Flower && !done(i))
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
    if unreachable || s.walker.stuck > 1. || s.waited > 1.2 {
        s.skip.push((cell, g.time + SKIP_SECONDS));
        s.cell = None;
    }
    step
}

/// Plays one garden until `CLEAN_PERCENT` is mown or the time runs out.
pub fn play(level: usize, style: Style) -> Report {
    let mut g = Garden::new(level);
    let mut report = Report::default();
    let mut goat = Walker::default();
    let mut sheep = Sheep {
        walker: Walker::default(),
        cell: None,
        skip: Vec::new(),
        waited: 0.,
    };
    while g.time < LIMIT && !g.finished {
        let goat_busy = !g.weeds_cleared();
        let (goat_step, jump) = goat_input(&g, &mut goat);
        if jump {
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

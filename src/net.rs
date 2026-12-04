//! What two players send each other in an online game, and its byte format.
//!
//! The host runs the garden and plays the sheep. The guest plays the goat: it sends its input
//! to the host and mirrors the garden from the snapshots the host sends back every frame.

use crate::{
    garden::{Animal, CellKind, CherryState, Flight, Flock, Garden, Harvest, Lamb, LambState},
    level::levels,
};
use bevy::math::Vec2;

/// Bump whenever the byte format changes, so builds that don't match refuse each other.
pub const VERSION: u8 = 10;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    Jump,
    Pause,
    Restart,
    Finish,
    Next,
}

const COMMANDS: [Command; 5] = [
    Command::Jump,
    Command::Pause,
    Command::Restart,
    Command::Finish,
    Command::Next,
];

#[derive(Clone, Debug, PartialEq)]
pub enum ToHost {
    Hello { version: u8 },
    Input { goat: Vec2 },
    Command(Command),
}

#[derive(Clone, Debug, PartialEq)]
pub enum ToGuest {
    Welcome {
        version: u8,
    },
    /// Boxed: a snapshot is far bigger than the other messages.
    Snapshot(Box<Snapshot>),
}

/// What the guest needs to draw a cow.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CowPose {
    pub pos: Vec2,
    pub facing: Vec2,
    pub speed: f32,
    pub scared: f32,
    pub stabled: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct CellPose {
    bites: u8,
    heading: u8,
}

impl CellPose {
    // Two standing heights and eight directions for the stubble fit in four bits.
    fn pack(self) -> u8 {
        if self.bites == 0 {
            2 + self.heading
        } else {
            self.bites - 1
        }
    }

    fn unpack(bits: u8) -> Option<Self> {
        match bits {
            0..=1 => Some(Self {
                bites: bits + 1,
                heading: 0,
            }),
            2..=9 => Some(Self {
                bites: 0,
                heading: bits - 2,
            }),
            _ => None,
        }
    }
}

/// Everything the guest needs to draw the host's garden. Player preferences (sound, which
/// animal is selected) stay local.
#[derive(Clone, Debug, PartialEq)]
pub struct Snapshot {
    /// Counts up with every snapshot, so the guest can drop ones that arrive out of order.
    pub tick: u32,
    pub level: u8,
    pub time: f32,
    pub animals: [Animal; 2],
    cells: Vec<CellPose>,
    /// Which cells lie under snow.
    pub snow: Vec<bool>,
    pub weeds: Vec<f32>,
    /// Seed spots that have sprouted once and never will again.
    pub spent: Vec<bool>,
    pub cows: Vec<CowPose>,
    pub bales: Vec<Vec2>,
    /// Counters of bale pushes and bell rings; the guest hears what they add.
    pub pushes: u32,
    pub rings: u32,
    /// Bell rings a cow couldn't follow: the guest hears a moo for each new one.
    pub moos: u32,
    pub gulls: Vec<Flock>,
    pub lambs: Vec<Lamb>,
    /// Where each cherry is; which tree it hangs on and where it falls is in the level.
    pub cherries: Vec<CherryState>,
    pub glee: f32,
    pub tilts: Vec<bool>,
    /// Seconds the flying sheep has left in the air.
    pub flight: Option<f32>,
    pub drained: bool,
    pub lane: Option<Vec2>,
    pub paused: bool,
    pub finished: bool,
}

impl Snapshot {
    pub fn capture(garden: &Garden, tick: u32) -> Self {
        Self {
            tick,
            level: garden.level as u8,
            time: garden.time,
            animals: garden.animals.clone(),
            cells: garden
                .cells
                .iter()
                .map(|c| CellPose {
                    bites: c.bites,
                    heading: c.cut_heading,
                })
                .collect(),
            snow: garden.cells.iter().map(|c| c.snow).collect(),
            weeds: garden.weeds.clone(),
            spent: garden.spent.clone(),
            cows: garden
                .cows
                .iter()
                .map(|c| CowPose {
                    pos: c.pos,
                    facing: c.facing,
                    speed: c.speed,
                    scared: c.scared,
                    stabled: c.stabled,
                })
                .collect(),
            bales: garden.bales.clone(),
            pushes: garden.pushes,
            rings: garden.rings,
            moos: garden.moos,
            gulls: garden.gulls.clone(),
            lambs: garden.lambs.clone(),
            cherries: garden.cherries.iter().map(|c| c.state).collect(),
            glee: garden.glee,
            tilts: garden.tilts.clone(),
            flight: garden.flight.map(|f| f.left),
            drained: garden.drained,
            lane: garden.lane,
            paused: garden.paused,
            finished: garden.finished,
        }
    }

    /// Copies the host's garden into the guest's and reports what changed, so the guest can
    /// play the same clippings and sounds the host sees. Follows the host into another garden.
    pub fn apply(&self, garden: &mut Garden) -> Harvest {
        let mut harvest = Harvest::default();
        let level = self.level as usize;
        if level >= levels().len() {
            return harvest;
        }
        // A garden the guest follows the host into starts its counters fresh: what the host
        // counted there before is not news. (On joining, `online::receive` takes the first
        // snapshot's counts as they are.)
        let switched = garden.level != level;
        if switched {
            garden.switch_level(level);
        }
        if self.cells.len() != garden.cells.len()
            || self.weeds.len() != garden.weeds.len()
            || self.cows.len() != garden.cows.len()
            || self.bales.len() != garden.bales.len()
            || self.gulls.len() != garden.gulls.len()
            || self.lambs.len() != garden.lambs.len()
            || self.cherries.len() != garden.cherries.len()
            || self.tilts.len() != garden.tilts.len()
        {
            return harvest;
        }
        for (cow, pose) in garden.cows.iter_mut().zip(&self.cows) {
            if cow.scared <= 0. && pose.scared > 0. {
                harvest.moo = Some(pose.pos);
            }
            (cow.pos, cow.facing, cow.speed, cow.scared, cow.stabled) =
                (pose.pos, pose.facing, pose.speed, pose.scared, pose.stabled);
        }
        garden.bales.clone_from(&self.bales);
        for (old, new) in garden.gulls.iter().zip(&self.gulls) {
            if new.spot != old.spot {
                harvest.gulls = Some(new.from);
            }
        }
        garden.gulls.clone_from(&self.gulls);
        for (old, new) in garden.lambs.iter().zip(&self.lambs) {
            // A lamb joined the sheep, or the flock went into a pen.
            let grazing = |l: &Lamb| matches!(l.state, LambState::Grazing(_));
            if (new.found && !old.found) || (grazing(new) && !grazing(old)) {
                harvest.lamb = Some(new.pos);
            }
        }
        garden.lambs.clone_from(&self.lambs);
        garden.drained = self.drained;
        // The bell left a cow behind: the one nearest the goat moos. A restart counts from 0.
        if self.moos > garden.moos && !switched {
            let goat = self.animals[1].pos;
            harvest.moo = (self.cows.iter())
                .filter(|c| !c.stabled)
                .map(|c| c.pos)
                .min_by(|a, b| a.distance(goat).total_cmp(&b.distance(goat)))
                .or(harvest.moo);
        }
        (garden.pushes, garden.rings, garden.moos) = (self.pushes, self.rings, self.moos);
        garden.animals = self.animals.clone();
        for (index, (cell, pose)) in garden.cells.iter_mut().zip(&self.cells).enumerate() {
            if pose.bites < cell.bites {
                match cell.kind {
                    CellKind::Flower => harvest.flower = Some(index),
                    _ if cell.thorny => harvest.trim = Some(cell.pos),
                    _ => harvest.grass = Some(cell.pos),
                }
            }
            // After a shower the grass stands taller than before.
            harvest.grown |= pose.bites > cell.bites;
            cell.bites = pose.bites;
            cell.cut_heading = pose.heading;
        }
        if self.snow.len() == garden.cells.len() {
            for (cell, &snow) in garden.cells.iter_mut().zip(&self.snow) {
                if cell.snow && !snow {
                    harvest.snow = Some(cell.pos);
                }
                harvest.snowfall |= snow && !cell.snow;
                cell.snow = snow;
            }
        }
        let eaten = |flower: bool| {
            let cells = garden.cells.iter();
            cells
                .filter(|c| (c.kind == CellKind::Flower) == flower && c.cut())
                .count()
        };
        (garden.cut, garden.flowers_eaten) = (eaten(false), eaten(true));
        let plants = &garden.level().weeds;
        for ((old, new), plant) in garden.weeds.iter().zip(&self.weeds).zip(plants) {
            if *old > 0. && *new <= 0. {
                harvest.weed = Some((plant.spot.pos, plant.kind));
            }
            if *old <= 0. && *new > 0. {
                harvest.sown = Some(plant.spot.pos);
            }
        }
        // The guest never sows, so it learns from the host which seed spots are used up.
        if self.spent.len() == garden.spent.len() {
            garden.spent.clone_from(&self.spent);
        }
        // A restart on the host keeps the level: its tilts and flight start over unheard.
        let restarted = self.time < garden.time;
        let bales = garden.level().bales.iter();
        for (cherry, &state) in garden.cherries.iter_mut().zip(&self.cherries) {
            // Shaken and eaten in the same frame it goes straight from the tree to gone, unless
            // a bale lay on its spot.
            let rolled = (self.bales.iter().zip(bales.clone()))
                .any(|(b, spot)| b.distance(cherry.pos) < spot.r + crate::garden::BALE_MARGIN);
            let eaten = cherry.state == CherryState::Lying
                || (cherry.state == CherryState::Hanging && !rolled);
            if eaten && state == CherryState::Gone {
                harvest.cherry = Some(cherry.pos);
            }
            cherry.state = state;
        }
        garden.glee = self.glee;
        let seesaws = &garden.level().seesaws;
        for ((old, &new), seesaw) in garden.tilts.iter_mut().zip(&self.tilts).zip(seesaws) {
            if *old != new && !restarted {
                harvest.seesaw = Some(seesaw.ends()[new as usize]);
            }
            *old = new;
        }
        // Only the time left in the air is drawn; the position comes with the animals.
        let sheep = garden.animals[0].pos;
        match (garden.flight.is_some(), self.flight.is_some()) {
            (false, true) => harvest.launch = Some(sheep),
            // Finishing sets a flying sheep down without a landing.
            (true, false) if !self.finished && !restarted => harvest.landed = Some(sheep),
            _ => {}
        }
        garden.flight = self.flight.map(|left| Flight {
            from: sheep,
            to: sheep,
            left,
        });
        // Gates follow from where the animals and bales are now.
        garden.note_gates(&mut harvest);
        harvest.won = self.finished && !garden.finished;
        garden.weeds.clone_from(&self.weeds);
        garden.time = self.time;
        garden.lane = self.lane;
        garden.paused = self.paused;
        garden.finished = self.finished;
        harvest
    }
}

// Tags differ per direction, so a message can never be read as one meant for the other side.
const HELLO: u8 = 1;
const INPUT: u8 = 2;
const COMMAND: u8 = 3;
const WELCOME: u8 = 11;
const SNAPSHOT: u8 = 12;

impl ToHost {
    pub fn encode(&self) -> Vec<u8> {
        let mut w = Vec::with_capacity(16);
        match self {
            Self::Hello { version } => w.extend([HELLO, *version]),
            Self::Input { goat } => {
                w.push(INPUT);
                put_vec2(&mut w, *goat);
            }
            Self::Command(command) => {
                let index = COMMANDS.iter().position(|c| c == command).unwrap_or(0);
                w.extend([COMMAND, index as u8]);
            }
        }
        w
    }

    pub fn decode(bytes: &[u8]) -> Option<Self> {
        let mut r = Reader(bytes);
        let message = match r.u8()? {
            HELLO => Self::Hello { version: r.u8()? },
            INPUT => Self::Input { goat: r.vec2()? },
            COMMAND => Self::Command(*COMMANDS.get(r.u8()? as usize)?),
            _ => return None,
        };
        r.0.is_empty().then_some(message)
    }
}

impl ToGuest {
    pub fn encode(&self) -> Vec<u8> {
        let mut w = Vec::with_capacity(160);
        match self {
            Self::Welcome { version } => w.extend([WELCOME, *version]),
            Self::Snapshot(s) => {
                w.push(SNAPSHOT);
                w.extend(s.tick.to_le_bytes());
                w.push(s.level);
                w.extend(s.time.to_le_bytes());
                for a in &s.animals {
                    put_vec2(&mut w, a.pos);
                    put_vec2(&mut w, a.facing);
                    for v in [a.stride, a.speed, a.jump_left, a.nibble] {
                        w.extend(v.to_le_bytes());
                    }
                }
                w.extend((s.cells.len() as u16).to_le_bytes());
                for pair in s.cells.chunks(2) {
                    let high = pair.get(1).map_or(0, |c| c.pack() << 4);
                    w.push(pair[0].pack() | high);
                }
                // The snow cover: one bit per cell.
                for chunk in s.snow.chunks(8) {
                    let bits = chunk.iter().rev().fold(0, |bits, &b| bits << 1 | b as u8);
                    w.push(bits);
                }
                w.push(s.weeds.len() as u8);
                for v in &s.weeds {
                    w.extend(v.to_le_bytes());
                }
                // The used seed spots: one bit per weed.
                w.push(s.spent.len() as u8);
                for chunk in s.spent.chunks(8) {
                    w.push(chunk.iter().rev().fold(0, |bits, &b| bits << 1 | b as u8));
                }
                w.push(s.cows.len() as u8);
                for c in &s.cows {
                    put_vec2(&mut w, c.pos);
                    put_vec2(&mut w, c.facing);
                    w.extend(c.speed.to_le_bytes());
                    w.extend(c.scared.to_le_bytes());
                    w.push(c.stabled as u8);
                }
                w.push(s.bales.len() as u8);
                for b in &s.bales {
                    put_vec2(&mut w, *b);
                }
                w.extend(s.pushes.to_le_bytes());
                w.extend(s.rings.to_le_bytes());
                w.extend(s.moos.to_le_bytes());
                w.push(s.gulls.len() as u8);
                for f in &s.gulls {
                    w.push(f.spot as u8);
                    w.extend(f.flight.to_le_bytes());
                    put_vec2(&mut w, f.from);
                }
                w.push(s.lambs.len() as u8);
                for l in &s.lambs {
                    put_vec2(&mut w, l.pos);
                    put_vec2(&mut w, l.facing);
                    w.extend(l.stride.to_le_bytes());
                    w.extend(l.nibble.to_le_bytes());
                    // Two bits for what it does, one for found, the rest its rank or pen.
                    let (state, index) = match l.state {
                        LambState::Waiting => (0, 0),
                        LambState::Following(rank) => (1, rank),
                        LambState::Grazing(pen) => (2, pen),
                    };
                    w.push(state | (l.found as u8) << 2 | (index.min(31) as u8) << 3);
                }
                // Two bits per cherry, four cherries per byte.
                w.push(s.cherries.len() as u8);
                for chunk in s.cherries.chunks(4) {
                    let state = |c: &CherryState| match c {
                        CherryState::Hanging => 0,
                        CherryState::Lying => 1,
                        CherryState::Gone => 2,
                    };
                    w.push(chunk.iter().rev().fold(0, |byte, c| byte << 2 | state(c)));
                }
                // The luck in tenths of a second.
                w.push((s.glee * 10.).round().clamp(0., 255.) as u8);
                w.push(s.tilts.len() as u8);
                for chunk in s.tilts.chunks(8) {
                    w.push(chunk.iter().rev().fold(0, |bits, &t| bits << 1 | t as u8));
                }
                w.push(
                    s.lane.is_some() as u8
                        | (s.paused as u8) << 1
                        | (s.finished as u8) << 2
                        | (s.drained as u8) << 3
                        | (s.flight.is_some() as u8) << 4,
                );
                if let Some(lane) = s.lane {
                    put_vec2(&mut w, lane);
                }
                if let Some(left) = s.flight {
                    w.extend(left.to_le_bytes());
                }
            }
        }
        w
    }

    pub fn decode(bytes: &[u8]) -> Option<Self> {
        let mut r = Reader(bytes);
        let message = match r.u8()? {
            WELCOME => Self::Welcome { version: r.u8()? },
            SNAPSHOT => {
                let tick = r.u32()?;
                let level = r.u8()?;
                let time = r.f32()?;
                let mut animal = || {
                    Some(Animal {
                        pos: r.vec2()?,
                        facing: r.vec2()?,
                        stride: r.f32()?,
                        speed: r.f32()?,
                        jump_left: r.f32()?,
                        nibble: r.f32()?,
                    })
                };
                let animals = [animal()?, animal()?];
                let count = r.u16()? as usize;
                let packed = r.take(count.div_ceil(2))?;
                let cells = (0..count)
                    .map(|i| CellPose::unpack(packed[i / 2] >> ((i % 2) * 4) & 15))
                    .collect::<Option<_>>()?;
                let covered = r.take(count.div_ceil(8))?;
                let snow = (0..count)
                    .map(|i| covered[i / 8] >> (i % 8) & 1 == 1)
                    .collect();
                let weeds = (0..r.u8()?).map(|_| r.f32()).collect::<Option<_>>()?;
                let count = r.u8()? as usize;
                let packed = r.take(count.div_ceil(8))?;
                let spent = (0..count)
                    .map(|i| packed[i / 8] >> (i % 8) & 1 == 1)
                    .collect();
                let cows = (0..r.u8()?)
                    .map(|_| {
                        Some(CowPose {
                            pos: r.vec2()?,
                            facing: r.vec2()?,
                            speed: r.f32()?,
                            scared: r.f32()?,
                            stabled: r.u8()? != 0,
                        })
                    })
                    .collect::<Option<_>>()?;
                let bales = (0..r.u8()?).map(|_| r.vec2()).collect::<Option<_>>()?;
                let (pushes, rings, moos) = (r.u32()?, r.u32()?, r.u32()?);
                let gulls = (0..r.u8()?)
                    .map(|_| {
                        Some(Flock {
                            spot: r.u8()? as usize,
                            flight: r.f32()?,
                            from: r.vec2()?,
                        })
                    })
                    .collect::<Option<_>>()?;
                let lambs = (0..r.u8()?)
                    .map(|_| {
                        let (pos, facing) = (r.vec2()?, r.vec2()?);
                        let (stride, nibble) = (r.f32()?, r.f32()?);
                        let bits = r.u8()?;
                        let index = (bits >> 3) as usize;
                        Some(Lamb {
                            pos,
                            facing,
                            stride,
                            nibble,
                            state: match bits & 3 {
                                0 => LambState::Waiting,
                                1 => LambState::Following(index),
                                2 => LambState::Grazing(index),
                                _ => return None,
                            },
                            found: bits & 4 != 0,
                        })
                    })
                    .collect::<Option<_>>()?;
                let count = r.u8()? as usize;
                let packed = r.take(count.div_ceil(4))?;
                let cherries = (0..count)
                    .map(|i| match packed[i / 4] >> (i % 4 * 2) & 3 {
                        0 => Some(CherryState::Hanging),
                        1 => Some(CherryState::Lying),
                        2 => Some(CherryState::Gone),
                        _ => None,
                    })
                    .collect::<Option<_>>()?;
                let glee = f32::from(r.u8()?) / 10.;
                let count = r.u8()? as usize;
                let packed = r.take(count.div_ceil(8))?;
                let tilts = (0..count)
                    .map(|i| packed[i / 8] >> (i % 8) & 1 == 1)
                    .collect();
                let flags = r.u8()?;
                let lane = if flags & 1 == 1 {
                    Some(r.vec2()?)
                } else {
                    None
                };
                let flight = if flags & 16 != 0 {
                    Some(r.f32()?)
                } else {
                    None
                };
                Self::Snapshot(Box::new(Snapshot {
                    tick,
                    level,
                    time,
                    animals,
                    cells,
                    snow,
                    weeds,
                    spent,
                    cows,
                    bales,
                    pushes,
                    rings,
                    moos,
                    gulls,
                    lambs,
                    cherries,
                    glee,
                    tilts,
                    flight,
                    drained: flags & 8 != 0,
                    lane,
                    paused: flags & 2 != 0,
                    finished: flags & 4 != 0,
                }))
            }
            _ => return None,
        };
        r.0.is_empty().then_some(message)
    }
}

fn put_vec2(w: &mut Vec<u8>, v: Vec2) {
    w.extend(v.x.to_le_bytes());
    w.extend(v.y.to_le_bytes());
}

/// Reads little-endian values off the front of a message. Every read fails on a short message.
struct Reader<'a>(&'a [u8]);

impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        let (head, rest) = self.0.split_at_checked(n)?;
        self.0 = rest;
        Some(head)
    }

    fn u8(&mut self) -> Option<u8> {
        Some(self.take(1)?[0])
    }

    fn u16(&mut self) -> Option<u16> {
        Some(u16::from_le_bytes(self.take(2)?.try_into().ok()?))
    }

    fn u32(&mut self) -> Option<u32> {
        Some(u32::from_le_bytes(self.take(4)?.try_into().ok()?))
    }

    fn f32(&mut self) -> Option<f32> {
        let v = f32::from_le_bytes(self.take(4)?.try_into().ok()?);
        v.is_finite().then_some(v)
    }

    fn vec2(&mut self) -> Option<Vec2> {
        Some(Vec2::new(self.f32()?, self.f32()?))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The park has tall grass, so cells with two bites left are in the snapshot too.
    fn busy_garden() -> Garden {
        let mut g = Garden::new(3);
        g.animals[0].pos = Vec2::new(-3.5, 1.25);
        g.animals[1].jump_left = 0.3;
        g.cells[0].bites = 0;
        g.cells[0].cut_heading = 6;
        g.cells[7].bites = 0;
        g.cells[7].cut_heading = 3;
        g.cut = 2;
        g.weeds = vec![0., 0.4];
        g.lane = Some(Vec2::NEG_X);
        g.paused = true;
        g.time = 12.5;
        (g.pushes, g.rings, g.moos) = (4, 3, 2);
        g.spent = vec![true, false];
        g
    }

    #[test]
    fn a_cell_preserves_both_standing_heights_and_all_eight_cut_headings() {
        let poses = [1, 2].map(|bites| CellPose { bites, heading: 0 });
        for pose in poses
            .into_iter()
            .chain((0..8).map(|heading| CellPose { bites: 0, heading }))
        {
            assert_eq!(CellPose::unpack(pose.pack()), Some(pose));
        }
        assert!((10..=15).all(|reserved| CellPose::unpack(reserved).is_none()));
    }

    #[test]
    fn messages_survive_the_round_trip() {
        let mut messages = vec![
            ToHost::Hello { version: VERSION },
            ToHost::Input {
                goat: Vec2::new(0.6, -0.8),
            },
        ];
        messages.extend(COMMANDS.map(ToHost::Command));
        for m in messages {
            assert_eq!(ToHost::decode(&m.encode()), Some(m));
        }
        let snapshot = Snapshot::capture(&busy_garden(), 41);
        assert!(
            snapshot.cells.iter().any(|c| c.bites == 2),
            "no tall grass in the test garden"
        );
        for m in [
            ToGuest::Welcome { version: VERSION },
            ToGuest::Snapshot(Box::new(snapshot)),
        ] {
            assert_eq!(ToGuest::decode(&m.encode()), Some(m));
        }
    }

    #[test]
    fn broken_or_foreign_messages_are_rejected() {
        let snapshot = ToGuest::Snapshot(Box::new(Snapshot::capture(&busy_garden(), 1))).encode();
        for cut in 0..snapshot.len() {
            assert_eq!(ToGuest::decode(&snapshot[..cut]), None);
        }
        let mut longer = snapshot.clone();
        longer.push(0);
        assert_eq!(ToGuest::decode(&longer), None);
        // A host message is never mistaken for a guest message and the other way round.
        assert_eq!(
            ToGuest::decode(&ToHost::Hello { version: 1 }.encode()),
            None
        );
        assert_eq!(
            ToHost::decode(&ToGuest::Welcome { version: 1 }.encode()),
            None
        );
        assert_eq!(ToHost::decode(&[COMMAND, 99]), None);
        let nan = [INPUT]
            .into_iter()
            .chain(f32::NAN.to_le_bytes())
            .chain([0; 4]);
        assert_eq!(ToHost::decode(&nan.collect::<Vec<_>>()), None);
    }

    #[test]
    fn the_guest_follows_the_host_into_its_garden_and_hears_what_happened() {
        let host = busy_garden();
        let mut guest = Garden::default();
        guest.sound = false;
        guest.active = crate::garden::Kind::Goat;
        Snapshot::capture(&Garden::new(3), 1).apply(&mut guest);
        assert_eq!(guest.level, 3);
        guest.weeds = vec![0.2, 0.4];
        let harvest = Snapshot::capture(&host, 2).apply(&mut guest);
        assert_eq!(guest.animals, host.animals);
        assert_eq!(guest.cut, 2);
        assert!(guest.cells[7].cut() && !guest.cells[1].cut());
        assert_eq!(
            (guest.cells[0].cut_heading, guest.cells[7].cut_heading),
            (6, 3)
        );
        assert_eq!(
            (guest.lane, guest.paused, guest.time),
            (host.lane, host.paused, host.time)
        );
        assert_eq!(harvest.grass, Some(guest.cells[7].pos));
        let plant = &guest.level().weeds[0];
        assert_eq!(harvest.weed, Some((plant.spot.pos, plant.kind)));
        assert!(!harvest.won);
        // The guest keeps its own preferences.
        assert!(!guest.sound);

        let mut done = host;
        done.finished = true;
        assert!(Snapshot::capture(&done, 3).apply(&mut guest).won);
        assert!(!Snapshot::capture(&done, 4).apply(&mut guest).won);
    }

    #[test]
    fn the_guest_sees_the_cows_and_hears_them_moo() {
        let kuhweg = crate::level::levels()
            .iter()
            .position(|l| l.cows.len() == 3)
            .expect("the Kuhweg has three cows");
        let mut host = Garden::new(kuhweg);
        let mut guest = Garden::new(kuhweg);
        for _ in 0..120 {
            host.tick(1. / 60., Vec2::ZERO, Vec2::ZERO);
        }
        host.cows[2].scared = 3.;
        let sent = ToGuest::Snapshot(Box::new(Snapshot::capture(&host, 1))).encode();
        let Some(ToGuest::Snapshot(snapshot)) = ToGuest::decode(&sent) else {
            panic!("snapshot lost on the way");
        };
        let harvest = snapshot.apply(&mut guest);
        let seen = |g: &Garden| -> Vec<_> {
            g.cows
                .iter()
                .map(|c| (c.pos, c.facing, c.speed, c.scared, c.stabled))
                .collect()
        };
        assert_eq!(seen(&guest), seen(&host));
        assert_eq!(harvest.moo, Some(host.cows[2].pos));
        assert_eq!(snapshot.apply(&mut guest).moo, None);

        // The guest's goat rings the bell while the bales still block the way to the stall:
        // only the host knows the cows can't come, but the guest hears them moo.
        let summit = crate::level::levels()
            .iter()
            .position(|l| l.bell.is_some())
            .expect("the Gipfelalm has a bell");
        let mut host = Garden::new(summit);
        let mut guest = Garden::new(summit);
        host.weeds.fill(0.);
        host.animals[1].pos = host.level().bell.unwrap() - Vec2::new(0.8, 0.);
        host.command(crate::garden::Kind::Goat);
        assert_eq!((host.rings, host.moos), (1, 1));
        let snapshot = Snapshot::capture(&host, 1);
        let goat = host.animals[1].pos;
        let nearest = (host.cows.iter().map(|c| c.pos))
            .min_by(|a, b| a.distance(goat).total_cmp(&b.distance(goat)));
        assert_eq!(snapshot.apply(&mut guest).moo, nearest);
        assert_eq!(snapshot.apply(&mut guest).moo, None);
        // A restart on the host starts the count over without a moo.
        host.reset();
        assert_eq!(Snapshot::capture(&host, 2).apply(&mut guest).moo, None);
        assert_eq!(guest.moos, 0);
    }

    #[test]
    fn rolled_bales_and_the_bell_reach_the_guest() {
        let summit = crate::level::levels()
            .iter()
            .position(|l| l.bell.is_some())
            .expect("the Gipfelalm has a bell");
        let mut host = Garden::new(summit);
        let mut guest = Garden::new(summit);
        host.bales[0] += Vec2::new(0., -0.87);
        (host.pushes, host.rings) = (1, 2);
        host.cows[1].stabled = true;
        let sent = ToGuest::Snapshot(Box::new(Snapshot::capture(&host, 1))).encode();
        let Some(ToGuest::Snapshot(snapshot)) = ToGuest::decode(&sent) else {
            panic!("snapshot lost on the way");
        };
        snapshot.apply(&mut guest);
        assert_eq!(guest.bales, host.bales);
        assert_eq!((guest.pushes, guest.rings), (1, 2));
        assert!(guest.cows[1].stabled && !guest.cows[0].stabled);
    }

    #[test]
    fn gulls_and_the_sluice_reach_the_guest() {
        let hallig = crate::level::levels()
            .iter()
            .position(|l| l.sluice.is_some() && !l.gulls.is_empty())
            .expect("the Hallig has gulls and a sluice");
        let mut host = Garden::new(hallig);
        let mut guest = Garden::new(hallig);
        host.drained = true;
        host.gulls[0] = Flock {
            spot: 4,
            flight: 1.5,
            from: host.level().gulls[0].spot.pos,
        };
        let sent = ToGuest::Snapshot(Box::new(Snapshot::capture(&host, 1))).encode();
        let Some(ToGuest::Snapshot(snapshot)) = ToGuest::decode(&sent) else {
            panic!("snapshot lost on the way");
        };
        let harvest = snapshot.apply(&mut guest);
        assert!(guest.drained);
        assert_eq!(guest.gulls, host.gulls);
        assert_eq!(harvest.gulls, Some(host.gulls[0].from));
    }

    #[test]
    fn the_snow_cover_reaches_the_guest() {
        let winter = crate::level::levels()
            .iter()
            .position(|l| !l.snow.is_empty())
            .expect("the winter has snow");
        let mut host = Garden::new(winter);
        let mut guest = Garden::new(winter);
        let scraped = host.cells.iter().position(|c| c.snow).unwrap();
        host.cells[scraped].snow = false;
        let sent = ToGuest::Snapshot(Box::new(Snapshot::capture(&host, 1))).encode();
        let Some(ToGuest::Snapshot(snapshot)) = ToGuest::decode(&sent) else {
            panic!("snapshot lost on the way");
        };
        let harvest = snapshot.apply(&mut guest);
        assert_eq!(harvest.snow, Some(host.cells[scraped].pos));
        assert!(!harvest.snowfall);
        assert_eq!(guest.snow_left(), host.snow_left());
        // It snows on the host: the guest sees the cover close again.
        host.cells[scraped].snow = true;
        assert!(Snapshot::capture(&host, 2).apply(&mut guest).snowfall);
        assert!(guest.cells[scraped].snow);
    }

    #[test]
    fn cherries_seesaws_gates_and_seams_reach_the_guest() {
        let named = |name: &str| {
            let levels = crate::level::levels();
            levels.iter().position(|l| l.name == name).unwrap()
        };
        let playground = named("Der Spielplatz");
        let mut host = Garden::new(playground);
        let mut guest = Garden::new(playground);
        let send = |host: &Garden, tick| {
            let sent = ToGuest::Snapshot(Box::new(Snapshot::capture(host, tick))).encode();
            let Some(ToGuest::Snapshot(snapshot)) = ToGuest::decode(&sent) else {
                panic!("snapshot lost on the way");
            };
            snapshot
        };
        host.cherries[0].state = CherryState::Lying;
        host.cherries[1].state = CherryState::Gone;
        host.glee = 7.3;
        host.tilts[1] = true;
        host.flight = Some(Flight {
            from: Vec2::ZERO,
            to: Vec2::X,
            left: 0.4,
        });
        // The goat holds the gate open from its plate.
        host.animals[1].pos = host.level().swing_gates[0].plates[0].pos;
        let harvest = send(&host, 1).apply(&mut guest);
        let states = |g: &Garden| g.cherries.iter().map(|c| c.state).collect::<Vec<_>>();
        assert_eq!(states(&guest), states(&host));
        assert!((guest.glee - 7.3).abs() < 0.01);
        assert_eq!(guest.tilts, host.tilts);
        assert_eq!(guest.flight.map(|f| f.left), Some(0.4));
        assert!(harvest.launch.is_some() && harvest.seesaw.is_some());
        assert_eq!(harvest.creak.map(|(_, open)| open), Some(true));
        assert!(guest.swing_gate_open(0));
        // The sheep lands and eats the lying cherry on the host.
        host.flight = None;
        host.cherries[0].state = CherryState::Gone;
        let harvest = send(&host, 2).apply(&mut guest);
        assert!(harvest.landed.is_some() && guest.flight.is_none());
        assert_eq!(harvest.cherry, Some(guest.cherries[0].pos));
        // A seam the goat trims on the host is a trim on the guest too.
        let roses = named("Der Rosengarten");
        let (mut host, mut guest) = (Garden::new(roses), Garden::new(roses));
        let thorny = host.cells.iter().position(|c| c.thorny).unwrap();
        host.cells[thorny].bites = 0;
        let harvest = send(&host, 1).apply(&mut guest);
        assert_eq!(harvest.trim, Some(host.cells[thorny].pos));
        assert!(harvest.grass.is_none());
    }

    #[test]
    fn lambs_dandelions_and_grown_grass_reach_the_guest() {
        let named = |name: &str| {
            let levels = crate::level::levels();
            levels.iter().position(|l| l.name == name).unwrap()
        };
        let pen = named("Der Lämmerpferch");
        let mut host = Garden::new(pen);
        let mut guest = Garden::new(pen);
        host.lambs[0].state = LambState::Following(0);
        host.lambs[0].found = true;
        host.lambs[0].pos = Vec2::new(-3., 2.5);
        host.lambs[1].state = LambState::Grazing(1);
        host.lambs[1].found = true;
        // A seed spot has sprouted on the host.
        let seed = host.level().weeds.iter().position(|w| w.seed).unwrap();
        assert_eq!(guest.weeds[seed], 0.);
        host.weeds[seed] = 1.;
        let sent = ToGuest::Snapshot(Box::new(Snapshot::capture(&host, 1))).encode();
        let Some(ToGuest::Snapshot(snapshot)) = ToGuest::decode(&sent) else {
            panic!("snapshot lost on the way");
        };
        let harvest = snapshot.apply(&mut guest);
        assert_eq!(guest.lambs, host.lambs);
        assert!(harvest.lamb.is_some());
        assert_eq!(harvest.sown, Some(host.level().weeds[seed].spot.pos));
        assert_eq!(guest.lambs_missing(), 1);
        assert!(!harvest.grown);
        // After a shower on the host the guest's grass stands tall too.
        let tuft = (host.cells.iter())
            .position(|c| c.kind == CellKind::Grass)
            .unwrap();
        host.cells[tuft].bites = 2;
        let harvest = Snapshot::capture(&host, 2).apply(&mut guest);
        assert!(harvest.grown && harvest.lamb.is_none() && harvest.sown.is_none());
        assert_eq!(guest.cells[tuft].bites, 2);
    }

    #[test]
    fn spent_seed_spots_reach_the_guest() {
        let meadow = crate::level::levels()
            .iter()
            .position(|l| l.name == "Die Löwenzahnwiese")
            .unwrap();
        let mut host = Garden::new(meadow);
        let period = host.level().seeding.expect("the dandelions sow");
        // The seeds drift just before a flight while a dandelion stands.
        host.time = period - 0.5;
        assert!(host.seeds_soon());
        // Once every seed spot has sprouted, nothing drifts any more.
        host.spent.fill(true);
        assert!(!host.seeds_soon());
        let mut guest = Garden::new(meadow);
        let sent = ToGuest::Snapshot(Box::new(Snapshot::capture(&host, 1))).encode();
        let Some(ToGuest::Snapshot(snapshot)) = ToGuest::decode(&sent) else {
            panic!("snapshot lost on the way");
        };
        snapshot.apply(&mut guest);
        assert_eq!(guest.spent, host.spent);
        assert!(!guest.seeds_soon());
        // A restart on the host frees them again on the guest too.
        host.reset();
        host.time = period - 0.5;
        Snapshot::capture(&host, 2).apply(&mut guest);
        assert!(guest.spent.iter().all(|s| !s) && guest.seeds_soon());
    }

    #[test]
    fn eaten_flowers_reach_the_guest() {
        let mut host = Garden::new(1);
        let flower = host
            .cells
            .iter()
            .position(|c| c.kind == CellKind::Flower)
            .unwrap();
        host.cells[flower].bites = 0;
        let mut guest = Garden::default();
        let harvest = Snapshot::capture(&host, 1).apply(&mut guest);
        assert_eq!(guest.flowers_eaten, 1);
        assert_eq!(harvest.flower, Some(flower));
    }

    #[test]
    fn a_guest_clears_the_brambles_through_the_host() {
        let mut host = Garden::default();
        let mut guest = Garden::default();
        let mut berries_heard = 0;
        for tick in 1..=600 {
            // The guest steers its goat to the gap in the wall, the host moves it.
            let delta = Vec2::new(-0.88, 0.) - guest.animals[1].pos;
            let goat = if delta.length() > 0.09 {
                delta.normalize()
            } else {
                Vec2::ZERO
            };
            let Some(ToHost::Input { goat }) = ToHost::decode(&ToHost::Input { goat }.encode())
            else {
                panic!("input lost on the way");
            };
            host.tick(1. / 60., Vec2::ZERO, goat);
            let sent = ToGuest::Snapshot(Box::new(Snapshot::capture(&host, tick))).encode();
            let Some(ToGuest::Snapshot(snapshot)) = ToGuest::decode(&sent) else {
                panic!("snapshot lost on the way");
            };
            berries_heard += snapshot.apply(&mut guest).weed.is_some() as usize;
        }
        assert_eq!(guest.cleared(), 3);
        assert_eq!(berries_heard, 3);
        assert_eq!(guest.animals, host.animals);
    }

    #[test]
    fn a_snapshot_that_does_not_fit_is_ignored() {
        let mut snapshot = Snapshot::capture(&busy_garden(), 1);
        snapshot.cells.pop();
        let mut guest = Garden::new(3);
        let before = guest.animals.clone();
        snapshot.apply(&mut guest);
        assert_eq!(guest.animals, before);
        snapshot.level = 200;
        snapshot.apply(&mut guest);
        assert_eq!(guest.level, 3);
    }
}

//! What two players send each other in an online game, and its byte format.
//!
//! The host runs the garden and plays the sheep. The guest plays the goat: it sends its input
//! to the host and mirrors the garden from the snapshots the host sends back every frame.

use crate::garden::{Animal, BERRIES, Garden, Harvest};
use bevy::math::Vec2;

/// Bump whenever the byte format changes, so builds that don't match refuse each other.
pub const VERSION: u8 = 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    Jump,
    Pause,
    Restart,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ToHost {
    Hello { version: u8 },
    Input { goat: Vec2 },
    Command(Command),
}

#[derive(Clone, Debug, PartialEq)]
pub enum ToGuest {
    Welcome { version: u8 },
    Snapshot(Snapshot),
}

/// Everything the guest needs to draw the host's garden. Player preferences (sound, which
/// animal is selected) stay local.
#[derive(Clone, Debug, PartialEq)]
pub struct Snapshot {
    /// Counts up with every snapshot, so the guest can drop ones that arrive out of order.
    pub tick: u32,
    pub animals: [Animal; 2],
    pub cut: Vec<bool>,
    pub brambles: [f32; 3],
    pub lane: Option<Vec2>,
    pub paused: bool,
    pub finished: bool,
}

impl Snapshot {
    pub fn capture(garden: &Garden, tick: u32) -> Self {
        Self {
            tick,
            animals: garden.animals.clone(),
            cut: garden.cells.iter().map(|c| c.cut).collect(),
            brambles: garden.brambles,
            lane: garden.lane,
            paused: garden.paused,
            finished: garden.finished,
        }
    }

    /// Copies the host's garden into the guest's and reports what changed, so the guest can
    /// play the same clippings and sounds the host sees.
    pub fn apply(&self, garden: &mut Garden) -> Harvest {
        let mut harvest = Harvest::default();
        if self.cut.len() != garden.cells.len() {
            return harvest;
        }
        garden.animals = self.animals.clone();
        for (cell, &cut) in garden.cells.iter_mut().zip(&self.cut) {
            if cut && !cell.cut {
                harvest.grass = Some(cell.pos);
            }
            cell.cut = cut;
        }
        garden.cut = self.cut.iter().filter(|c| **c).count();
        for (i, (old, new)) in garden.brambles.iter().zip(self.brambles).enumerate() {
            if *old > 0. && new <= 0. {
                harvest.berry = Some(BERRIES[i]);
            }
        }
        harvest.won = self.finished && !garden.finished;
        garden.brambles = self.brambles;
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
            Self::Command(command) => w.extend([
                COMMAND,
                match command {
                    Command::Jump => 0,
                    Command::Pause => 1,
                    Command::Restart => 2,
                },
            ]),
        }
        w
    }

    pub fn decode(bytes: &[u8]) -> Option<Self> {
        let mut r = Reader(bytes);
        let message = match r.u8()? {
            HELLO => Self::Hello { version: r.u8()? },
            INPUT => Self::Input { goat: r.vec2()? },
            COMMAND => Self::Command(match r.u8()? {
                0 => Command::Jump,
                1 => Command::Pause,
                2 => Command::Restart,
                _ => return None,
            }),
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
                for a in &s.animals {
                    put_vec2(&mut w, a.pos);
                    put_vec2(&mut w, a.facing);
                    for v in [a.stride, a.speed, a.jump_left, a.nibble] {
                        w.extend(v.to_le_bytes());
                    }
                }
                w.extend((s.cut.len() as u16).to_le_bytes());
                for chunk in s.cut.chunks(8) {
                    w.push(
                        chunk
                            .iter()
                            .rev()
                            .fold(0, |byte, &cut| byte << 1 | cut as u8),
                    );
                }
                for v in s.brambles {
                    w.extend(v.to_le_bytes());
                }
                w.push(s.lane.is_some() as u8 | (s.paused as u8) << 1 | (s.finished as u8) << 2);
                if let Some(lane) = s.lane {
                    put_vec2(&mut w, lane);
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
                let cells = r.u16()? as usize;
                let packed = r.take(cells.div_ceil(8))?;
                let cut = (0..cells)
                    .map(|i| packed[i / 8] >> (i % 8) & 1 == 1)
                    .collect();
                let brambles = [r.f32()?, r.f32()?, r.f32()?];
                let flags = r.u8()?;
                let lane = if flags & 1 == 1 {
                    Some(r.vec2()?)
                } else {
                    None
                };
                Self::Snapshot(Snapshot {
                    tick,
                    animals,
                    cut,
                    brambles,
                    lane,
                    paused: flags & 2 != 0,
                    finished: flags & 4 != 0,
                })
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

    fn busy_garden() -> Garden {
        let mut g = Garden::default();
        g.animals[0].pos = Vec2::new(-3.5, 1.25);
        g.animals[1].jump_left = 0.3;
        g.cells[0].cut = true;
        g.cells[7].cut = true;
        g.cut = 2;
        g.brambles = [0., 0.4, 1.];
        g.lane = Some(Vec2::NEG_X);
        g.paused = true;
        g
    }

    #[test]
    fn messages_survive_the_round_trip() {
        for m in [
            ToHost::Hello { version: VERSION },
            ToHost::Input {
                goat: Vec2::new(0.6, -0.8),
            },
            ToHost::Command(Command::Jump),
            ToHost::Command(Command::Restart),
        ] {
            assert_eq!(ToHost::decode(&m.encode()), Some(m));
        }
        let snapshot = ToGuest::Snapshot(Snapshot::capture(&busy_garden(), 41));
        for m in [ToGuest::Welcome { version: VERSION }, snapshot] {
            assert_eq!(ToGuest::decode(&m.encode()), Some(m));
        }
    }

    #[test]
    fn broken_or_foreign_messages_are_rejected() {
        let snapshot = ToGuest::Snapshot(Snapshot::capture(&busy_garden(), 1)).encode();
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
        let nan = [INPUT]
            .into_iter()
            .chain(f32::NAN.to_le_bytes())
            .chain([0; 4]);
        assert_eq!(ToHost::decode(&nan.collect::<Vec<_>>()), None);
    }

    #[test]
    fn the_guest_mirrors_the_garden_and_hears_what_happened() {
        let host = busy_garden();
        let mut guest = Garden {
            sound: false,
            active: crate::garden::Kind::Goat,
            ..Garden::default()
        };
        guest.brambles = [0.2, 0.4, 1.];
        let harvest = Snapshot::capture(&host, 1).apply(&mut guest);
        assert_eq!(guest.animals, host.animals);
        assert_eq!(guest.cut, 2);
        assert!(guest.cells[7].cut && !guest.cells[1].cut);
        assert_eq!((guest.lane, guest.paused), (host.lane, host.paused));
        assert_eq!(harvest.grass, Some(guest.cells[7].pos));
        assert_eq!(harvest.berry, Some(BERRIES[0]));
        assert!(!harvest.won);
        // The guest keeps its own preferences.
        assert!(!guest.sound && guest.active == crate::garden::Kind::Goat);

        let mut done = host;
        done.finished = true;
        assert!(Snapshot::capture(&done, 2).apply(&mut guest).won);
        assert!(!Snapshot::capture(&done, 3).apply(&mut guest).won);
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
            let sent = ToGuest::Snapshot(Snapshot::capture(&host, tick)).encode();
            let Some(ToGuest::Snapshot(snapshot)) = ToGuest::decode(&sent) else {
                panic!("snapshot lost on the way");
            };
            berries_heard += snapshot.apply(&mut guest).berry.is_some() as usize;
        }
        assert_eq!(guest.cleared(), 3);
        assert_eq!(berries_heard, 3);
        assert_eq!(guest.animals, host.animals);
    }

    #[test]
    fn a_snapshot_for_a_different_garden_is_ignored() {
        let mut snapshot = Snapshot::capture(&busy_garden(), 1);
        snapshot.cut.pop();
        let mut guest = Garden::default();
        let before = guest.animals.clone();
        snapshot.apply(&mut guest);
        assert_eq!(guest.animals, before);
    }
}

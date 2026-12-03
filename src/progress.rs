//! The save file: the best stars and time per garden, and the settings. It is a small text file
//! in German that players can read, so no extra crate is needed.

use crate::{
    garden::{Garden, Stars},
    level::levels,
};
use bevy::{
    prelude::*,
    window::{MonitorSelection, PrimaryWindow, WindowMode},
};
use std::path::PathBuf;

#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Record {
    pub done: bool,
    pub fast: bool,
    pub clean: bool,
    /// Fastest finish in seconds.
    pub best: Option<f32>,
}

impl Record {
    pub fn stars(&self) -> [bool; 3] {
        [self.done, self.fast, self.clean]
    }
}

#[derive(Resource, Debug, PartialEq)]
pub struct Progress {
    pub gardens: Vec<Record>,
    /// Sound effects, 0 to 1.
    pub volume: f32,
    /// Background music, 0 to 1.
    pub music: f32,
    pub fullscreen: bool,
    /// `--unlock-all` opens every garden for testing. Never saved.
    pub unlock_all: bool,
}

impl Default for Progress {
    fn default() -> Self {
        Self {
            gardens: vec![Record::default(); levels().len()],
            volume: 0.8,
            music: 0.5,
            fullscreen: false,
            unlock_all: false,
        }
    }
}

impl Progress {
    /// The first garden is always open, every other one once the garden before it is done.
    pub fn unlocked(&self, garden: usize) -> bool {
        garden < self.gardens.len()
            && (self.unlock_all || garden == 0 || self.gardens[garden - 1].done)
    }

    /// Keeps every star ever earned and the fastest time.
    pub fn record(&mut self, garden: usize, stars: Stars, time: f32) {
        let Some(r) = self.gardens.get_mut(garden) else {
            return;
        };
        r.done |= stars.done;
        r.fast |= stars.fast;
        r.clean |= stars.clean;
        if stars.done {
            r.best = Some(r.best.map_or(time, |best| best.min(time)));
        }
    }

    pub fn played(&self) -> bool {
        self.gardens.iter().any(|r| r.done)
    }

    /// The first garden not done yet, or the last one when all are.
    pub fn next_garden(&self) -> usize {
        let open = self.gardens.iter().position(|r| !r.done);
        open.unwrap_or(self.gardens.len() - 1)
    }

    pub fn to_text(&self) -> String {
        let mut text = String::from("# Bleat & Tidy, Spielstand\n");
        text += &format!("lautstaerke = {:.1}\n", self.volume);
        text += &format!("musik = {:.1}\n", self.music);
        text += &format!(
            "vollbild = {}\n",
            if self.fullscreen { "ja" } else { "nein" }
        );
        for (i, r) in self.gardens.iter().enumerate() {
            let mut words = Vec::new();
            for (earned, word) in [
                (r.done, "geschafft"),
                (r.fast, "schnell"),
                (r.clean, "sauber"),
            ] {
                if earned {
                    words.push(word.to_string());
                }
            }
            if let Some(best) = r.best {
                words.push(format!("{best:.1}"));
            }
            text += &format!("garten{} = {}\n", i + 1, words.join(" "));
        }
        text
    }

    /// Reads what it understands and keeps the defaults for everything else.
    pub fn from_text(text: &str) -> Self {
        let mut progress = Self::default();
        for line in text.lines() {
            let Some((key, value)) = line.split_once('=') else {
                continue;
            };
            let (key, value) = (key.trim(), value.trim());
            if key == "lautstaerke" || key == "musik" {
                if let Ok(v) = value.parse::<f32>() {
                    let v = v.clamp(0., 1.);
                    if key == "musik" {
                        progress.music = v;
                    } else {
                        progress.volume = v;
                    }
                }
            } else if key == "vollbild" {
                progress.fullscreen = value == "ja";
            } else if let Some(number) = key.strip_prefix("garten") {
                let index = number.parse::<usize>().ok().and_then(|n| n.checked_sub(1));
                let Some(r) = index.and_then(|i| progress.gardens.get_mut(i)) else {
                    continue;
                };
                for word in value.split_whitespace() {
                    match word {
                        "geschafft" => r.done = true,
                        "schnell" => r.fast = true,
                        "sauber" => r.clean = true,
                        _ => r.best = word.parse().ok().filter(|t: &f32| t.is_finite()),
                    }
                }
            }
        }
        progress
    }

    pub fn load() -> Self {
        let text = save_path().and_then(|path| std::fs::read_to_string(path).ok());
        text.map(|t| Self::from_text(&t)).unwrap_or_default()
    }

    pub fn save(&self) {
        let Some(path) = save_path() else {
            return;
        };
        let written = path
            .parent()
            .map_or(Ok(()), std::fs::create_dir_all)
            .and_then(|_| std::fs::write(&path, self.to_text()));
        if let Err(e) = written {
            warn!("Could not save the progress to {}: {e}", path.display());
        }
    }
}

/// %APPDATA%\Bleat & Tidy\spielstand.txt on Windows, ~/.local/share/Bleat & Tidy on Linux.
fn save_path() -> Option<PathBuf> {
    let base = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("XDG_DATA_HOME").map(PathBuf::from))
        .or_else(|| {
            std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/share"))
        })?;
    Some(base.join("Bleat & Tidy").join("spielstand.txt"))
}

/// Writes the stars into the save file the moment a garden ends, also on an online guest.
pub fn record_finish(garden: Res<Garden>, mut progress: ResMut<Progress>, mut was: Local<bool>) {
    if garden.finished && !*was {
        progress.record(garden.level, garden.stars(), garden.time);
        progress.save();
    }
    *was = garden.finished;
}

/// F11 switches between window and fullscreen anywhere in the game.
pub fn fullscreen_key(keys: Res<ButtonInput<KeyCode>>, mut progress: ResMut<Progress>) {
    if keys.just_pressed(KeyCode::F11) {
        progress.fullscreen = !progress.fullscreen;
        progress.save();
    }
}

/// Puts the settings into effect at start and whenever they change.
pub fn apply_settings(
    progress: Res<Progress>,
    mut window: Single<&mut Window, With<PrimaryWindow>>,
) {
    if !progress.is_changed() {
        return;
    }
    let mode = if progress.fullscreen {
        WindowMode::BorderlessFullscreen(MonitorSelection::Current)
    } else {
        WindowMode::Windowed
    };
    if window.mode != mode {
        window.mode = mode;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FAST_AND_DONE: Stars = Stars {
        done: true,
        fast: true,
        clean: false,
    };

    #[test]
    fn gardens_open_one_after_another() {
        let mut p = Progress::default();
        assert!(p.unlocked(0) && !p.unlocked(1));
        assert_eq!(p.next_garden(), 0);
        p.record(0, FAST_AND_DONE, 70.);
        assert!(p.unlocked(1) && !p.unlocked(2));
        assert_eq!(p.next_garden(), 1);
        assert!(!p.unlocked(levels().len()));
        p.unlock_all = true;
        assert!(p.unlocked(levels().len() - 1));
    }

    #[test]
    fn records_keep_every_star_and_the_best_time() {
        let mut p = Progress::default();
        p.record(2, FAST_AND_DONE, 80.);
        let clean = Stars {
            done: true,
            fast: false,
            clean: true,
        };
        p.record(2, clean, 95.);
        assert_eq!(p.gardens[2].stars(), [true, true, true]);
        assert_eq!(p.gardens[2].best, Some(80.));
        p.record(2, clean, 60.);
        assert_eq!(p.gardens[2].best, Some(60.));
        p.record(99, clean, 1.);
    }

    #[test]
    fn the_save_file_survives_the_round_trip() {
        let mut p = Progress {
            volume: 0.3,
            music: 0.7,
            fullscreen: true,
            ..Progress::default()
        };
        p.record(0, FAST_AND_DONE, 63.24);
        p.record(
            3,
            Stars {
                done: true,
                fast: false,
                clean: true,
            },
            101.,
        );
        let text = p.to_text();
        assert!(text.contains("garten1 = geschafft schnell 63.2"), "{text}");
        let back = Progress::from_text(&text);
        assert_eq!(back.gardens[3], p.gardens[3]);
        assert_eq!((back.volume, back.music, back.fullscreen), (0.3, 0.7, true));
        assert!((back.gardens[0].best.unwrap() - 63.24).abs() < 0.1);
    }

    #[test]
    fn a_damaged_save_file_falls_back_to_defaults() {
        let p = Progress::from_text(
            "lautstaerke = laut\ngarten0 = geschafft\ngarten77 = sauber\nquatsch\ngarten2 = schnell nan",
        );
        assert_eq!(p.volume, Progress::default().volume);
        assert_eq!(p.gardens[1].stars(), [false, true, false]);
        assert_eq!(p.gardens[1].best, None);
        assert!(!p.gardens[0].done);
    }
}

//! Background sound. The garden and menu arrangements share a tempo and form, so the garden can
//! fade in at any bar. The Alm has a waltz of its own; under it a stream murmurs and cowbells
//! ring in the distance where a garden has them.

use crate::{
    garden::{Garden, Gust},
    level::World,
    menu::Screen,
    progress::Progress,
};
use bevy::{
    audio::{AudioSinkPlayback, Volume},
    prelude::*,
};

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub enum Music {
    Garden,
    Menu,
    Alm,
    Coast,
    Winter,
}

/// A sound of the surroundings, looping while a garden that has it is played.
#[derive(Component, Clone, Copy)]
pub enum Ambience {
    /// Gardens with water.
    Stream,
    /// Gardens with cows.
    Cowbells,
    /// Gardens with föhn: a soft wind that swells with every gust.
    Foehn,
    Surf,
    Tide,
    Ice,
}

impl Ambience {
    /// Its share of the effects volume.
    fn volume(self, garden: &Garden) -> f32 {
        match self {
            Ambience::Stream => 0.32,
            Ambience::Ice => 0.30 * (garden.animals[0].speed / 4.).clamp(0., 1.),
            Ambience::Surf => 0.30,
            // The water runs off once the garden is finished.
            Ambience::Tide if garden.finished => 0.,
            Ambience::Tide => garden.level().tide.map_or(0., |tide| {
                let since = (garden.time + tide.high + 1.).rem_euclid(tide.period);
                if since < 3.5 {
                    0.38 * (std::f32::consts::PI * since / 3.5).sin()
                } else {
                    0.
                }
            }),
            Ambience::Cowbells => 0.26,
            Ambience::Foehn => match garden.gust() {
                Gust::Calm => 0.07,
                Gust::Soon => 0.3,
                Gust::Blowing => 0.5,
            },
        }
    }
}

pub fn start(mut commands: Commands, assets: Res<AssetServer>) {
    let tracks = [
        (Music::Garden, "audio/music.wav"),
        (Music::Menu, "audio/music_menu.wav"),
        (Music::Alm, "audio/music_alm.wav"),
        (Music::Coast, "audio/music_kueste.wav"),
        (Music::Winter, "audio/music_winter.wav"),
    ];
    let silent = PlaybackSettings::LOOP
        .paused()
        .with_volume(Volume::Linear(0.));
    for (track, path) in tracks {
        commands.spawn((track, AudioPlayer::new(assets.load(path)), silent));
    }
    for (ambience, path) in [
        (Ambience::Stream, "audio/stream.wav"),
        (Ambience::Cowbells, "audio/cowbells.wav"),
        (Ambience::Foehn, "audio/foehn.wav"),
        (Ambience::Surf, "audio/waves.wav"),
        (Ambience::Tide, "audio/tide.wav"),
        (Ambience::Ice, "audio/ice_slide.wav"),
    ] {
        commands.spawn((ambience, AudioPlayer::new(assets.load(path)), silent));
    }
}

/// Moves a sink's volume smoothly towards `target`.
fn fade(sink: &mut AudioSink, target: f32, mix: f32) {
    if sink.is_paused() {
        sink.play();
    }
    let current = sink.volume().to_linear();
    let level = if (current - target).abs() < 0.001 {
        target
    } else {
        current + (target - current) * mix
    };
    if current != level {
        sink.set_volume(Volume::Linear(level));
    }
}

pub fn follow_settings(
    progress: Res<Progress>,
    garden: Res<Garden>,
    screen: Res<State<Screen>>,
    time: Res<Time>,
    mut sinks: Query<(&Music, &mut AudioSink)>,
    mut surroundings: Query<(&Ambience, &mut AudioSink), Without<Music>>,
) {
    // The files decode asynchronously. Start the arrangements' playheads on the same frame.
    if sinks.iter().count() != 5 {
        return;
    }
    let playing = *screen.get() == Screen::Playing;
    let level = garden.level();
    let wanted = match (playing && !garden.paused, level.world) {
        (false, _) => Music::Menu,
        (true, World::Village) => Music::Garden,
        (true, World::Alm) => Music::Alm,
        (true, World::Kueste) => Music::Coast,
        (true, World::Winter) => Music::Winter,
        // Until the spring has its own arrangement it plays the village's.
        (true, World::Fruehling) => Music::Garden,
        (true, World::Sommer) => Music::Garden,
    };
    // The sound switch mutes at once; everything else fades.
    let mix = if garden.sound {
        1. - (-time.delta_secs() * 3.2).exp()
    } else {
        1.
    };
    for (track, mut sink) in &mut sinks {
        let target = if *track == wanted && garden.sound {
            progress.music
        } else {
            0.
        };
        fade(&mut sink, target, mix);
    }
    for (ambience, mut sink) in &mut surroundings {
        let here = match ambience {
            Ambience::Stream => level.walls.iter().any(|w| w.water && !w.tidal),
            Ambience::Surf => level.world == World::Kueste,
            Ambience::Ice => {
                !garden.paused && !garden.finished && garden.on_ice(garden.animals[0].pos)
            }
            Ambience::Tide => level.tide.is_some(),
            Ambience::Cowbells => {
                level.cows.iter().len() > garden.cows.iter().filter(|c| c.stabled).count()
            }
            Ambience::Foehn => level.wind.is_some(),
        };
        let target = if playing && here && garden.sound {
            progress.volume * ambience.volume(&garden)
        } else {
            0.
        };
        fade(&mut sink, target, mix);
    }
}

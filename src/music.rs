//! Background sound. The garden and menu arrangements share a tempo and form, so the garden can
//! fade in at any bar. The Alm has a waltz of its own, and its stream murmurs under the music.

use crate::{garden::Garden, level::World, menu::Screen, progress::Progress};
use bevy::{
    audio::{AudioSinkPlayback, Volume},
    prelude::*,
};

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub enum Music {
    Garden,
    Menu,
    Alm,
}

/// The stream's murmur, heard in gardens with water.
#[derive(Component)]
pub struct Murmur;

/// The murmur's share of the effects volume.
const MURMUR_VOLUME: f32 = 0.32;

pub fn start(mut commands: Commands, assets: Res<AssetServer>) {
    let tracks = [
        (Music::Garden, "audio/music.wav"),
        (Music::Menu, "audio/music_menu.wav"),
        (Music::Alm, "audio/music_alm.wav"),
    ];
    let silent = PlaybackSettings::LOOP
        .paused()
        .with_volume(Volume::Linear(0.));
    for (track, path) in tracks {
        commands.spawn((track, AudioPlayer::new(assets.load(path)), silent));
    }
    commands.spawn((
        Murmur,
        AudioPlayer::new(assets.load("audio/stream.wav")),
        silent,
    ));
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
    mut murmur: Query<&mut AudioSink, (With<Murmur>, Without<Music>)>,
) {
    // The files decode asynchronously. Start the arrangements' playheads on the same frame.
    if sinks.iter().count() != 3 {
        return;
    }
    let playing = *screen.get() == Screen::Playing;
    let level = garden.level();
    let wanted = match (playing && !garden.paused, level.world) {
        (false, _) => Music::Menu,
        (true, World::Village) => Music::Garden,
        (true, World::Alm) => Music::Alm,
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
    let water = level.walls.iter().any(|w| w.water);
    for mut sink in &mut murmur {
        let target = if playing && water && garden.sound {
            progress.volume * MURMUR_VOLUME
        } else {
            0.
        };
        fade(&mut sink, target, mix);
    }
}

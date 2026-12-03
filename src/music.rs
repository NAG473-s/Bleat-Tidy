//! Two arrangements share a tempo and form, so the garden can fade in at any bar.

use crate::{garden::Garden, menu::Screen, progress::Progress};
use bevy::{
    audio::{AudioSinkPlayback, Volume},
    prelude::*,
};

#[derive(Component)]
pub struct Music {
    garden: bool,
}

pub fn start(mut commands: Commands, assets: Res<AssetServer>) {
    for (garden, path) in [(true, "audio/music.wav"), (false, "audio/music_menu.wav")] {
        commands.spawn((
            Music { garden },
            AudioPlayer::new(assets.load(path)),
            PlaybackSettings::LOOP
                .paused()
                .with_volume(Volume::Linear(0.)),
        ));
    }
}

pub fn follow_settings(
    progress: Res<Progress>,
    garden: Res<Garden>,
    screen: Res<State<Screen>>,
    time: Res<Time>,
    mut sinks: Query<(&Music, &mut AudioSink)>,
) {
    // Both files decode asynchronously. Start their playheads on the same frame.
    if sinks.iter().count() != 2 {
        return;
    }
    let in_garden = *screen.get() == Screen::Playing && !garden.paused;
    let mix = 1. - (-time.delta_secs() * 3.2).exp();
    for (track, mut sink) in &mut sinks {
        if sink.is_paused() {
            sink.play();
        }
        let target = if track.garden == in_garden {
            progress.music
        } else {
            0.
        };
        let current = sink.volume().to_linear();
        let level = if !garden.sound || progress.music == 0. {
            0.
        } else if (current - target).abs() < 0.001 {
            target
        } else {
            current + (target - current) * mix
        };
        if current != level {
            sink.set_volume(Volume::Linear(level));
        }
    }
}

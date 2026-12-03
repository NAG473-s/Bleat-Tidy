//! Background music: one quiet loop. Its volume comes from the settings, and it falls silent
//! with the sound switch in the HUD.

use crate::{garden::Garden, progress::Progress};
use bevy::{
    audio::{AudioSinkPlayback, Volume},
    prelude::*,
};

#[derive(Component)]
pub struct Music;

pub fn start(mut commands: Commands, assets: Res<AssetServer>) {
    commands.spawn((
        Music,
        AudioPlayer::new(assets.load("audio/music.wav")),
        PlaybackSettings::LOOP.with_volume(Volume::Linear(0.)),
    ));
}

/// Keeps the loop at the music volume, or silent while the sound is off.
pub fn follow_settings(
    progress: Res<Progress>,
    garden: Res<Garden>,
    mut sinks: Query<&mut AudioSink, With<Music>>,
) {
    let wanted = if garden.sound { progress.music } else { 0. };
    for mut sink in &mut sinks {
        if (sink.volume().to_linear() - wanted).abs() > 0.001 {
            sink.set_volume(Volume::Linear(wanted));
        }
    }
}

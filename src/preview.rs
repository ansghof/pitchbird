//! The preview tone: plays the target note, so the player knows what to sing.
//!
//! It sounds once before the level starts and again whenever T is pressed. The
//! microphone would hear it from the speakers and steer the bird by itself, so
//! it is ignored meanwhile, and the level pauses so that no note is lost.

use std::time::Duration;

use bevy::audio::Volume;
use bevy::prelude::*;

use crate::AppState;
use crate::tuner::TunerTarget;
use crate::voice::MicStatus;

const TONE_SECONDS: f32 = 1.2;
/// The microphone stays ignored this long after the tone, until its echo in
/// the room and the audio still buffered have passed.
const TAIL_SECONDS: f32 = 0.3;

#[derive(Resource, Debug, Default)]
pub struct Preview {
    /// A tone is wanted but has not started yet.
    requested: bool,
    /// Seconds until the microphone counts again.
    remaining: f32,
}

impl Preview {
    /// Whether the game should wait for the tone.
    pub fn active(&self) -> bool {
        self.requested || self.remaining > 0.0
    }

    pub fn request(&mut self) {
        if !self.active() {
            self.requested = true;
        }
    }

    /// Advances time. Returns `true` if the tone has to be started now.
    fn tick(&mut self, dt: f32) -> bool {
        if self.requested {
            self.requested = false;
            self.remaining = TONE_SECONDS + TAIL_SECONDS;
            return true;
        }
        self.remaining = (self.remaining - dt).max(0.0);
        false
    }
}

pub struct PreviewPlugin;

impl Plugin for PreviewPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Preview>()
            .add_systems(OnEnter(AppState::Playing), start_with_tone)
            .add_systems(OnExit(AppState::Playing), stop)
            // After `Update`, where the game picks the target note.
            .add_systems(PostUpdate, run_preview.run_if(in_state(AppState::Playing)));
    }
}

fn start_with_tone(mut preview: ResMut<Preview>) {
    *preview = Preview {
        requested: true,
        remaining: 0.0,
    };
}

fn stop(mut preview: ResMut<Preview>, mut mic: ResMut<MicStatus>) {
    *preview = Preview::default();
    mic.muted = false;
}

fn run_preview(
    mut commands: Commands,
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    target: Res<TunerTarget>,
    mut preview: ResMut<Preview>,
    mut mic: ResMut<MicStatus>,
    mut tones: ResMut<Assets<Pitch>>,
) {
    // No target means the level is over.
    let Some(midi) = target.0 else {
        return;
    };
    if keys.just_pressed(KeyCode::KeyT) {
        preview.request();
    }
    if preview.tick(time.delta_secs()) {
        let tone = Pitch::new(midi_to_hz(midi), Duration::from_secs_f32(TONE_SECONDS));
        commands.spawn((
            DespawnOnExit(AppState::Playing),
            AudioPlayer(tones.add(tone)),
            PlaybackSettings::DESPAWN.with_volume(Volume::Linear(0.4)),
        ));
    }
    mic.muted = preview.active();
}

fn midi_to_hz(midi: f32) -> f32 {
    440.0 * 2.0_f32.powf((midi - 69.0) / 12.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pitch::hz_to_midi;

    #[test]
    fn game_waits_for_the_tone_and_its_tail() {
        let mut preview = Preview::default();
        preview.request();
        assert!(preview.tick(0.1), "starts the tone");
        assert!(!preview.tick(TONE_SECONDS));
        assert!(preview.active(), "still in the tail");
        preview.tick(TAIL_SECONDS + 0.01);
        assert!(!preview.active());
    }

    #[test]
    fn asking_again_while_it_plays_changes_nothing() {
        let mut preview = Preview::default();
        preview.request();
        preview.tick(0.1);
        preview.request();
        assert!(!preview.tick(0.1));
    }

    #[test]
    fn tone_matches_the_target_note() {
        assert_eq!(midi_to_hz(69.0), 440.0);
        assert!((hz_to_midi(midi_to_hz(65.0)) - 65.0).abs() < 0.001);
    }
}

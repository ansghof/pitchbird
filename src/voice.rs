//! The player's voice as seen by the game.
//!
//! For now the pitch comes from the keyboard (arrow keys / W,S) so the game is
//! playable without a microphone. Step 2 replaces the source with real pitch
//! detection; everything downstream only reads [`VoicePitch`].

use bevy::prelude::*;

/// Lowest and highest note the player can sing, set during calibration.
#[derive(Resource, Debug, Clone, Copy)]
pub struct VoiceRange {
    /// Lowest comfortable pitch, as a (fractional) MIDI note number.
    pub low: f32,
    /// Highest comfortable pitch, as a (fractional) MIDI note number.
    pub high: f32,
}

impl Default for VoiceRange {
    fn default() -> Self {
        // C4 to G5, roughly the treble staff, until the player calibrates.
        Self {
            low: 60.0,
            high: 79.0,
        }
    }
}

/// The pitch the player is currently producing, if any.
#[derive(Resource, Debug, Default, Clone, Copy)]
pub struct VoicePitch {
    /// Current pitch as a fractional MIDI note number; `None` while silent.
    pub midi: Option<f32>,
}

/// How fast the keyboard stand-in changes pitch, in semitones per second.
const KEYBOARD_SEMITONES_PER_SECOND: f32 = 12.0;

pub struct VoicePlugin;

impl Plugin for VoicePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<VoiceRange>()
            .init_resource::<VoicePitch>()
            .add_systems(Update, keyboard_pitch);
    }
}

/// Keyboard stand-in for the microphone: hold Up/Down (or W/S) to slide the
/// pitch, release both to fall silent.
fn keyboard_pitch(
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    range: Res<VoiceRange>,
    mut pitch: ResMut<VoicePitch>,
) {
    let up = keys.any_pressed([KeyCode::ArrowUp, KeyCode::KeyW]);
    let down = keys.any_pressed([KeyCode::ArrowDown, KeyCode::KeyS]);
    let sing = keys.pressed(KeyCode::Space);

    if !(up || down || sing) {
        pitch.midi = None;
        return;
    }

    let current = pitch.midi.unwrap_or((range.low + range.high) / 2.0);
    let direction = f32::from(u8::from(up)) - f32::from(u8::from(down));
    let next = current + direction * KEYBOARD_SEMITONES_PER_SECOND * time.delta_secs();
    pitch.midi = Some(next.clamp(range.low - 2.0, range.high + 2.0));
}

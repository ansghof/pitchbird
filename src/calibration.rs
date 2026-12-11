//! Calibration screen: the player sings their lowest and highest comfortable
//! note, which become the [`VoiceRange`] that maps pitch to flight height.
//!
//! A note is accepted once it has been held steadily for a moment (or right
//! away with Enter). The range is stored, and songs only unlock once it is set.

use bevy::prelude::*;

use crate::AppState;
use crate::voice::{Calibrated, MicStatus, VoicePitch, VoiceRange, median};

pub struct CalibrationPlugin;

impl Plugin for CalibrationPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::Calibration), start_calibration)
            .add_systems(
                Update,
                (capture_note, update_prompt)
                    .chain()
                    .run_if(in_state(AppState::Calibration)),
            );
    }
}

/// Which note the player is asked for next.
#[derive(Resource, Debug, Clone, Copy, PartialEq)]
enum CalibrationStep {
    Low,
    High { low: f32 },
}

/// Minimum distance between low and high note (a fifth), so that the bird
/// stays steerable.
const MIN_RANGE: f32 = 7.0;
/// How long a note has to be held to be accepted.
const HOLD_SECONDS: f32 = 1.2;
/// How far the pitch may waver while holding, in semitones.
const HOLD_TOLERANCE: f32 = 0.8;

/// Tracks how long the player has been holding the same note.
#[derive(Resource, Debug, Default)]
struct Hold {
    pitches: Vec<f32>,
    seconds: f32,
}

impl Hold {
    /// Feeds one frame. Returns the note once it was held long enough.
    fn update(&mut self, pitch: Option<f32>, dt: f32) -> Option<f32> {
        let Some(midi) = pitch else {
            *self = Self::default();
            return None;
        };
        if let Some(held) = median(self.pitches.iter().copied())
            && (midi - held).abs() > HOLD_TOLERANCE
        {
            *self = Self::default();
        }
        self.pitches.push(midi);
        self.seconds += dt;
        (self.seconds >= HOLD_SECONDS)
            .then(|| median(self.pitches.iter().copied()))
            .flatten()
    }

    fn progress(&self) -> f32 {
        (self.seconds / HOLD_SECONDS).min(1.0)
    }
}

#[derive(Component)]
struct Prompt;

fn start_calibration(mut commands: Commands) {
    commands.insert_resource(CalibrationStep::Low);
    commands.insert_resource(Hold::default());
    commands
        .spawn((
            DespawnOnExit(AppState::Calibration),
            Node {
                width: percent(100),
                height: percent(100),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                row_gap: px(16),
                ..default()
            },
        ))
        .with_children(|root| {
            root.spawn((
                Prompt,
                Text::default(),
                TextFont::from_font_size(36.0),
                TextColor(Color::srgb(0.15, 0.15, 0.2)),
                TextLayout::justify(Justify::Center),
            ));
            root.spawn((
                Text::new("Ton ruhig halten, bis er übernommen wird."),
                TextFont::from_font_size(20.0),
                TextColor(Color::srgb(0.2, 0.22, 0.28)),
            ));
        });
}

/// Records a note for the current step once it is held, or on Enter.
#[allow(clippy::too_many_arguments)]
fn capture_note(
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    pitch: Res<VoicePitch>,
    mut hold: ResMut<Hold>,
    mut step: ResMut<CalibrationStep>,
    mut range: ResMut<VoiceRange>,
    mut calibrated: ResMut<Calibrated>,
    mut next: ResMut<NextState<AppState>>,
) {
    let held = hold.update(pitch.midi, time.delta_secs());
    let entered = pitch.midi.filter(|_| keys.just_pressed(KeyCode::Enter));
    let Some(midi) = entered.or(held) else {
        return;
    };
    match *step {
        CalibrationStep::Low => {
            *step = CalibrationStep::High { low: midi };
            *hold = Hold::default();
        }
        CalibrationStep::High { low } => {
            if midi - low >= MIN_RANGE {
                *range = VoiceRange { low, high: midi };
                range.store();
                calibrated.0 = true;
                next.set(AppState::Menu);
            }
        }
    }
}

fn update_prompt(
    step: Res<CalibrationStep>,
    pitch: Res<VoicePitch>,
    hold: Res<Hold>,
    mic: Res<MicStatus>,
    mut prompt: Single<&mut Text, With<Prompt>>,
) {
    let ask = match *step {
        CalibrationStep::Low => "Sing deinen tiefsten bequemen Ton".to_string(),
        CalibrationStep::High { low } => format!(
            "Tiefer Ton: {}\nSing jetzt deinen höchsten bequemen Ton\n(mindestens eine Quinte darüber)",
            note_name(low)
        ),
    };
    let heard = match (pitch.midi, *step) {
        (None, _) => "Gehört: –".to_string(),
        (Some(midi), CalibrationStep::High { low }) if midi - low < MIN_RANGE => {
            format!("Gehört: {} (noch zu tief)", note_name(midi))
        }
        (Some(midi), _) => format!(
            "Gehört: {} ({:.0} %)",
            note_name(midi),
            hold.progress() * 100.0
        ),
    };
    let problem = match &mic.error {
        Some(error) => format!("\n\nKein Mikrofon: {error}\nDie Pfeiltasten funktionieren."),
        None => String::new(),
    };
    prompt.0 = format!("{ask}\n\n{heard}{problem}");
}

/// German note name with octave, e.g. "A4" or "Cis5", for a fractional MIDI pitch.
pub fn note_name(midi: f32) -> String {
    spelled_note_name(midi, false)
}

/// Like [`note_name`], naming black keys as flats ("Des", "B") if asked to.
pub fn spelled_note_name(midi: f32, flats: bool) -> String {
    const SHARPS: [&str; 12] = [
        "C", "Cis", "D", "Dis", "E", "F", "Fis", "G", "Gis", "A", "Ais", "H",
    ];
    const FLATS: [&str; 12] = [
        "C", "Des", "D", "Es", "E", "F", "Ges", "G", "As", "A", "B", "H",
    ];
    let names = if flats { FLATS } else { SHARPS };
    let rounded = midi.round() as i32;
    let octave = rounded.div_euclid(12) - 1;
    format!("{}{octave}", names[rounded.rem_euclid(12) as usize])
}

#[cfg(test)]
mod tests {
    use super::{HOLD_SECONDS, Hold, note_name, spelled_note_name};

    #[test]
    fn a_steady_note_is_accepted_after_the_hold_time() {
        let mut hold = Hold::default();
        assert_eq!(hold.update(Some(60.0), HOLD_SECONDS * 0.6), None);
        assert_eq!(hold.update(Some(60.3), HOLD_SECONDS * 0.6), Some(60.3));
    }

    #[test]
    fn changing_the_note_or_pausing_restarts_the_hold() {
        let mut hold = Hold::default();
        hold.update(Some(60.0), HOLD_SECONDS * 0.6);
        assert_eq!(hold.update(Some(64.0), HOLD_SECONDS * 0.6), None);
        assert_eq!(hold.update(None, HOLD_SECONDS), None);
        assert_eq!(hold.update(Some(64.0), HOLD_SECONDS * 0.6), None);
    }

    #[test]
    fn names_reference_pitches() {
        assert_eq!(note_name(69.0), "A4");
        assert_eq!(note_name(60.2), "C4");
        assert_eq!(note_name(70.0), "Ais4");
        assert_eq!(spelled_note_name(70.0, true), "B4");
        assert_eq!(spelled_note_name(63.0, true), "Es4");
        assert_eq!(note_name(71.0), "H4");
    }
}

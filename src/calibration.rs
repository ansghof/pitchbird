//! Calibration screen: the player sings their lowest and highest comfortable
//! note, which become the [`VoiceRange`] that maps pitch to flight height.
//!
//! Step 1 only has the screen and flow; step 2 feeds it real pitch detection.

use bevy::prelude::*;

use crate::AppState;
use crate::voice::{VoicePitch, VoiceRange};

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

#[derive(Component)]
struct Prompt;

fn start_calibration(mut commands: Commands) {
    commands.insert_resource(CalibrationStep::Low);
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
                Text::new("Ton halten und Enter drücken. Esc: zurück zum Menü"),
                TextFont::from_font_size(20.0),
                TextColor(Color::srgb(0.4, 0.4, 0.45)),
            ));
        });
}

/// Pressing Enter while a pitch is held records it for the current step.
fn capture_note(
    keys: Res<ButtonInput<KeyCode>>,
    pitch: Res<VoicePitch>,
    mut step: ResMut<CalibrationStep>,
    mut range: ResMut<VoiceRange>,
    mut next: ResMut<NextState<AppState>>,
) {
    if !keys.just_pressed(KeyCode::Enter) {
        return;
    }
    let Some(midi) = pitch.midi else {
        return;
    };
    match *step {
        CalibrationStep::Low => *step = CalibrationStep::High { low: midi },
        CalibrationStep::High { low } => {
            // Need at least a fifth of range for the bird to be steerable.
            if midi - low >= 7.0 {
                *range = VoiceRange { low, high: midi };
                next.set(AppState::Menu);
            }
        }
    }
}

fn update_prompt(
    step: Res<CalibrationStep>,
    pitch: Res<VoicePitch>,
    mut prompt: Single<&mut Text, With<Prompt>>,
) {
    let ask = match *step {
        CalibrationStep::Low => "Sing deinen tiefsten bequemen Ton",
        CalibrationStep::High { .. } => {
            "Sing jetzt deinen höchsten bequemen Ton\n(mindestens eine Quinte über dem tiefen)"
        }
    };
    let heard = match pitch.midi {
        Some(midi) => format!("Gehört: {}", note_name(midi)),
        None => "Gehört: –".to_string(),
    };
    prompt.0 = format!("{ask}\n\n{heard}");
}

/// German note name with octave, e.g. "A4" or "Cis5", for a fractional MIDI pitch.
pub fn note_name(midi: f32) -> String {
    const NAMES: [&str; 12] = [
        "C", "Cis", "D", "Dis", "E", "F", "Fis", "G", "Gis", "A", "Ais", "H",
    ];
    let rounded = midi.round() as i32;
    let octave = rounded.div_euclid(12) - 1;
    format!("{}{octave}", NAMES[rounded.rem_euclid(12) as usize])
}

#[cfg(test)]
mod tests {
    use super::note_name;

    #[test]
    fn names_reference_pitches() {
        assert_eq!(note_name(69.0), "A4");
        assert_eq!(note_name(60.2), "C4");
        assert_eq!(note_name(70.0), "Ais4");
        assert_eq!(note_name(71.0), "H4");
    }
}

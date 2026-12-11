//! A tuner at the bottom of the playing screen: which note to sing next, and
//! how far off the voice currently is.

use bevy::prelude::*;

use crate::AppState;
use crate::calibration::spelled_note_name;
use crate::level::Song;
use crate::preview::Preview;
use crate::voice::VoicePitch;

/// The pitch the player should sing now, as a MIDI note number.
#[derive(Resource, Default)]
pub struct TunerTarget(pub Option<f32>);

pub struct TunerPlugin;

impl Plugin for TunerPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<TunerTarget>()
            .add_systems(OnEnter(AppState::Playing), spawn_tuner)
            .add_systems(PostUpdate, update_tuner.run_if(in_state(AppState::Playing)));
    }
}

const BAR_WIDTH: f32 = 420.0;
const NEEDLE_WIDTH: f32 = 8.0;
/// Semitones shown to either side of the target.
const SPAN: f32 = 3.0;
/// Within this many semitones the note counts as in tune.
pub const IN_TUNE: f32 = 0.5;

const INK: Color = Color::srgb(0.15, 0.15, 0.2);
const GOOD: Color = Color::srgb(0.15, 0.6, 0.25);
const NEAR: Color = Color::srgb(0.9, 0.6, 0.05);
const FAR: Color = Color::srgb(0.8, 0.2, 0.15);
const PANEL: Color = Color::srgba(0.96, 0.94, 0.88, 0.9);

#[derive(Component)]
struct Readout;

#[derive(Component)]
struct Needle;

fn spawn_tuner(mut commands: Commands) {
    commands
        .spawn((
            DespawnOnExit(AppState::Playing),
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                bottom: px(44),
                justify_content: JustifyContent::Center,
                ..default()
            },
        ))
        .with_children(|root| {
            root.spawn((
                Node {
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: px(10),
                    min_width: px(BAR_WIDTH + 80.0),
                    padding: UiRect::new(px(24), px(24), px(4), px(12)),
                    border_radius: BorderRadius::all(px(14)),
                    ..default()
                },
                BackgroundColor(PANEL),
            ))
            .with_children(spawn_contents);
        });
}

fn spawn_contents(panel: &mut ChildSpawnerCommands) {
    panel.spawn((
        Readout,
        Text::default(),
        TextFont::from_font_size(26.0),
        TextColor(INK),
    ));
    panel
        .spawn((
            Node {
                width: px(BAR_WIDTH),
                height: px(18),
                border_radius: BorderRadius::all(px(9)),
                ..default()
            },
            BackgroundColor(Color::srgb(0.82, 0.80, 0.74)),
        ))
        .with_children(|bar| {
            // The green zone in the middle.
            let zone = BAR_WIDTH * IN_TUNE / SPAN;
            bar.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: px((BAR_WIDTH - zone) / 2.0),
                    width: px(zone),
                    height: percent(100),
                    ..default()
                },
                BackgroundColor(GOOD.with_alpha(0.45)),
            ));
            bar.spawn((
                Needle,
                Node {
                    position_type: PositionType::Absolute,
                    top: px(-7),
                    width: px(NEEDLE_WIDTH),
                    height: px(32),
                    border_radius: BorderRadius::all(px(4)),
                    ..default()
                },
                BackgroundColor(INK),
                Visibility::Hidden,
            ));
        });
}

/// Left edge of the needle for a voice `off` semitones from the target.
fn needle_left(off: f32) -> f32 {
    let t = (off.clamp(-SPAN, SPAN) + SPAN) / (2.0 * SPAN);
    t * BAR_WIDTH - NEEDLE_WIDTH / 2.0
}

/// What to tell a player who is `off` semitones from the target.
fn advice(off: f32) -> String {
    if off.abs() <= IN_TUNE {
        return "Passt!".to_string();
    }
    let direction = if off < 0.0 { "höher" } else { "tiefer" };
    let amount = format!("{:.1}", off.abs()).replace('.', ",");
    format!("{amount} Halbtöne {direction}")
}

fn update_tuner(
    target: Res<TunerTarget>,
    voice: Res<VoicePitch>,
    preview: Res<Preview>,
    song: Res<Song>,
    mut readout: Single<&mut Text, With<Readout>>,
    needle: Single<(&mut Node, &mut BackgroundColor, &mut Visibility), With<Needle>>,
) {
    let (mut node, mut color, mut visibility) = needle.into_inner();
    let off = target.0.zip(voice.midi).map(|(target, sung)| sung - target);

    // Named the way the song writes its notes.
    let note_name = |midi| spelled_note_name(midi, song.flats);
    readout.0 = match (target.0, voice.midi, off) {
        (None, ..) => String::new(),
        (Some(target), ..) if preview.active() => format!("Hör zu: {}", note_name(target)),
        (Some(target), Some(sung), Some(off)) => format!(
            "Ziel: {}    Du: {}    {}",
            note_name(target),
            note_name(sung),
            advice(off)
        ),
        (Some(target), ..) => format!("Ziel: {}    Sing!", note_name(target)),
    };

    let Some(off) = off else {
        *visibility = Visibility::Hidden;
        return;
    };
    *visibility = Visibility::Inherited;
    node.left = px(needle_left(off));
    color.0 = match off.abs() {
        d if d <= IN_TUNE => GOOD,
        d if d <= 1.5 => NEAR,
        _ => FAR,
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn needle_is_centred_in_tune_and_stops_at_the_ends() {
        assert_eq!(needle_left(0.0), (BAR_WIDTH - NEEDLE_WIDTH) / 2.0);
        assert_eq!(needle_left(-12.0), -NEEDLE_WIDTH / 2.0);
        assert_eq!(needle_left(12.0), BAR_WIDTH - NEEDLE_WIDTH / 2.0);
    }

    #[test]
    fn advice_says_which_way_to_go() {
        assert_eq!(advice(0.3), "Passt!");
        assert_eq!(advice(-2.0), "2,0 Halbtöne höher");
        assert_eq!(advice(1.5), "1,5 Halbtöne tiefer");
    }
}

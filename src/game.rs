//! The playing screen: the staff, how voice pitch moves the bird, and the notes
//! it has to eat.
//!
//! The bird stays at a fixed horizontal position while the song scrolls past.

use bevy::prelude::*;

use crate::AppState;
use crate::bird::{self, Bird};
use crate::level::Song;
use crate::notation::{NoteArt, NoteValue};
use crate::preview::Preview;
use crate::staff::{LINE_COUNT, LINE_SPACING, line_y, note_y, pitch_y};
use crate::tuner::TunerTarget;
use crate::voice::{MicStatus, VoicePitch, VoiceRange};

pub struct GamePlugin;

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::Playing), spawn_level)
            .add_systems(
                Update,
                (
                    // The level pauses while the preview tone plays.
                    (fly_bird, play_notes)
                        .chain()
                        .run_if(|preview: Res<Preview>| !preview.active()),
                    aim_tuner,
                    float_popups,
                    update_hud,
                    restart,
                )
                    .chain()
                    .run_if(in_state(AppState::Playing)),
            );
    }
}

/// Horizontal position of the bird on screen.
const BIRD_X: f32 = -320.0;
/// Where notes get eaten: at the beak.
const MOUTH_X: f32 = BIRD_X + 32.0;
/// How far above the top line and below the bottom line the bird can fly.
const FLIGHT_MARGIN: f32 = 1.5 * LINE_SPACING;
/// How quickly the bird follows the target height (higher is snappier).
const FOLLOW_RATE: f32 = 10.0;
/// Sink speed while the player is silent, in world units per second.
const SINK_SPEED: f32 = 120.0;
/// How fast the notes approach, in world units per second.
const SCROLL_SPEED: f32 = 180.0;
/// A note can be caught from this far in front of the mouth.
const CATCH_WIDTH: f32 = 40.0;

const INK: Color = Color::srgb(0.15, 0.15, 0.2);
/// The background, used for the inside of open note heads.
const PAPER: Color = Color::srgb(0.96, 0.94, 0.88);
const GREY: Color = Color::srgb(0.4, 0.4, 0.45);

/// Progress through the current level.
#[derive(Resource, Default)]
struct Progress {
    seconds: f32,
    /// Semitones between what is written and what the player sings.
    transpose: f32,
    score: u32,
    eaten: usize,
    resolved: usize,
    total: usize,
}

impl Progress {
    fn finished(&self) -> bool {
        self.resolved == self.total
    }
}

/// A note flying towards the bird.
#[derive(Component)]
struct Note {
    /// The written pitch.
    midi: u8,
    time: f32,
    y: f32,
    /// Closest the bird has been while the note was in reach.
    best_miss: f32,
}

/// A short rating that floats up where a note was.
#[derive(Component)]
struct Popup {
    age: f32,
}

#[derive(Component)]
struct ScoreText;

#[derive(Component)]
struct ResultText;

/// Lowest and highest flight height.
fn flight_span() -> (f32, f32) {
    (
        line_y(0) - FLIGHT_MARGIN,
        line_y(LINE_COUNT - 1) + FLIGHT_MARGIN,
    )
}

/// Height the bird aims for when the player sings `midi`: singing a note
/// (shifted by `transpose`) puts the bird exactly on it.
fn target_height(midi: f32, transpose: f32) -> f32 {
    let (bottom, top) = flight_span();
    pitch_y(midi - transpose).clamp(bottom, top)
}

/// Points and rating for passing a note at the given vertical distance, or
/// `None` if it was missed.
fn rate(distance: f32) -> Option<(u32, &'static str)> {
    match distance {
        d if d <= 7.0 => Some((100, "Perfekt!")),
        d if d <= 15.0 => Some((70, "Gut")),
        d if d <= 26.0 => Some((40, "Knapp")),
        _ => None,
    }
}

fn spawn_level(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    range: Res<VoiceRange>,
    song: Res<Song>,
) {
    for line in 0..LINE_COUNT {
        commands.spawn((
            DespawnOnExit(AppState::Playing),
            Sprite::from_color(INK.with_alpha(0.6), Vec2::new(4000.0, 2.0)),
            Transform::from_xyz(0.0, line_y(line), 0.0),
        ));
    }

    bird::spawn(
        &mut commands,
        &mut meshes,
        &mut materials,
        Vec2::new(BIRD_X, line_y(0)),
    );

    commands.insert_resource(Progress {
        transpose: song.transpose(&range),
        total: song.notes.len(),
        ..default()
    });

    let art = NoteArt::new(&mut meshes, &mut materials, INK, PAPER);
    for note in &song.notes {
        let head_y = note_y(note.midi);
        commands
            .spawn((
                DespawnOnExit(AppState::Playing),
                Note {
                    midi: note.midi,
                    time: note.time,
                    // Where the bird is when singing it; sharps sit above
                    // the position they are written at.
                    y: pitch_y(f32::from(note.midi)),
                    best_miss: f32::INFINITY,
                },
                // Off screen until the first update places it.
                Transform::from_xyz(10_000.0, head_y, 5.0),
                Visibility::default(),
            ))
            .with_children(|parent| {
                art.draw(parent, note.midi, NoteValue::from_beats(note.beats));
            });
    }

    commands.spawn((
        DespawnOnExit(AppState::Playing),
        ScoreText,
        Text::default(),
        TextFont::from_font_size(30.0),
        TextColor(INK),
        Node {
            position_type: PositionType::Absolute,
            left: px(16),
            top: px(12),
            ..default()
        },
    ));
    commands.spawn((
        DespawnOnExit(AppState::Playing),
        ResultText,
        Text::default(),
        TextFont::from_font_size(40.0),
        TextColor(INK),
        TextLayout::justify(Justify::Center),
        Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            top: percent(12),
            ..default()
        },
    ));
    commands.spawn((
        DespawnOnExit(AppState::Playing),
        Text::new(
            "Sing den angezeigten Ton, um die Note zu fressen (oder Pfeil hoch/runter). T: Ton anhören. Esc: Menü",
        ),
        TextFont::from_font_size(18.0),
        TextColor(GREY),
        Node {
            position_type: PositionType::Absolute,
            left: px(16),
            bottom: px(12),
            ..default()
        },
    ));
}

fn fly_bird(
    time: Res<Time>,
    voice: Res<VoicePitch>,
    progress: Res<Progress>,
    mut bird: Single<&mut Transform, With<Bird>>,
) {
    let (bottom, _) = flight_span();
    let dt = time.delta_secs();
    let y = &mut bird.translation.y;
    match voice.midi {
        Some(midi) => {
            let target = target_height(midi, progress.transpose);
            *y += (target - *y) * (1.0 - (-FOLLOW_RATE * dt).exp());
        }
        None => *y = (*y - SINK_SPEED * dt).max(bottom),
    }
}

/// Moves the notes and decides, as each passes the mouth, whether it was eaten.
fn play_notes(
    mut commands: Commands,
    time: Res<Time>,
    voice: Res<VoicePitch>,
    mut progress: ResMut<Progress>,
    bird: Single<(&mut Bird, &Transform), Without<Note>>,
    mut notes: Query<(Entity, &mut Note, &mut Transform)>,
) {
    progress.seconds += time.delta_secs();
    let (mut bird, bird_transform) = bird.into_inner();

    for (entity, mut note, mut transform) in &mut notes {
        let x = MOUTH_X + (note.time - progress.seconds) * SCROLL_SPEED;
        transform.translation.x = x;

        // Only a singing bird eats, so that sinking silently scores nothing.
        let in_reach = (x - MOUTH_X).abs() <= CATCH_WIDTH;
        if in_reach && voice.midi.is_some() {
            let distance = (bird_transform.translation.y - note.y).abs();
            note.best_miss = note.best_miss.min(distance);
        }

        // Eaten at the mouth if close enough; otherwise it may still be caught
        // until it is out of reach.
        let rating = rate(note.best_miss);
        let (eat, missed) = (
            x <= MOUTH_X && rating.is_some(),
            x < MOUTH_X - CATCH_WIDTH && rating.is_none(),
        );
        if !(eat || missed) {
            continue;
        }
        progress.resolved += 1;
        if let (true, Some((points, word))) = (eat, rating) {
            progress.score += points;
            progress.eaten += 1;
            bird.chomp();
            commands.spawn((
                DespawnOnExit(AppState::Playing),
                Popup { age: 0.0 },
                Text2d::new(format!("{word} +{points}")),
                TextFont::from_font_size(24.0),
                TextColor(Color::srgb(0.15, 0.5, 0.2)),
                Transform::from_xyz(MOUTH_X + 30.0, note.y + 40.0, 20.0),
            ));
            commands.entity(entity).despawn();
        } else {
            // A missed note keeps scrolling, but is no longer judged.
            commands
                .entity(entity)
                .remove::<Note>()
                .insert(Missed { time: note.time });
        }
    }
}

/// Points the tuner at the next note that can still be eaten.
fn aim_tuner(progress: Res<Progress>, notes: Query<&Note>, mut target: ResMut<TunerTarget>) {
    target.0 = notes
        .iter()
        .min_by(|a, b| a.time.total_cmp(&b.time))
        .map(|note| f32::from(note.midi) + progress.transpose);
}

/// A note the bird did not catch, on its way off the screen.
#[derive(Component)]
struct Missed {
    time: f32,
}

fn float_popups(
    mut commands: Commands,
    time: Res<Time>,
    progress: Res<Progress>,
    mut popups: Query<(Entity, &mut Popup, &mut Transform, &mut TextColor)>,
    mut missed: Query<(&Missed, &mut Transform), Without<Popup>>,
) {
    for (entity, mut popup, mut transform, mut color) in &mut popups {
        popup.age += time.delta_secs();
        transform.translation.y += 50.0 * time.delta_secs();
        color.0.set_alpha(1.0 - popup.age);
        if popup.age >= 1.0 {
            commands.entity(entity).despawn();
        }
    }
    for (note, mut transform) in &mut missed {
        transform.translation.x = MOUTH_X + (note.time - progress.seconds) * SCROLL_SPEED;
    }
}

fn update_hud(
    progress: Res<Progress>,
    mic: Res<MicStatus>,
    mut score: Single<&mut Text, (With<ScoreText>, Without<ResultText>)>,
    mut result: Single<&mut Text, (With<ResultText>, Without<ScoreText>)>,
) {
    score.0 = format!("Punkte: {}", progress.score);
    if let Some(error) = &mic.error {
        score.0 += &format!("\nKein Mikrofon: {error}");
    }
    result.0 = if progress.finished() {
        format!(
            "Geschafft! {} von {} Noten, {} Punkte\nEnter: nochmal    Esc: Menü",
            progress.eaten, progress.total, progress.score
        )
    } else {
        String::new()
    };
}

fn restart(
    keys: Res<ButtonInput<KeyCode>>,
    progress: Res<Progress>,
    mut next: ResMut<NextState<AppState>>,
) {
    if progress.finished() && keys.just_pressed(KeyCode::Enter) {
        // Re-entering the state rebuilds the level.
        next.set(AppState::Playing);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn singing_a_transposed_note_puts_the_bird_on_it() {
        for midi in [60u8, 62, 64, 65, 67, 69] {
            assert_eq!(target_height(f32::from(midi) - 12.0, -12.0), note_y(midi));
        }
    }

    #[test]
    fn bird_stays_within_the_flight_span() {
        let (bottom, top) = flight_span();
        assert_eq!(target_height(20.0, 0.0), bottom);
        assert_eq!(target_height(110.0, 0.0), top);
    }

    #[test]
    fn closer_passes_score_more() {
        assert_eq!(rate(0.0).map(|r| r.0), Some(100));
        assert_eq!(rate(12.0).map(|r| r.0), Some(70));
        assert_eq!(rate(24.0).map(|r| r.0), Some(40));
        assert_eq!(rate(48.0), None);
        assert_eq!(rate(f32::INFINITY), None);
    }
}

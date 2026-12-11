//! The playing screen: the staff, how voice pitch moves the bird, and the notes
//! it has to eat.
//!
//! The bird stays at a fixed horizontal position while the song scrolls past.

use bevy::prelude::*;
use bevy::ui_widgets::{Activate, Button};

use crate::AppState;
use crate::bird::{self, Bird};
use crate::level::{LevelNote, Song};
use crate::notation::{NoteArt, NoteValue, written_y};
use crate::particles;
use crate::preview::Preview;
use crate::results::Summary;
use crate::scoring::{self, Tally};
use crate::settings::Settings;
use crate::staff::{LINE_COUNT, LINE_SPACING, line_y, pitch_y};
use crate::tuner::TunerTarget;
use crate::voice::{MicStatus, VoicePitch, VoiceRange};

pub struct GamePlugin;

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Session>()
            // Coming from the menu, a song starts with its first verse.
            .add_systems(OnEnter(AppState::Menu), |mut session: ResMut<Session>| {
                *session = Session::default();
            })
            .add_systems(OnEnter(AppState::Playing), spawn_level)
            .add_systems(
                Update,
                (
                    // The level pauses while the preview tone plays.
                    (fly_bird, play_notes, scroll_passing)
                        .chain()
                        .run_if(|preview: Res<Preview>| !preview.active()),
                    aim_tuner,
                    highlight_lyrics,
                    float_popups,
                    update_hud,
                    offer_next_verse,
                    continue_with_enter,
                    end_song,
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
pub const SCROLL_SPEED: f32 = 180.0;
/// Height of the sheet behind the staff; covers everywhere the bird can fly.
const SHEET_HEIGHT: f32 = 430.0;
/// The sheet reaches a little further down, to hold the lyrics.
const SHEET_Y: f32 = -15.0;
/// A note can be caught from this far in front of the mouth to this far past
/// it, or half way to the next note if that is closer.
const CATCH_WIDTH: f32 = 40.0;

/// Height of the lyrics: below the bird, even when it is at its lowest.
const LYRICS_Y: f32 = -210.0;

const INK: Color = Color::srgb(0.15, 0.15, 0.2);
const BUTTON: Color = Color::srgb(0.20, 0.33, 0.55);
/// Rating colours: in tune, or only nearly.
const GOOD: Color = Color::srgb(0.08, 0.48, 0.16);
const SO_SO: Color = Color::srgb(0.62, 0.38, 0.05);
/// The syllable to sing now.
const SINGING: Color = Color::srgb(0.85, 0.35, 0.02);
/// The background, used for the inside of open note heads.
const PAPER: Color = Color::srgb(0.96, 0.94, 0.88);

/// How long the last note's sparks get before the results show, in seconds.
const END_PAUSE: f32 = 1.5;

/// What carries over from one verse of a song to the next.
#[derive(Resource, Default)]
struct Session {
    /// The verse being sung, counted from 0.
    verse: usize,
    combo: u32,
    /// Points and marks from the verses before this one.
    tally: Tally,
}

/// Progress through the current verse.
#[derive(Resource, Default)]
pub struct Progress {
    /// Time in the song, which passes faster or slower with the tempo setting.
    pub seconds: f32,
    /// Semitones between what is written and what the player sings.
    transpose: f32,
    tally: Tally,
    /// Notes sung in tune in a row, up to now.
    combo: u32,
    eaten: usize,
    resolved: usize,
    total: usize,
    /// Whether another verse follows.
    more_verses: bool,
    /// Seconds since the last note of the song passed.
    ended_for: f32,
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
    /// How far before and after the mouth the voice counts for this note.
    reach: (f32, f32),
    /// How many semitones off the voice was, while in reach.
    errors: Vec<f32>,
    /// When the voice first reached the note, in seconds after its beat.
    onset: Option<f32>,
}

/// A syllable of the lyrics, lit up while its note is to be sung.
#[derive(Component)]
struct Syllable {
    from: f32,
    until: f32,
}

/// A short rating that floats up where a note was.
#[derive(Component)]
struct Popup {
    age: f32,
}

#[derive(Component)]
struct ScoreText;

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

fn spawn_level(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    range: Res<VoiceRange>,
    session: Res<Session>,
    song: Res<Song>,
) {
    // A sheet of paper behind the staff, so the notes stand out from the
    // landscape.
    commands.spawn((
        DespawnOnExit(AppState::Playing),
        Sprite::from_color(PAPER.with_alpha(0.86), Vec2::new(8000.0, SHEET_HEIGHT)),
        Transform::from_xyz(0.0, SHEET_Y, -5.0),
    ));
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

    let transposition = song.transpose(&range);
    if let Some(notice) = transposition.notice() {
        spawn_notice(&mut commands, notice);
    }

    commands.insert_resource(Progress {
        transpose: transposition.semitones,
        total: song.notes.len(),
        tally: session.tally,
        combo: session.combo,
        more_verses: session.verse + 1 < song.verse_count(),
        ..default()
    });

    let art = NoteArt::new(&mut meshes, &mut materials, INK, PAPER);
    for (index, note) in song.notes.iter().enumerate() {
        let head_y = written_y(note.midi, song.flats);
        // Half the way to a neighbour at most, so that no moment counts twice.
        let share = |other: Option<&LevelNote>| {
            other.map_or(CATCH_WIDTH, |other| {
                ((other.time - note.time).abs() * SCROLL_SPEED / 2.0).min(CATCH_WIDTH)
            })
        };
        let reach = (
            share(index.checked_sub(1).map(|i| &song.notes[i])),
            share(song.notes.get(index + 1)),
        );
        commands
            .spawn((
                DespawnOnExit(AppState::Playing),
                Note {
                    midi: note.midi,
                    time: note.time,
                    // Where the bird is when singing it; sharps sit above
                    // the position they are written at.
                    y: pitch_y(f32::from(note.midi)),
                    reach,
                    errors: Vec::new(),
                    onset: None,
                },
                // Off screen until the first update places it.
                Transform::from_xyz(10_000.0, head_y, 5.0),
                Visibility::default(),
            ))
            .with_children(|parent| {
                let value = NoteValue::from_beats(note.beats);
                art.draw(parent, note.midi, value, song.flats);
            });
    }

    for rest in &song.rests {
        commands
            .spawn((
                DespawnOnExit(AppState::Playing),
                Passing { time: rest.time },
                Transform::from_xyz(10_000.0, line_y(LINE_COUNT / 2), 5.0),
                Visibility::default(),
            ))
            .with_children(|parent| art.draw_rest(parent, rest.beats));
    }

    if let Some(words) = song.verses.get(session.verse) {
        for (index, (note, word)) in song.notes.iter().zip(words).enumerate() {
            // A syllable stays lit until the next one starts.
            let until = (song.notes.iter().zip(words).skip(index + 1))
                .find(|(_, word)| !word.is_empty())
                .map_or(note.time + 2.0, |(next, _)| next.time);
            commands.spawn((
                DespawnOnExit(AppState::Playing),
                Syllable {
                    from: note.time,
                    until,
                },
                Passing { time: note.time },
                Text2d::new(word.clone()),
                TextFont::from_font_size(20.0),
                TextColor(INK),
                Transform::from_xyz(10_000.0, LYRICS_Y, 6.0),
            ));
        }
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
        Text::new(
            "Sing den angezeigten Ton, um die Note zu fressen (oder Pfeil hoch/runter). T: Ton anhören. Esc: Menü",
        ),
        TextFont::from_font_size(18.0),
        TextColor(INK),
        Node {
            position_type: PositionType::Absolute,
            left: px(16),
            bottom: px(12),
            padding: UiRect::axes(px(10), px(4)),
            border_radius: BorderRadius::all(px(8)),
            ..default()
        },
        BackgroundColor(PAPER.with_alpha(0.86)),
    ));
}

/// A message at the top of the screen, centred.
fn spawn_notice(commands: &mut Commands, notice: String) {
    commands
        .spawn((
            DespawnOnExit(AppState::Playing),
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                top: px(12),
                justify_content: JustifyContent::Center,
                ..default()
            },
        ))
        .with_child((
            Text::new(notice),
            TextFont::from_font_size(20.0),
            TextColor(INK),
            TextLayout::justify(Justify::Center),
            Node {
                padding: UiRect::axes(px(14), px(6)),
                border_radius: BorderRadius::all(px(10)),
                ..default()
            },
            BackgroundColor(PAPER.with_alpha(0.92)),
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

/// Moves the notes, listens while each passes the mouth, and then judges it.
fn play_notes(
    mut commands: Commands,
    time: Res<Time>,
    settings: Res<Settings>,
    voice: Res<VoicePitch>,
    mut progress: ResMut<Progress>,
    mut bird: Single<&mut Bird>,
    mut notes: Query<(Entity, &mut Note, &mut Transform)>,
) {
    progress.seconds += time.delta_secs() * settings.speed();

    for (entity, mut note, mut transform) in &mut notes {
        let x = MOUTH_X + (note.time - progress.seconds) * SCROLL_SPEED;
        transform.translation.x = x;

        let (before, after) = note.reach;
        if (MOUTH_X - after..=MOUTH_X + before).contains(&x)
            && let Some(sung) = voice.midi
        {
            let wanted = f32::from(note.midi) + progress.transpose;
            let error = (sung - wanted).abs();
            note.errors.push(error);
            if error <= scoring::MISS {
                let delay = progress.seconds - note.time;
                note.onset.get_or_insert(delay);
            }
        }
        if x >= MOUTH_X - after {
            continue;
        }

        progress.resolved += 1;
        let verdict = scoring::judge(&note.errors);
        progress.combo = match verdict {
            Some(v) if v.in_tune => progress.combo + 1,
            _ => 0,
        };
        progress.tally.best_combo = progress.tally.best_combo.max(progress.combo);
        let timing = note.onset.map_or(0.0, scoring::timing);
        progress.tally.add(verdict.map(|v| (v, timing)));

        let Some(verdict) = verdict else {
            // A missed note keeps scrolling, but is no longer judged.
            commands
                .entity(entity)
                .remove::<Note>()
                .insert(Passing { time: note.time });
            continue;
        };
        let multiplier = scoring::multiplier(progress.combo);
        let points = verdict.points * multiplier;
        progress.tally.score += points;
        progress.eaten += 1;
        bird.chomp();
        if verdict.in_tune {
            particles::burst(&mut commands, Vec2::new(MOUTH_X, note.y), multiplier);
        }
        commands.spawn((
            DespawnOnExit(AppState::Playing),
            Popup { age: 0.0 },
            Text2d::new(format!("{} +{points}", verdict.word)),
            TextFont::from_font_size(if verdict.in_tune { 28.0 } else { 22.0 }),
            TextColor(if verdict.in_tune { GOOD } else { SO_SO }),
            Transform::from_xyz(MOUTH_X + 40.0, note.y + 40.0, 40.0),
        ));
        commands.entity(entity).despawn();
    }
}

fn highlight_lyrics(progress: Res<Progress>, mut syllables: Query<(&Syllable, &mut TextColor)>) {
    // A moment early, as the eye needs to get there.
    let now = progress.seconds + 0.05;
    for (syllable, mut color) in &mut syllables {
        let lit = (syllable.from..syllable.until).contains(&now);
        let wanted = if lit { SINGING } else { INK };
        if color.0 != wanted {
            color.0 = wanted;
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

/// Something that just scrolls by: a rest, or a note the bird did not catch.
#[derive(Component)]
struct Passing {
    time: f32,
}

fn scroll_passing(progress: Res<Progress>, mut passing: Query<(&Passing, &mut Transform)>) {
    for (item, mut transform) in &mut passing {
        transform.translation.x = MOUTH_X + (item.time - progress.seconds) * SCROLL_SPEED;
    }
}

fn float_popups(
    mut commands: Commands,
    time: Res<Time>,
    mut popups: Query<(Entity, &mut Popup, &mut Transform, &mut TextColor)>,
) {
    for (entity, mut popup, mut transform, mut color) in &mut popups {
        popup.age += time.delta_secs();
        transform.translation.y += 50.0 * time.delta_secs();
        color.0.set_alpha(1.0 - popup.age);
        if popup.age >= 1.0 {
            commands.entity(entity).despawn();
        }
    }
}

fn update_hud(
    progress: Res<Progress>,
    session: Res<Session>,
    song: Res<Song>,
    mic: Res<MicStatus>,
    mut score: Single<&mut Text, With<ScoreText>>,
) {
    score.0 = format!("Punkte: {}", progress.tally.score);
    if song.verse_count() > 1 {
        let verse = session.verse + 1;
        score.0 += &format!("    Strophe {verse} von {}", song.verse_count());
    }
    if progress.combo >= 2 {
        score.0 += &format!("\nKombo {}", progress.combo);
        let multiplier = scoring::multiplier(progress.combo);
        if multiplier > 1 {
            score.0 += &format!("  ×{multiplier}");
        }
    }
    if let Some(error) = &mic.error {
        score.0 += &format!("\nKein Mikrofon: {error}");
    }
}

/// The buttons asking what to do after a verse.
#[derive(Component, Clone, Copy)]
enum AfterVerse {
    NextVerse,
    Stop,
}

/// Marks the question, so that it is only asked once.
#[derive(Component)]
struct NextVersePrompt;

fn offer_next_verse(
    mut commands: Commands,
    progress: Res<Progress>,
    session: Res<Session>,
    prompts: Query<(), With<NextVersePrompt>>,
) {
    if !(progress.finished() && progress.more_verses && prompts.is_empty()) {
        return;
    }
    let verse = session.verse + 1;
    let question = format!(
        "Strophe {verse} geschafft! {} von {} Noten, {} Punkte\nMöchtest du die nächste Strophe singen?",
        progress.eaten, progress.total, progress.tally.score
    );
    commands
        .spawn((
            DespawnOnExit(AppState::Playing),
            NextVersePrompt,
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            GlobalZIndex(10),
        ))
        .with_children(|screen| {
            screen
                .spawn((
                    Node {
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        row_gap: px(20),
                        padding: UiRect::all(px(28)),
                        border_radius: BorderRadius::all(px(18)),
                        ..default()
                    },
                    BackgroundColor(PAPER),
                    BoxShadow::new(Color::BLACK.with_alpha(0.3), px(0), px(6), px(0), px(20)),
                ))
                .with_children(|panel| {
                    panel.spawn((
                        Text::new(question),
                        TextFont::from_font_size(28.0),
                        TextColor(INK),
                        TextLayout::justify(Justify::Center),
                    ));
                    panel
                        .spawn(Node {
                            column_gap: px(16),
                            ..default()
                        })
                        .with_children(|row| {
                            for (label, choice) in [
                                ("Nächste Strophe (Enter)", AfterVerse::NextVerse),
                                ("Aufhören", AfterVerse::Stop),
                            ] {
                                row.spawn((
                                    Button,
                                    choice,
                                    Node {
                                        width: px(280),
                                        height: px(56),
                                        justify_content: JustifyContent::Center,
                                        align_items: AlignItems::Center,
                                        border_radius: BorderRadius::all(px(12)),
                                        ..default()
                                    },
                                    BackgroundColor(BUTTON),
                                ))
                                .with_child((
                                    Text::new(label),
                                    TextFont::from_font_size(21.0),
                                    TextColor(Color::WHITE),
                                ))
                                .observe(on_after_verse);
                            }
                        });
                });
        });
}

fn on_after_verse(
    activate: On<Activate>,
    choices: Query<&AfterVerse>,
    progress: Res<Progress>,
    song: Res<Song>,
    mut session: ResMut<Session>,
    mut summary: ResMut<Summary>,
    mut next: ResMut<NextState<AppState>>,
) {
    match choices.get(activate.entity) {
        Ok(AfterVerse::NextVerse) => next_verse(&progress, &mut session, &mut next),
        Ok(AfterVerse::Stop) => {
            show_results(&progress, &song, &mut session, &mut summary, &mut next);
        }
        Err(_) => {}
    }
}

/// Ends the song after its last verse.
fn end_song(
    time: Res<Time>,
    song: Res<Song>,
    mut progress: ResMut<Progress>,
    mut session: ResMut<Session>,
    mut summary: ResMut<Summary>,
    mut next: ResMut<NextState<AppState>>,
) {
    if !progress.finished() || progress.more_verses {
        return;
    }
    progress.ended_for += time.delta_secs();
    if progress.ended_for >= END_PAUSE {
        show_results(&progress, &song, &mut session, &mut summary, &mut next);
    }
}

fn show_results(
    progress: &Progress,
    song: &Song,
    session: &mut Session,
    summary: &mut Summary,
    next: &mut NextState<AppState>,
) {
    *summary = Summary {
        title: song.title.clone(),
        tally: progress.tally,
    };
    // Singing it again starts from the beginning.
    *session = Session::default();
    next.set(AppState::Results);
}

fn next_verse(progress: &Progress, session: &mut Session, next: &mut NextState<AppState>) {
    session.verse += 1;
    session.combo = progress.combo;
    session.tally = progress.tally;
    // Re-entering the state rebuilds the level.
    next.set(AppState::Playing);
}

/// Enter goes on to the next verse.
fn continue_with_enter(
    keys: Res<ButtonInput<KeyCode>>,
    progress: Res<Progress>,
    mut session: ResMut<Session>,
    mut next: ResMut<NextState<AppState>>,
) {
    if progress.finished() && progress.more_verses && keys.just_pressed(KeyCode::Enter) {
        next_verse(&progress, &mut session, &mut next);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::staff::note_y;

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
}

//! Main menu: pick a song (or drop a MIDI file onto the window), calibrate the
//! voice range, or change the settings.

use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, Button};
use bevy::window::FileDragAndDrop;

use crate::AppState;
use crate::level::Song;
use crate::songs;
use crate::voice::Calibrated;

pub struct MenuPlugin;

impl Plugin for MenuPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::Menu), spawn_menu)
            .add_systems(
                Update,
                (hover_colors, load_dropped_song).run_if(in_state(AppState::Menu)),
            )
            .add_systems(Update, back_to_menu.run_if(not(in_state(AppState::Menu))));
    }
}

/// What a menu button does when pressed.
#[derive(Component, Clone, Copy)]
enum MenuAction {
    /// Play the built-in song with this index.
    Play(usize),
    Calibrate,
    Settings,
}

/// The line below the buttons: how to load a file, or why that failed.
#[derive(Component)]
struct Hint;

const INK: Color = Color::srgb(0.15, 0.15, 0.2);
const GREY: Color = Color::srgb(0.2, 0.22, 0.28);
/// Wide enough for the longest song title with room to spare.
const BUTTON_WIDTH: f32 = 420.0;
const BUTTON_IDLE: Color = Color::srgb(0.20, 0.33, 0.55);
const BUTTON_HOVER: Color = Color::srgb(0.27, 0.43, 0.70);
/// A button that should be pressed next.
const BUTTON_CALL: Color = Color::srgb(0.82, 0.40, 0.08);
const BUTTON_LOCKED: Color = Color::srgb(0.62, 0.64, 0.70);

fn spawn_menu(mut commands: Commands, calibrated: Res<Calibrated>) {
    let calibrated = calibrated.0;
    let (songs_look, calibrate_look) = if calibrated {
        (Look::Normal, Look::Normal)
    } else {
        (Look::Locked, Look::Call)
    };
    commands
        .spawn((
            DespawnOnExit(AppState::Menu),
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
                Text::new("Pitchbird"),
                TextFont::from_font_size(56.0),
                TextColor(INK),
            ));
            if !calibrated {
                root.spawn((
                    Text::new("Bevor es losgeht: Sing kurz deinen tiefsten und höchsten Ton,\ndamit die Lieder zu deiner Stimme passen."),
                    TextFont::from_font_size(22.0),
                    TextColor(INK),
                    TextLayout::justify(Justify::Center),
                ));
            }
            // The songs in two columns.
            root.spawn(Node {
                width: px(2.0 * BUTTON_WIDTH + 20.0),
                flex_wrap: FlexWrap::Wrap,
                justify_content: JustifyContent::Center,
                column_gap: px(16),
                row_gap: px(10),
                ..default()
            })
            .with_children(|grid| {
                for (index, song) in songs::ALL.iter().enumerate() {
                    let label = if song.is_fast() {
                        format!("{} (schnell)", song.title)
                    } else {
                        song.title.to_string()
                    };
                    button(grid, &label, MenuAction::Play(index), songs_look);
                }
            });
            root.spawn(Node {
                column_gap: px(16),
                ..default()
            })
            .with_children(|row| {
                button(row, "Stimme kalibrieren", MenuAction::Calibrate, calibrate_look);
                button(row, "Einstellungen", MenuAction::Settings, Look::Normal);
            });
            // Browsers do not hand dropped files to the game.
            let hint = if cfg!(target_arch = "wasm32") {
                ""
            } else {
                "Eigenes Lied: zieh eine MIDI-Datei (.mid) ins Fenster"
            };
            root.spawn((
                Hint,
                Text::new(hint),
                TextFont::from_font_size(20.0),
                TextColor(GREY),
            ));
        });
}

/// How a button is offered.
#[derive(Clone, Copy, PartialEq)]
enum Look {
    Normal,
    /// Greyed out and without effect.
    Locked,
    /// What to press next.
    Call,
}

/// Marks the button that is called out, so that hovering keeps its colour.
#[derive(Component)]
struct Call;

fn button(parent: &mut ChildSpawnerCommands, label: &str, action: MenuAction, look: Look) {
    let node = Node {
        width: px(BUTTON_WIDTH),
        height: px(48),
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        border_radius: BorderRadius::all(px(12)),
        ..default()
    };
    let text = (
        Text::new(label),
        TextFont::from_font_size(21.0),
        TextColor(Color::WHITE),
    );
    if look == Look::Locked {
        parent
            .spawn((node, BackgroundColor(BUTTON_LOCKED)))
            .with_child(text);
        return;
    }
    let color = if look == Look::Call {
        BUTTON_CALL
    } else {
        BUTTON_IDLE
    };
    let mut button = parent.spawn((
        Button,
        Hovered::default(),
        action,
        node,
        BackgroundColor(color),
    ));
    if look == Look::Call {
        button.insert(Call);
    }
    button.with_child(text).observe(on_activate);
}

fn on_activate(
    activate: On<Activate>,
    actions: Query<&MenuAction>,
    mut song: ResMut<Song>,
    mut next: ResMut<NextState<AppState>>,
) {
    match actions.get(activate.entity) {
        Ok(&MenuAction::Play(index)) => {
            *song = Song::built_in(&songs::ALL[index]);
            next.set(AppState::Playing);
        }
        Ok(MenuAction::Calibrate) => next.set(AppState::Calibration),
        Ok(MenuAction::Settings) => next.set(AppState::Settings),
        Err(_) => {}
    }
}

/// Plays a MIDI file as soon as it is dropped onto the window.
fn load_dropped_song(
    calibrated: Res<Calibrated>,
    mut drops: MessageReader<FileDragAndDrop>,
    mut song: ResMut<Song>,
    mut hint: Single<&mut Text, With<Hint>>,
    mut next: ResMut<NextState<AppState>>,
) {
    if !calibrated.0 {
        drops.clear();
        return;
    }
    for event in drops.read() {
        let FileDragAndDrop::DroppedFile { path_buf, .. } = event else {
            continue;
        };
        match Song::load(path_buf) {
            Ok(loaded) => {
                info!("loaded {} with {} notes", loaded.title, loaded.notes.len());
                *song = loaded;
                next.set(AppState::Playing);
            }
            Err(error) => {
                warn!("could not load {}: {error}", path_buf.display());
                hint.0 = format!("Das Lied konnte nicht geladen werden: {error}");
            }
        }
    }
}

fn hover_colors(mut buttons: Query<(&Hovered, &mut BackgroundColor, Has<Call>), Changed<Hovered>>) {
    for (hovered, mut color, called) in &mut buttons {
        let idle = if called { BUTTON_CALL } else { BUTTON_IDLE };
        color.0 = if hovered.0 { BUTTON_HOVER } else { idle };
    }
}

fn back_to_menu(keys: Res<ButtonInput<KeyCode>>, mut next: ResMut<NextState<AppState>>) {
    if keys.just_pressed(KeyCode::Escape) {
        next.set(AppState::Menu);
    }
}

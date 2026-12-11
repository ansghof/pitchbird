//! Main menu: pick a song (or drop a MIDI file onto the window), calibrate the
//! voice range, or change the settings.

use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, Button};
use bevy::window::FileDragAndDrop;

use crate::AppState;
use crate::level::Song;
use crate::songs;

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
const BUTTON_IDLE: Color = Color::srgb(0.20, 0.33, 0.55);
const BUTTON_HOVER: Color = Color::srgb(0.27, 0.43, 0.70);

fn spawn_menu(mut commands: Commands) {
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
            // The songs in two columns.
            root.spawn(Node {
                width: px(740),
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
                    button(grid, &label, MenuAction::Play(index));
                }
            });
            root.spawn(Node {
                column_gap: px(16),
                ..default()
            })
            .with_children(|row| {
                button(row, "Stimme kalibrieren", MenuAction::Calibrate);
                button(row, "Einstellungen", MenuAction::Settings);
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

fn button(parent: &mut ChildSpawnerCommands, label: &str, action: MenuAction) {
    parent
        .spawn((
            Button,
            Hovered::default(),
            action,
            Node {
                width: px(360),
                height: px(48),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border_radius: BorderRadius::all(px(12)),
                ..default()
            },
            BackgroundColor(BUTTON_IDLE),
        ))
        .with_child((
            Text::new(label),
            TextFont::from_font_size(21.0),
            TextColor(Color::WHITE),
        ))
        .observe(on_activate);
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
    mut drops: MessageReader<FileDragAndDrop>,
    mut song: ResMut<Song>,
    mut hint: Single<&mut Text, With<Hint>>,
    mut next: ResMut<NextState<AppState>>,
) {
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

fn hover_colors(mut buttons: Query<(&Hovered, &mut BackgroundColor), Changed<Hovered>>) {
    for (hovered, mut color) in &mut buttons {
        color.0 = if hovered.0 { BUTTON_HOVER } else { BUTTON_IDLE };
    }
}

fn back_to_menu(keys: Res<ButtonInput<KeyCode>>, mut next: ResMut<NextState<AppState>>) {
    if keys.just_pressed(KeyCode::Escape) {
        next.set(AppState::Menu);
    }
}

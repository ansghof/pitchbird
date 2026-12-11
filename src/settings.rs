//! The settings and their screen: how fast songs are played, and whether the
//! metronome shows.

use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, Button};

use crate::AppState;

/// The speeds to choose from, relative to the song's own.
const SPEEDS: [(f32, &str); 5] = [
    (0.5, "50 %"),
    (0.75, "75 %"),
    (1.0, "100 %"),
    (1.25, "125 %"),
    (1.5, "150 %"),
];

#[derive(Resource, Debug, Clone, Copy)]
pub struct Settings {
    /// Index into [`SPEEDS`].
    speed: usize,
    pub metronome: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            speed: 2,
            metronome: false,
        }
    }
}

impl Settings {
    /// Factor on the tempo of a song: 1 is as written.
    pub fn speed(&self) -> f32 {
        SPEEDS[self.speed].0
    }
}

pub struct SettingsPlugin;

impl Plugin for SettingsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Settings>()
            .add_systems(OnEnter(AppState::Settings), spawn_screen)
            .add_systems(Update, refresh.run_if(in_state(AppState::Settings)));
    }
}

#[derive(Component, Clone, Copy)]
enum Choice {
    Speed(usize),
    Metronome,
    Back,
}

/// The text on the metronome switch.
#[derive(Component)]
struct MetronomeLabel;

const INK: Color = Color::srgb(0.15, 0.15, 0.2);
const IDLE: Color = Color::srgb(0.20, 0.33, 0.55);
const HOVER: Color = Color::srgb(0.27, 0.43, 0.70);
const SELECTED: Color = Color::srgb(0.82, 0.40, 0.08);

fn spawn_screen(mut commands: Commands) {
    commands
        .spawn((
            DespawnOnExit(AppState::Settings),
            Node {
                width: percent(100),
                height: percent(100),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                row_gap: px(20),
                ..default()
            },
        ))
        .with_children(|root| {
            root.spawn((
                Text::new("Einstellungen"),
                TextFont::from_font_size(48.0),
                TextColor(INK),
            ));
            root.spawn((
                Text::new("Tempo der Lieder"),
                TextFont::from_font_size(24.0),
                TextColor(INK),
            ));
            root.spawn(Node {
                column_gap: px(12),
                ..default()
            })
            .with_children(|row| {
                for (index, (_, label)) in SPEEDS.iter().enumerate() {
                    button(row, label, 110.0, Choice::Speed(index));
                }
            });
            button(root, "", 360.0, Choice::Metronome);
            button(root, "Zurück", 360.0, Choice::Back);
        });
}

fn button(parent: &mut ChildSpawnerCommands, label: &str, width: f32, choice: Choice) {
    let mut button = parent.spawn((
        Button,
        Hovered::default(),
        choice,
        Node {
            width: px(width),
            height: px(56),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            border_radius: BorderRadius::all(px(12)),
            ..default()
        },
        BackgroundColor(IDLE),
    ));
    button.observe(on_activate).with_children(|button| {
        let mut text = button.spawn((
            Text::new(label),
            TextFont::from_font_size(21.0),
            TextColor(Color::WHITE),
        ));
        if matches!(choice, Choice::Metronome) {
            text.insert(MetronomeLabel);
        }
    });
}

fn on_activate(
    activate: On<Activate>,
    choices: Query<&Choice>,
    mut settings: ResMut<Settings>,
    mut next: ResMut<NextState<AppState>>,
) {
    match choices.get(activate.entity) {
        Ok(&Choice::Speed(index)) => settings.speed = index,
        Ok(Choice::Metronome) => settings.metronome = !settings.metronome,
        Ok(Choice::Back) => next.set(AppState::Menu),
        Err(_) => {}
    }
}

/// Highlights what is chosen.
fn refresh(
    settings: Res<Settings>,
    mut buttons: Query<(&Choice, &Hovered, &mut BackgroundColor)>,
    mut label: Single<&mut Text, With<MetronomeLabel>>,
) {
    for (choice, hovered, mut color) in &mut buttons {
        let selected = match *choice {
            Choice::Speed(index) => index == settings.speed,
            Choice::Metronome => settings.metronome,
            Choice::Back => false,
        };
        color.0 = match (selected, hovered.0) {
            (true, _) => SELECTED,
            (false, true) => HOVER,
            (false, false) => IDLE,
        };
    }
    label.0 = if settings.metronome {
        "Metronom: an".to_string()
    } else {
        "Metronom: aus".to_string()
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn songs_play_as_written_by_default() {
        let settings = Settings::default();
        assert_eq!(settings.speed(), 1.0);
        assert!(!settings.metronome);
    }
}

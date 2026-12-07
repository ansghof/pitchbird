//! Main menu: start a song or calibrate the voice range.

use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, Button};

use crate::AppState;

pub struct MenuPlugin;

impl Plugin for MenuPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::Menu), spawn_menu)
            .add_systems(Update, hover_colors.run_if(in_state(AppState::Menu)))
            .add_systems(Update, back_to_menu.run_if(not(in_state(AppState::Menu))));
    }
}

/// What a menu button does when pressed.
#[derive(Component, Clone, Copy)]
enum MenuAction {
    Play,
    Calibrate,
}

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
                row_gap: px(20),
                ..default()
            },
        ))
        .with_children(|root| {
            root.spawn((
                Text::new("Pitchbird"),
                TextFont::from_font_size(64.0),
                TextColor(Color::srgb(0.15, 0.15, 0.2)),
            ));
            for (label, action) in [
                ("Spielen", MenuAction::Play),
                ("Stimme kalibrieren", MenuAction::Calibrate),
            ] {
                root.spawn((
                    Button,
                    Hovered::default(),
                    action,
                    Node {
                        width: px(320),
                        height: px(64),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        border_radius: BorderRadius::all(px(12)),
                        ..default()
                    },
                    BackgroundColor(BUTTON_IDLE),
                ))
                .with_child((
                    Text::new(label),
                    TextFont::from_font_size(28.0),
                    TextColor(Color::WHITE),
                ))
                .observe(on_activate);
            }
        });
}

fn on_activate(
    activate: On<Activate>,
    actions: Query<&MenuAction>,
    mut next: ResMut<NextState<AppState>>,
) {
    if let Ok(action) = actions.get(activate.entity) {
        next.set(match action {
            MenuAction::Play => AppState::Playing,
            MenuAction::Calibrate => AppState::Calibration,
        });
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

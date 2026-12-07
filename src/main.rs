//! Pitchbird: steer a bird with your singing voice and eat the notes on the staff.

mod calibration;
mod game;
mod menu;
#[allow(dead_code)] // note placement is used once songs arrive (step 3)
mod staff;
mod voice;

use bevy::prelude::*;

/// Top-level screens of the game.
#[derive(States, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum AppState {
    #[default]
    Menu,
    Calibration,
    Playing,
}

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Pitchbird".into(),
                // Let the canvas follow the browser window on the web.
                fit_canvas_to_parent: true,
                ..default()
            }),
            ..default()
        }))
        .insert_resource(ClearColor(Color::srgb(0.96, 0.94, 0.88)))
        .init_state::<AppState>()
        .add_systems(Startup, spawn_camera)
        .add_plugins((
            voice::VoicePlugin,
            menu::MenuPlugin,
            calibration::CalibrationPlugin,
            game::GamePlugin,
        ))
        .run();
}

fn spawn_camera(mut commands: Commands) {
    commands.spawn(Camera2d);
}

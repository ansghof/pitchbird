//! Pitchbird: steer a bird with your singing voice and eat the notes on the staff.

mod background;
mod bird;
mod calibration;
mod game;
mod level;
mod menu;
mod metronome;
mod mic;
mod midi;
mod notation;
mod particles;
mod pitch;
mod preview;
mod results;
mod scoring;
mod screen;
mod settings;
mod songs;
mod staff;
mod storage;
mod tuner;
mod voice;

use bevy::prelude::*;

/// Top-level screens of the game.
#[derive(States, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum AppState {
    #[default]
    Menu,
    Calibration,
    Settings,
    Playing,
    Results,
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
        .init_resource::<level::Song>()
        .add_systems(Startup, spawn_camera)
        .add_plugins((
            voice::VoicePlugin,
            background::BackgroundPlugin,
            menu::MenuPlugin,
            calibration::CalibrationPlugin,
            game::GamePlugin,
            bird::BirdPlugin,
            tuner::TunerPlugin,
            preview::PreviewPlugin,
            settings::SettingsPlugin,
            metronome::MetronomePlugin,
            particles::ParticlePlugin,
            results::ResultsPlugin,
            screen::ScreenPlugin,
            FontPlugin,
        ))
        .run();
}

/// Replaces Bevy's built-in font, which has no umlauts.
struct FontPlugin;

impl Plugin for FontPlugin {
    fn build(&self, app: &mut App) {
        let font =
            Font::from_bytes(include_bytes!("../assets/fonts/FiraSans-Regular.ttf").to_vec());
        app.world_mut()
            .resource_mut::<Assets<Font>>()
            .insert(AssetId::default(), font)
            .expect("the default font slot accepts a font");
    }
}

fn spawn_camera(mut commands: Commands) {
    commands.spawn(Camera2d);
}

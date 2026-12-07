//! The playing screen: the staff, the bird, and how voice pitch moves the bird.
//!
//! The bird stays at a fixed horizontal position while the song scrolls past
//! (notes arrive in step 3).

use bevy::prelude::*;

use crate::AppState;
use crate::staff::{LINE_COUNT, LINE_SPACING, line_y};
use crate::voice::{VoicePitch, VoiceRange};

pub struct GamePlugin;

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::Playing), spawn_level)
            .add_systems(Update, fly_bird.run_if(in_state(AppState::Playing)));
    }
}

#[derive(Component)]
pub struct Bird;

/// Horizontal position of the bird on screen.
pub const BIRD_X: f32 = -320.0;
/// How far above the top line and below the bottom line the bird can fly.
const FLIGHT_MARGIN: f32 = 1.5 * LINE_SPACING;
/// How quickly the bird follows the target height (higher is snappier).
const FOLLOW_RATE: f32 = 10.0;
/// Sink speed while the player is silent, in world units per second.
const SINK_SPEED: f32 = 120.0;

/// Lowest and highest flight height.
fn flight_span() -> (f32, f32) {
    (
        line_y(0) - FLIGHT_MARGIN,
        line_y(LINE_COUNT - 1) + FLIGHT_MARGIN,
    )
}

/// Height the bird aims for when the player sings `midi`: the calibrated
/// range is stretched linearly over the flight span.
pub fn target_height(midi: f32, range: &VoiceRange) -> f32 {
    let (bottom, top) = flight_span();
    let t = ((midi - range.low) / (range.high - range.low)).clamp(0.0, 1.0);
    bottom + t * (top - bottom)
}

fn spawn_level(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    let ink = Color::srgb(0.15, 0.15, 0.2);
    for line in 0..LINE_COUNT {
        commands.spawn((
            DespawnOnExit(AppState::Playing),
            Sprite::from_color(ink, Vec2::new(4000.0, 3.0)),
            Transform::from_xyz(0.0, line_y(line), 0.0),
        ));
    }

    // Placeholder bird until there is art: a round body with a beak.
    commands
        .spawn((
            DespawnOnExit(AppState::Playing),
            Bird,
            Mesh2d(meshes.add(Circle::new(22.0))),
            MeshMaterial2d(materials.add(Color::srgb(0.95, 0.55, 0.15))),
            Transform::from_xyz(BIRD_X, line_y(0), 10.0),
        ))
        .with_child((
            Mesh2d(meshes.add(Triangle2d::new(
                Vec2::new(0.0, 7.0),
                Vec2::new(0.0, -7.0),
                Vec2::new(16.0, 0.0),
            ))),
            MeshMaterial2d(materials.add(Color::srgb(0.9, 0.75, 0.1))),
            Transform::from_xyz(18.0, 2.0, 0.1),
        ));

    commands.spawn((
        DespawnOnExit(AppState::Playing),
        Text::new("Pfeil hoch/runter oder W/S zum Fliegen (Mikrofon folgt). Esc: Menü"),
        TextFont::from_font_size(18.0),
        TextColor(Color::srgb(0.4, 0.4, 0.45)),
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
    pitch: Res<VoicePitch>,
    range: Res<VoiceRange>,
    mut bird: Single<&mut Transform, With<Bird>>,
) {
    let (bottom, _) = flight_span();
    let dt = time.delta_secs();
    let y = &mut bird.translation.y;
    match pitch.midi {
        Some(midi) => {
            let target = target_height(midi, &range);
            *y += (target - *y) * (1.0 - (-FOLLOW_RATE * dt).exp());
        }
        None => *y = (*y - SINK_SPEED * dt).max(bottom),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn range_ends_map_to_flight_span() {
        let range = VoiceRange {
            low: 50.0,
            high: 70.0,
        };
        let (bottom, top) = flight_span();
        assert_eq!(target_height(50.0, &range), bottom);
        assert_eq!(target_height(70.0, &range), top);
        assert_eq!(target_height(40.0, &range), bottom);
        assert_eq!(target_height(60.0, &range), (bottom + top) / 2.0);
    }
}

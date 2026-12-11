//! A metronome to watch while playing: a ball that swings from side to side
//! and flashes each time it hits an end, which is on the beat.

use bevy::prelude::*;

use crate::AppState;
use crate::game::Progress;
use crate::level::Song;
use crate::settings::Settings;

pub struct MetronomePlugin;

impl Plugin for MetronomePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            OnEnter(AppState::Playing),
            spawn_metronome.run_if(|settings: Res<Settings>| settings.metronome),
        )
        // After `Update`, where the song moves on.
        .add_systems(PostUpdate, swing.run_if(in_state(AppState::Playing)));
    }
}

const TRACK_WIDTH: f32 = 160.0;
const BALL: f32 = 24.0;
/// The ball lights up for this part of each beat.
const FLASH: f32 = 0.2;

const INK: Color = Color::srgb(0.15, 0.15, 0.2);
const LIT: Color = Color::srgb(0.95, 0.48, 0.08);
const PANEL: Color = Color::srgba(0.96, 0.94, 0.88, 0.92);

#[derive(Component)]
struct Ball;

fn spawn_metronome(mut commands: Commands) {
    commands
        .spawn((
            DespawnOnExit(AppState::Playing),
            Node {
                position_type: PositionType::Absolute,
                left: px(16),
                top: px(92),
                padding: UiRect::all(px(8)),
                border_radius: BorderRadius::all(px(20)),
                ..default()
            },
            BackgroundColor(PANEL),
        ))
        .with_children(|panel| {
            panel
                .spawn(Node {
                    width: px(TRACK_WIDTH),
                    height: px(BALL),
                    ..default()
                })
                .with_children(|track| {
                    // Marks where the beat is.
                    for left in [0.0, TRACK_WIDTH - 3.0] {
                        track.spawn((
                            Node {
                                position_type: PositionType::Absolute,
                                left: px(left),
                                width: px(3),
                                height: percent(100),
                                ..default()
                            },
                            BackgroundColor(INK.with_alpha(0.4)),
                        ));
                    }
                    track.spawn((
                        Ball,
                        Node {
                            position_type: PositionType::Absolute,
                            width: px(BALL),
                            height: px(BALL),
                            border_radius: BorderRadius::all(px(BALL / 2.0)),
                            ..default()
                        },
                        BackgroundColor(INK),
                    ));
                });
        });
}

/// Left edge of the ball: it crosses the track once per beat, there and back.
fn ball_left(beat: usize, phase: f32) -> f32 {
    let along = if beat.is_multiple_of(2) {
        phase
    } else {
        1.0 - phase
    };
    along.clamp(0.0, 1.0) * (TRACK_WIDTH - BALL)
}

fn swing(
    song: Res<Song>,
    progress: Option<Res<Progress>>,
    mut balls: Query<(&mut Node, &mut BackgroundColor), With<Ball>>,
) {
    let Some(progress) = progress else {
        return;
    };
    // After the last beat the ball rests.
    let Some((beat, phase)) = song.beat_at(progress.seconds) else {
        return;
    };
    for (mut node, mut color) in &mut balls {
        node.left = px(ball_left(beat, phase));
        color.0 = if phase < FLASH { LIT } else { INK };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ball_is_at_an_end_on_every_beat() {
        let right = TRACK_WIDTH - BALL;
        assert_eq!(ball_left(0, 0.0), 0.0);
        assert_eq!(ball_left(0, 1.0), right);
        assert_eq!(ball_left(1, 0.0), right);
        assert_eq!(ball_left(1, 1.0), 0.0);
    }
}

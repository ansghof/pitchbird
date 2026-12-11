//! The screen after a song: points out of those possible, how well pitch and
//! beat were hit, and one to five stars.

use std::f32::consts::{PI, TAU};

use bevy::asset::RenderAssetUsages;
use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use bevy::ui_widgets::{Activate, Button};

use crate::AppState;
use crate::scoring::Tally;

/// What the screen shows.
#[derive(Resource, Debug, Clone, Default)]
pub struct Summary {
    pub title: String,
    pub tally: Tally,
}

pub struct ResultsPlugin;

impl Plugin for ResultsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Summary>()
            .add_systems(OnEnter(AppState::Results), spawn_screen)
            .add_systems(
                Update,
                (hover_colors, again_with_enter).run_if(in_state(AppState::Results)),
            );
    }
}

#[derive(Component, Clone, Copy)]
enum Choice {
    Again,
    Menu,
}

const INK: Color = Color::srgb(0.15, 0.15, 0.2);
const PAPER: Color = Color::srgb(0.96, 0.94, 0.88);
const IDLE: Color = Color::srgb(0.20, 0.33, 0.55);
const HOVER: Color = Color::srgb(0.27, 0.43, 0.70);
const GOLD: Color = Color::srgb(0.96, 0.68, 0.02);
const NO_STAR: Color = Color::srgb(0.80, 0.78, 0.72);
const BAR: Color = Color::srgb(0.15, 0.6, 0.25);
const BAR_WIDTH: f32 = 240.0;
const STAR_PIXELS: u32 = 64;

/// A white five-pointed star on a transparent square, to be tinted.
fn star_image() -> Image {
    let centre = STAR_PIXELS as f32 / 2.0;
    // Tips and inner corners in turn, starting at the top.
    let corners: Vec<Vec2> = (0..10)
        .map(|i| {
            let radius = if i % 2 == 0 { centre } else { centre * 0.42 };
            let angle = TAU * i as f32 / 10.0 - PI / 2.0;
            Vec2::splat(centre) + Vec2::from_angle(angle) * radius
        })
        .collect();
    let inside = |p: Vec2| {
        // A ray to the right crosses the outline an odd number of times.
        let mut inside = false;
        for (i, &a) in corners.iter().enumerate() {
            let b = corners[(i + 1) % corners.len()];
            if (a.y > p.y) != (b.y > p.y) && p.x < a.x + (p.y - a.y) / (b.y - a.y) * (b.x - a.x) {
                inside = !inside;
            }
        }
        inside
    };

    let mut data = Vec::new();
    for y in 0..STAR_PIXELS {
        for x in 0..STAR_PIXELS {
            // Nine points per pixel give smooth edges.
            let covered = (0..9)
                .filter(|i| {
                    let offset = Vec2::new((i % 3) as f32, (i / 3) as f32) / 3.0 + 1.0 / 6.0;
                    inside(Vec2::new(x as f32, y as f32) + offset)
                })
                .count();
            data.extend([255, 255, 255, (covered * 255 / 9) as u8]);
        }
    }
    Image::new(
        Extent3d {
            width: STAR_PIXELS,
            height: STAR_PIXELS,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    )
}

fn praise(stars: u32) -> &'static str {
    match stars {
        5 => "Großartig!",
        4 => "Sehr gut!",
        3 => "Gut gemacht!",
        2 => "Schon ganz ordentlich!",
        _ => "Übung macht den Meister!",
    }
}

fn text(content: impl Into<String>, size: f32) -> impl Bundle {
    (
        Text::new(content),
        TextFont::from_font_size(size),
        TextColor(INK),
    )
}

fn spawn_screen(mut commands: Commands, summary: Res<Summary>, mut images: ResMut<Assets<Image>>) {
    let tally = &summary.tally;
    let stars = tally.stars();
    let star = images.add(star_image());

    commands
        .spawn((
            DespawnOnExit(AppState::Results),
            Node {
                width: percent(100),
                height: percent(100),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
        ))
        .with_children(|screen| {
            screen
                .spawn((
                    Node {
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        row_gap: px(14),
                        padding: UiRect::axes(px(48), px(24)),
                        border_radius: BorderRadius::all(px(18)),
                        ..default()
                    },
                    BackgroundColor(PAPER.with_alpha(0.95)),
                ))
                .with_children(|panel| {
                    panel.spawn(text(praise(stars), 44.0));
                    panel.spawn(text(summary.title.clone(), 22.0));
                    panel
                        .spawn(Node {
                            column_gap: px(10),
                            ..default()
                        })
                        .with_children(|row| {
                            for i in 0..5 {
                                let color = if i < stars { GOLD } else { NO_STAR };
                                row.spawn((
                                    ImageNode::new(star.clone()).with_color(color),
                                    Node {
                                        width: px(60),
                                        height: px(60),
                                        ..default()
                                    },
                                ));
                            }
                        });
                    panel.spawn(text(
                        format!(
                            "{} von {} möglichen Punkten",
                            tally.score,
                            tally.best_possible()
                        ),
                        30.0,
                    ));
                    rating(panel, "Tongenauigkeit", tally.pitch());
                    rating(panel, "Takt", tally.timing());
                    panel.spawn(text(
                        format!(
                            "{} von {} Noten getroffen    Längste Kombo: {}",
                            tally.hit, tally.notes, tally.best_combo
                        ),
                        20.0,
                    ));
                    panel
                        .spawn(Node {
                            column_gap: px(16),
                            margin: UiRect::top(px(6)),
                            ..default()
                        })
                        .with_children(|row| {
                            button(row, "Nochmal (Enter)", Choice::Again);
                            button(row, "Menü (Esc)", Choice::Menu);
                        });
                });
        });
}

/// A labelled bar for a share from 0 to 1.
fn rating(parent: &mut ChildSpawnerCommands, label: &str, share: f32) {
    parent
        .spawn(Node {
            column_gap: px(14),
            align_items: AlignItems::Center,
            ..default()
        })
        .with_children(|row| {
            row.spawn((
                text(label, 22.0),
                Node {
                    width: px(170),
                    ..default()
                },
            ));
            row.spawn((
                Node {
                    width: px(BAR_WIDTH),
                    height: px(16),
                    border_radius: BorderRadius::all(px(8)),
                    ..default()
                },
                BackgroundColor(NO_STAR),
            ))
            .with_child((
                Node {
                    width: px(BAR_WIDTH * share),
                    height: percent(100),
                    border_radius: BorderRadius::all(px(8)),
                    ..default()
                },
                BackgroundColor(BAR),
            ));
            row.spawn((
                text(format!("{:.0} %", share * 100.0), 22.0),
                Node {
                    width: px(64),
                    ..default()
                },
            ));
        });
}

fn button(parent: &mut ChildSpawnerCommands, label: &str, choice: Choice) {
    parent
        .spawn((
            Button,
            Hovered::default(),
            choice,
            Node {
                width: px(240),
                height: px(52),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                border_radius: BorderRadius::all(px(12)),
                ..default()
            },
            BackgroundColor(IDLE),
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
    choices: Query<&Choice>,
    mut next: ResMut<NextState<AppState>>,
) {
    match choices.get(activate.entity) {
        Ok(Choice::Again) => next.set(AppState::Playing),
        Ok(Choice::Menu) => next.set(AppState::Menu),
        Err(_) => {}
    }
}

fn hover_colors(mut buttons: Query<(&Hovered, &mut BackgroundColor), Changed<Hovered>>) {
    for (hovered, mut color) in &mut buttons {
        color.0 = if hovered.0 { HOVER } else { IDLE };
    }
}

fn again_with_enter(keys: Res<ButtonInput<KeyCode>>, mut next: ResMut<NextState<AppState>>) {
    if keys.just_pressed(KeyCode::Enter) {
        next.set(AppState::Playing);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn star_is_filled_in_the_middle_and_clear_in_the_corners() {
        let image = star_image();
        let data = image.data.as_ref().unwrap();
        let alpha = |x: u32, y: u32| data[((y * STAR_PIXELS + x) * 4 + 3) as usize];
        assert_eq!(alpha(STAR_PIXELS / 2, STAR_PIXELS / 2), 255);
        assert_eq!(alpha(0, 0), 0);
        assert_eq!(alpha(STAR_PIXELS - 1, STAR_PIXELS - 1), 0);
    }
}

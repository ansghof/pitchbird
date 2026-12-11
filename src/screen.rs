//! Fits the game to small screens, such as a phone held sideways, and adds the
//! buttons that take the place of keys there.
//!
//! The levels are laid out for a window of about 1280 x 720. A smaller window
//! shows the same scene, zoomed out, and the interface shrinks with it.

use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, Button};

use crate::AppState;
use crate::preview::Preview;

pub struct ScreenPlugin;

impl Plugin for ScreenPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<WorldView>()
            .add_systems(PreUpdate, fit_to_window)
            .add_systems(OnEnter(AppState::Playing), |c: Commands| {
                corner_buttons(c, true)
            })
            .add_systems(OnEnter(AppState::Calibration), |c: Commands| {
                corner_buttons(c, false)
            })
            .add_systems(Update, hover_colors);
    }
}

/// The part of the world the camera shows.
#[derive(Resource, Debug, Clone, Copy, PartialEq)]
pub struct WorldView {
    pub size: Vec2,
    pub center: Vec2,
}

impl Default for WorldView {
    fn default() -> Self {
        Self {
            size: Vec2::new(1280.0, 720.0),
            center: Vec2::ZERO,
        }
    }
}

/// At least this much of the world is always in view.
const MIN_WORLD: Vec2 = Vec2::new(900.0, 560.0);
/// Window height at which the interface starts to shrink.
const FULL_UI_HEIGHT: f32 = 560.0;
const FULL_UI_WIDTH: f32 = 900.0;
const SMALLEST_UI: f32 = 0.5;
/// Where the view gets lowered, so that the staff sits higher and leaves room
/// for the tuner and the lyrics below it: this much when the view is as small
/// as it gets, none from this height up.
const LOWERED_BY: f32 = 85.0;
const NORMAL_HEIGHT: f32 = 720.0;

/// How a window of this size (in points) is shown.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Fit {
    /// World units per point.
    zoom: f32,
    ui_scale: f32,
    view: WorldView,
}

fn fit(window: Vec2) -> Fit {
    let zoom = (MIN_WORLD.x / window.x)
        .max(MIN_WORLD.y / window.y)
        .max(1.0);
    let size = window * zoom;
    let lowered = ((NORMAL_HEIGHT - size.y) / (NORMAL_HEIGHT - MIN_WORLD.y)).clamp(0.0, 1.0);
    Fit {
        zoom,
        ui_scale: (window.y / FULL_UI_HEIGHT)
            .min(window.x / FULL_UI_WIDTH)
            .clamp(SMALLEST_UI, 1.0),
        view: WorldView {
            size,
            center: Vec2::new(0.0, -LOWERED_BY * lowered),
        },
    }
}

fn fit_to_window(
    window: Single<&Window>,
    mut camera: Single<(&mut Projection, &mut Transform), With<Camera2d>>,
    mut ui_scale: ResMut<UiScale>,
    mut view: ResMut<WorldView>,
) {
    let fit = fit(window.size());
    if let Projection::Orthographic(projection) = &mut *camera.0
        && projection.scale != fit.zoom
    {
        projection.scale = fit.zoom;
    }
    camera.1.translation.y = fit.view.center.y;
    if ui_scale.0 != fit.ui_scale {
        ui_scale.0 = fit.ui_scale;
    }
    if *view != fit.view {
        *view = fit.view;
    }
}

#[derive(Component, Clone, Copy)]
enum Corner {
    Menu,
    Tone,
}

const IDLE: Color = Color::srgb(0.20, 0.33, 0.55);
const HOVER: Color = Color::srgb(0.27, 0.43, 0.70);

/// Buttons in the top right corner: back to the menu and, while playing, the
/// target tone. They do what Esc and T do.
fn corner_buttons(mut commands: Commands, with_tone: bool) {
    let state = if with_tone {
        AppState::Playing
    } else {
        AppState::Calibration
    };
    commands
        .spawn((
            DespawnOnExit(state),
            Node {
                position_type: PositionType::Absolute,
                top: px(12),
                right: px(16),
                column_gap: px(10),
                ..default()
            },
            GlobalZIndex(5),
        ))
        .with_children(|row| {
            if with_tone {
                button(row, "Ton hören (T)", Corner::Tone);
            }
            button(row, "Menü (Esc)", Corner::Menu);
        });
}

fn button(parent: &mut ChildSpawnerCommands, label: &str, corner: Corner) {
    parent
        .spawn((
            Button,
            Hovered::default(),
            corner,
            Node {
                padding: UiRect::axes(px(16), px(10)),
                border_radius: BorderRadius::all(px(10)),
                ..default()
            },
            BackgroundColor(IDLE),
        ))
        .with_child((
            Text::new(label),
            TextFont::from_font_size(19.0),
            TextColor(Color::WHITE),
        ))
        .observe(on_activate);
}

fn on_activate(
    activate: On<Activate>,
    corners: Query<&Corner>,
    mut preview: ResMut<Preview>,
    mut next: ResMut<NextState<AppState>>,
) {
    match corners.get(activate.entity) {
        Ok(Corner::Menu) => next.set(AppState::Menu),
        Ok(Corner::Tone) => preview.request(),
        Err(_) => {}
    }
}

fn hover_colors(mut buttons: Query<(&Hovered, &mut BackgroundColor), With<Corner>>) {
    for (hovered, mut color) in &mut buttons {
        let wanted = if hovered.0 { HOVER } else { IDLE };
        if color.0 != wanted {
            color.0 = wanted;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_normal_window_is_shown_as_it_is() {
        let fit = fit(Vec2::new(1280.0, 720.0));
        assert_eq!(fit.zoom, 1.0);
        assert_eq!(fit.ui_scale, 1.0);
        assert_eq!(fit.view, WorldView::default());
        assert_eq!(super::fit(Vec2::new(1920.0, 1080.0)).zoom, 1.0);
    }

    #[test]
    fn a_phone_held_sideways_shows_the_scene_zoomed_out() {
        let fit = fit(Vec2::new(844.0, 390.0));
        assert!(fit.zoom > 1.4 && fit.zoom < 1.5);
        assert!(fit.view.size.x >= MIN_WORLD.x && fit.view.size.y >= MIN_WORLD.y);
        assert!(fit.ui_scale < 0.75 && fit.ui_scale >= SMALLEST_UI);
        assert_eq!(fit.view.center.y, -LOWERED_BY);
    }

    #[test]
    fn tiny_windows_keep_the_interface_readable() {
        assert_eq!(fit(Vec2::new(300.0, 200.0)).ui_scale, SMALLEST_UI);
    }
}

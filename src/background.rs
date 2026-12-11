//! The landscape behind everything: a sky, and layers that scroll past at
//! different speeds, so that nearer things seem to move faster (parallax).
//!
//! Each layer is one tile that repeats seamlessly every [`TILE`] units.

use std::f32::consts::TAU;

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;

use crate::AppState;
use crate::game::SCROLL_SPEED;
use crate::preview::Preview;
use crate::screen::WorldView;
use crate::settings::Settings;

pub struct BackgroundPlugin;

impl Plugin for BackgroundPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_background)
            .add_systems(Update, scroll);
    }
}

/// Width after which a layer repeats.
const TILE: f32 = 1600.0;
/// How fast the landscape passes on the menu and calibration screens.
const IDLE_SPEED: f32 = 40.0;

const SKY_TOP: Color = Color::srgb(0.60, 0.79, 0.95);
const SKY_BOTTOM: Color = Color::srgb(0.98, 0.94, 0.85);
const SUN: Color = Color::srgb(1.0, 0.88, 0.45);
const CLOUD: Color = Color::srgb(0.99, 0.99, 1.0);
const MOUNTAIN: Color = Color::srgb(0.66, 0.73, 0.86);
const HILL: Color = Color::srgb(0.68, 0.82, 0.62);
const WOOD: Color = Color::srgb(0.47, 0.69, 0.47);
const LEAVES: Color = Color::srgb(0.34, 0.58, 0.37);
const LEAVES_LIGHT: Color = Color::srgb(0.41, 0.65, 0.39);
const TRUNK: Color = Color::srgb(0.46, 0.32, 0.22);
const GRASS: Color = Color::srgb(0.45, 0.67, 0.28);
const GRASS_DARK: Color = Color::srgb(0.34, 0.56, 0.22);
const FLOWERS: [Color; 3] = [
    Color::srgb(0.98, 0.98, 0.95),
    Color::srgb(0.95, 0.45, 0.45),
    Color::srgb(1.0, 0.82, 0.2),
];

/// The window edge a layer sticks to.
#[derive(Clone, Copy)]
enum Anchor {
    Top,
    Bottom,
}

#[derive(Component)]
struct Layer {
    anchor: Anchor,
    /// Speed relative to the notes: small for things far away.
    depth: f32,
    /// Movement of its own, even while the level is paused.
    wind: f32,
    offset: f32,
}

#[derive(Component)]
struct Sky;

#[derive(Component)]
struct Sun;

/// A wave of a ridge line: how often it repeats per tile, its height and its
/// shift. Whole repetitions keep the tile seamless.
type Wave = (u8, f32, f32);

const MOUNTAIN_RIDGE: (f32, &[Wave]) = (250.0, &[(3, 55.0, 0.3), (5, 30.0, 2.1), (11, 12.0, 4.0)]);
const HILL_RIDGE: (f32, &[Wave]) = (165.0, &[(2, 38.0, 1.7), (5, 16.0, 0.4)]);
const WOOD_RIDGE: (f32, &[Wave]) = (85.0, &[(3, 18.0, 4.2), (7, 7.0, 1.0)]);
const GRASS_RIDGE: (f32, &[Wave]) = (34.0, &[(4, 8.0, 0.0), (13, 4.0, 2.5)]);

/// Height of a ridge above the bottom of the window.
fn ridge_height((base, waves): (f32, &[Wave]), x: f32) -> f32 {
    waves.iter().fold(base, |height, &(count, size, shift)| {
        height + size * (TAU * f32::from(count) * x / TILE + shift).sin()
    })
}

/// A repeatable "random" number from 0 to 1, so the scenery looks the same
/// every time.
fn scatter(i: u32, salt: u32) -> f32 {
    let mixed = (i.wrapping_mul(2_654_435_761) ^ salt.wrapping_mul(40_503)).wrapping_mul(97_531);
    (mixed >> 16) as f32 / 65_535.0
}

/// The filled area under a ridge line, one tile wide.
fn ridge_mesh(ridge: (f32, &[Wave])) -> Mesh {
    const STEPS: u32 = 200;
    let mut positions = Vec::new();
    let mut indices = Vec::new();
    for step in 0..=STEPS {
        let x = TILE * step as f32 / STEPS as f32;
        positions.push([x, ridge_height(ridge, x), 0.0]);
        positions.push([x, -20.0, 0.0]);
    }
    for step in 0..STEPS {
        let i = step * 2;
        indices.extend([i, i + 1, i + 2, i + 2, i + 1, i + 3]);
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_indices(Indices::U32(indices))
}

/// A square of size 1 that fades from the bottom colour to the top colour.
fn gradient_mesh(bottom: Color, top: Color) -> Mesh {
    let (bottom, top) = (
        bottom.to_linear().to_f32_array(),
        top.to_linear().to_f32_array(),
    );
    Mesh::from(Rectangle::new(1.0, 1.0))
        // Corners in the order top right, top left, bottom left, bottom right.
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, vec![top, top, bottom, bottom])
}

/// One thing to draw in a tile: shape, colour and position.
type Shape = (Handle<Mesh>, Handle<ColorMaterial>, Vec3);

struct Painter<'a> {
    meshes: &'a mut Assets<Mesh>,
    materials: &'a mut Assets<ColorMaterial>,
    shapes: Vec<Shape>,
}

impl Painter<'_> {
    fn add(&mut self, mesh: impl Into<Mesh>, color: Color, x: f32, y: f32, z: f32) {
        let mesh = self.meshes.add(mesh.into());
        let material = self.materials.add(color);
        self.shapes.push((mesh, material, Vec3::new(x, y, z)));
    }
}

fn clouds(painter: &mut Painter) {
    for i in 0..6 {
        let x = TILE * (i as f32 + 0.6 * scatter(i, 1)) / 6.0;
        let y = -70.0 - 150.0 * scatter(i, 2);
        let size = 0.7 + 0.7 * scatter(i, 3);
        for (dx, dy, w, h) in [
            (0.0, 0.0, 70.0, 22.0),
            (-22.0, 14.0, 32.0, 26.0),
            (18.0, 20.0, 38.0, 32.0),
        ] {
            painter.add(
                Ellipse::new(w * size, h * size),
                CLOUD,
                x + dx * size,
                y + dy * size,
                0.0,
            );
        }
    }
}

fn mountains(painter: &mut Painter) {
    painter.add(ridge_mesh(MOUNTAIN_RIDGE), MOUNTAIN, 0.0, 0.0, 0.0);
}

fn hills(painter: &mut Painter) {
    painter.add(ridge_mesh(HILL_RIDGE), HILL, 0.0, 0.0, 0.0);
}

fn wood(painter: &mut Painter) {
    painter.add(ridge_mesh(WOOD_RIDGE), WOOD, 0.0, 0.0, 0.5);
    for i in 0..14 {
        let x = TILE * (i as f32 + 0.8 * scatter(i, 4)) / 14.0;
        let ground = ridge_height(WOOD_RIDGE, x) - 6.0;
        let size = 0.7 + 0.6 * scatter(i, 5);
        // Each tree in front of the one before.
        let z = 1.0 + i as f32 * 0.01;
        painter.add(
            Rectangle::new(8.0 * size, 36.0 * size),
            TRUNK,
            x,
            ground + 18.0 * size,
            z,
        );
        if i % 3 == 0 {
            // A fir.
            for (lift, half) in [(18.0, 24.0), (38.0, 18.0)] {
                painter.add(
                    Triangle2d::new(
                        Vec2::new(-half, 0.0) * size,
                        Vec2::new(half, 0.0) * size,
                        Vec2::new(0.0, 38.0) * size,
                    ),
                    LEAVES,
                    x,
                    ground + lift * size,
                    z + 0.001,
                );
            }
        } else {
            painter.add(
                Circle::new(23.0 * size),
                LEAVES_LIGHT,
                x,
                ground + 48.0 * size,
                z + 0.001,
            );
        }
    }
}

fn meadow(painter: &mut Painter) {
    painter.add(ridge_mesh(GRASS_RIDGE), GRASS, 0.0, 0.0, 0.0);
    for i in 0..40 {
        let x = TILE * (i as f32 + scatter(i, 6)) / 40.0;
        let ground = ridge_height(GRASS_RIDGE, x) - 3.0;
        for (dx, height) in [(-6.0, 12.0), (0.0, 19.0), (6.0, 14.0)] {
            painter.add(
                Triangle2d::new(
                    Vec2::new(-4.0, 0.0),
                    Vec2::new(4.0, 0.0),
                    Vec2::new(dx, height),
                ),
                GRASS_DARK,
                x + dx,
                ground,
                0.1,
            );
        }
        if i % 3 == 0 {
            let color = FLOWERS[(i / 3) as usize % FLOWERS.len()];
            let y = ground - 8.0 - 10.0 * scatter(i, 7);
            painter.add(Circle::new(5.0), color, x + 20.0, y, 0.2);
        }
    }
}

fn spawn_background(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    commands.spawn((
        Sky,
        Mesh2d(meshes.add(gradient_mesh(SKY_BOTTOM, SKY_TOP))),
        MeshMaterial2d(materials.add(Color::WHITE)),
        Transform::from_xyz(0.0, 0.0, -100.0),
    ));
    commands.spawn((
        Sun,
        Mesh2d(meshes.add(Circle::new(46.0))),
        MeshMaterial2d(materials.add(SUN)),
        Transform::from_xyz(0.0, 0.0, -95.0),
    ));

    type Paint = fn(&mut Painter);
    // From far to near: (what, anchor, depth, wind, z).
    let layers: [(Paint, Anchor, f32, f32, f32); 5] = [
        (clouds, Anchor::Top, 0.04, 6.0, -90.0),
        (mountains, Anchor::Bottom, 0.08, 0.0, -80.0),
        (hills, Anchor::Bottom, 0.2, 0.0, -70.0),
        (wood, Anchor::Bottom, 0.45, 0.0, -60.0),
        (meadow, Anchor::Bottom, 0.9, 0.0, -50.0),
    ];
    for (paint, anchor, depth, wind, z) in layers {
        let mut painter = Painter {
            meshes: &mut meshes,
            materials: &mut materials,
            shapes: Vec::new(),
        };
        paint(&mut painter);
        let shapes = painter.shapes;
        commands
            .spawn((
                Layer {
                    anchor,
                    depth,
                    wind,
                    offset: 0.0,
                },
                Transform::from_xyz(0.0, 0.0, z),
                Visibility::default(),
            ))
            .with_children(|layer| {
                // Enough copies side by side for very wide windows.
                for copy in -2..=2 {
                    let shift = Vec3::X * (copy as f32 - 0.5) * TILE;
                    for (mesh, material, position) in &shapes {
                        layer.spawn((
                            Mesh2d(mesh.clone()),
                            MeshMaterial2d(material.clone()),
                            Transform::from_translation(*position + shift),
                        ));
                    }
                }
            });
    }
}

/// Moves the layers and keeps everything fitted to the window.
// Disjoint queries need the filters.
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
fn scroll(
    time: Res<Time>,
    state: Res<State<AppState>>,
    preview: Res<Preview>,
    settings: Res<Settings>,
    view: Res<WorldView>,
    mut layers: Query<(&mut Layer, &mut Transform)>,
    mut sky: Single<&mut Transform, (With<Sky>, Without<Layer>)>,
    mut sun: Single<&mut Transform, (With<Sun>, Without<Layer>, Without<Sky>)>,
) {
    let speed = match state.get() {
        // The landscape stands still while the level does.
        AppState::Playing if preview.active() => 0.0,
        AppState::Playing => SCROLL_SPEED * settings.speed(),
        _ => IDLE_SPEED,
    };
    let half = view.size / 2.0;

    sky.scale = view.size.extend(1.0);
    sky.translation.x = view.center.x;
    sky.translation.y = view.center.y;
    sun.translation.x = view.center.x + half.x - 130.0;
    sun.translation.y = view.center.y + half.y - 100.0;

    for (mut layer, mut transform) in &mut layers {
        let step = (speed * layer.depth + layer.wind) * time.delta_secs();
        layer.offset = (layer.offset + step) % TILE;
        transform.translation.x = -layer.offset;
        transform.translation.y = match layer.anchor {
            Anchor::Top => view.center.y + half.y,
            Anchor::Bottom => view.center.y - half.y,
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ridges_join_up_between_tiles() {
        for ridge in [MOUNTAIN_RIDGE, HILL_RIDGE, WOOD_RIDGE, GRASS_RIDGE] {
            let gap = ridge_height(ridge, 0.0) - ridge_height(ridge, TILE);
            assert!(gap.abs() < 0.01, "gap of {gap}");
        }
    }

    #[test]
    fn scatter_stays_between_zero_and_one() {
        for i in 0..100 {
            assert!((0.0..=1.0).contains(&scatter(i, 3)));
        }
    }
}

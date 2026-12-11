//! The bird: its look, built from simple shapes, and its animation. Where it
//! flies is decided by the game.

use std::f32::consts::TAU;

use bevy::prelude::*;

use crate::AppState;
use crate::voice::VoicePitch;

pub struct BirdPlugin;

impl Plugin for BirdPlugin {
    fn build(&self, app: &mut App) {
        // After `Update`, so the animation sees this frame's flight movement.
        app.add_systems(PostUpdate, animate.before(TransformSystems::Propagate));
    }
}

#[derive(Component, Default)]
pub struct Bird {
    /// Position in the wing beat, in radians.
    flap_phase: f32,
    /// Height in the previous frame, to tell climbing from sinking.
    last_y: f32,
    /// Smoothed vertical speed.
    climb: f32,
    /// Runs from 1 down to 0 after eating a note.
    chomp: f32,
}

impl Bird {
    /// Plays the little "gulp" bounce.
    pub fn chomp(&mut self) {
        self.chomp = 1.0;
    }
}

/// A wing, rotating around the shoulder.
#[derive(Component)]
pub struct Wing {
    /// How far this wing swings, relative to the front one.
    swing: f32,
}

/// The lower half of the beak, which opens while singing.
#[derive(Component)]
pub struct Jaw;

const OUTLINE: Color = Color::srgb(0.22, 0.13, 0.12);
const BODY: Color = Color::srgb(0.98, 0.58, 0.18);
const BELLY: Color = Color::srgb(1.0, 0.86, 0.55);
const WING: Color = Color::srgb(0.90, 0.36, 0.16);
const WING_BACK: Color = Color::srgb(0.68, 0.26, 0.14);
const BEAK: Color = Color::srgb(1.0, 0.80, 0.10);
const BEAK_LOWER: Color = Color::srgb(0.93, 0.62, 0.08);
const CHEEK: Color = Color::srgb(0.96, 0.38, 0.36);

/// Spawns the bird at `position` and returns its entity.
pub fn spawn(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<ColorMaterial>,
    position: Vec2,
) -> Entity {
    let mut part = |mesh: Mesh, color: Color, x: f32, y: f32, z: f32| {
        (
            Mesh2d(meshes.add(mesh)),
            MeshMaterial2d(materials.add(color)),
            Transform::from_xyz(x, y, z),
        )
    };
    let triangle = |a: (f32, f32), b: (f32, f32), c: (f32, f32)| {
        Mesh::from(Triangle2d::new(a.into(), b.into(), c.into()))
    };
    let ellipse = |w: f32, h: f32| Mesh::from(Ellipse::new(w, h));
    let circle = |r: f32| Mesh::from(Circle::new(r));

    let bird = commands
        .spawn((
            DespawnOnExit(AppState::Playing),
            Bird {
                last_y: position.y,
                ..default()
            },
            Transform::from_translation(position.extend(10.0)),
            Visibility::default(),
        ))
        .id();

    let mut children = Vec::new();
    // Tail feathers and head crest.
    for (a, b, c, color) in [
        ((-20.0, 4.0), (-46.0, 16.0), (-38.0, 1.0), WING),
        ((-20.0, 0.0), (-48.0, 0.0), (-38.0, -11.0), WING_BACK),
        ((-6.0, 20.0), (-16.0, 37.0), (4.0, 23.0), WING),
        ((0.0, 21.0), (-2.0, 34.0), (11.0, 21.0), BODY),
    ] {
        children.push(
            commands
                .spawn(part(triangle(a, b, c), color, 0.0, 0.0, -0.2))
                .id(),
        );
    }
    // Body, face and upper beak.
    for (mesh, color, x, y, z) in [
        (ellipse(30.0, 26.0), OUTLINE, 0.0, 0.0, 0.0),
        (ellipse(27.5, 23.5), BODY, 0.0, 0.0, 0.1),
        (ellipse(18.0, 12.0), BELLY, 4.0, -9.0, 0.2),
        (circle(11.0), OUTLINE, 12.0, 9.0, 0.3),
        (circle(9.5), Color::WHITE, 12.0, 9.0, 0.4),
        (circle(4.8), OUTLINE, 15.0, 9.0, 0.5),
        (circle(1.7), Color::WHITE, 16.5, 11.0, 0.6),
        (ellipse(5.0, 3.0), CHEEK, 14.0, -5.0, 0.5),
        (
            triangle((0.0, 7.0), (0.0, -2.0), (20.0, -1.0)),
            BEAK,
            23.0,
            0.0,
            0.8,
        ),
    ] {
        children.push(commands.spawn(part(mesh, color, x, y, z)).id());
    }
    let jaw = part(
        triangle((0.0, 0.0), (0.0, -7.0), (15.0, -1.0)),
        BEAK_LOWER,
        23.0,
        -2.0,
        0.7,
    );
    children.push(commands.spawn((Jaw, jaw)).id());

    // Both wings: a pivot at the shoulder with the feathers trailing behind it.
    for (x, y, z, swing, color) in [
        (-2.0, 7.0, -0.4, 0.8, WING_BACK),
        (-5.0, 0.0, 0.9, 1.0, WING),
    ] {
        let feathers = [
            commands
                .spawn(part(ellipse(20.0, 12.0), OUTLINE, -13.0, 0.0, 0.0))
                .id(),
            commands
                .spawn(part(ellipse(17.5, 9.5), color, -13.0, 0.0, 0.01))
                .id(),
            commands
                .spawn(part(
                    triangle((-26.0, 7.0), (-42.0, -2.0), (-24.0, -7.0)),
                    color,
                    0.0,
                    0.0,
                    0.02,
                ))
                .id(),
        ];
        let wing = commands
            .spawn((
                Wing { swing },
                Transform::from_xyz(x, y, z),
                Visibility::default(),
            ))
            .add_children(&feathers)
            .id();
        children.push(wing);
    }

    commands.entity(bird).add_children(&children);
    bird
}

/// Wing beats per second: frantic when climbing, lazy when gliding down.
fn flap_rate(singing: bool, climb: f32) -> f32 {
    if climb > 40.0 {
        6.5
    } else if singing {
        3.5
    } else {
        1.5
    }
}

#[allow(clippy::type_complexity)] // disjoint queries need the filters
fn animate(
    time: Res<Time>,
    voice: Res<VoicePitch>,
    mut birds: Query<(&mut Bird, &mut Transform)>,
    mut wings: Query<(&Wing, &mut Transform), Without<Bird>>,
    mut jaws: Query<&mut Transform, (With<Jaw>, Without<Bird>, Without<Wing>)>,
) {
    let dt = time.delta_secs();
    if dt <= 0.0 {
        return;
    }
    let singing = voice.midi.is_some();
    let ease = 1.0 - (-8.0 * dt).exp();

    for (mut bird, mut transform) in &mut birds {
        let speed = (transform.translation.y - bird.last_y) / dt;
        bird.last_y = transform.translation.y;
        bird.climb += (speed - bird.climb) * ease;
        bird.flap_phase = (bird.flap_phase + TAU * flap_rate(singing, bird.climb) * dt) % TAU;
        bird.chomp = (bird.chomp - 4.0 * dt).max(0.0);

        // Nose up when climbing, down when sinking, plus the gulp bounce.
        transform.rotation = Quat::from_rotation_z((bird.climb / 500.0).clamp(-0.4, 0.4));
        let bounce = 0.25 * (bird.chomp * TAU / 2.0).sin();
        transform.scale = Vec3::new(1.0 + bounce, 1.0 + bounce, 1.0);

        let amplitude = if singing { 0.8 } else { 0.4 };
        for (wing, mut wing_transform) in &mut wings {
            // The wing points backwards, so a negative angle raises its tip.
            let angle = -amplitude * wing.swing * bird.flap_phase.sin();
            wing_transform.rotation = Quat::from_rotation_z(angle);
        }
    }

    let open = if singing { -0.5 } else { 0.0 };
    for mut jaw in &mut jaws {
        jaw.rotation = jaw.rotation.slerp(Quat::from_rotation_z(open), ease * 2.0);
    }
}

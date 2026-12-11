//! A little burst of confetti, for notes sung in tune.

use std::f32::consts::TAU;

use bevy::prelude::*;

use crate::AppState;

pub struct ParticlePlugin;

impl Plugin for ParticlePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, fly.run_if(in_state(AppState::Playing)));
    }
}

/// How long a particle lasts, in seconds.
const LIFE: f32 = 0.7;
const GRAVITY: f32 = 420.0;
const COLORS: [Color; 4] = [
    Color::srgb(1.0, 0.78, 0.05),
    Color::srgb(0.15, 0.7, 0.25),
    Color::srgb(0.95, 0.42, 0.08),
    Color::srgb(0.25, 0.5, 0.95),
];

#[derive(Component)]
struct Particle {
    velocity: Vec2,
    age: f32,
}

/// Throws particles out from `position`; a higher `strength` (from 1) throws
/// more of them, further.
pub fn burst(commands: &mut Commands, position: Vec2, strength: u32) {
    let count = 8 + 8 * strength;
    for i in 0..count {
        // Evenly around the circle, with speeds mixed so it does not look
        // like a ring.
        let angle = TAU * i as f32 / count as f32 + 0.4 * (i % 3) as f32;
        let speed = 110.0 + 45.0 * ((i * 7) % 5) as f32 + 20.0 * strength as f32;
        commands.spawn((
            DespawnOnExit(AppState::Playing),
            Particle {
                velocity: Vec2::from_angle(angle) * speed + Vec2::Y * 60.0,
                age: 0.0,
            },
            Sprite::from_color(COLORS[i as usize % COLORS.len()], Vec2::splat(9.0)),
            Transform::from_translation(position.extend(30.0))
                .with_rotation(Quat::from_rotation_z(angle)),
        ));
    }
}

fn fly(
    mut commands: Commands,
    time: Res<Time>,
    mut particles: Query<(Entity, &mut Particle, &mut Transform, &mut Sprite)>,
) {
    let dt = time.delta_secs();
    for (entity, mut particle, mut transform, mut sprite) in &mut particles {
        particle.age += dt;
        if particle.age >= LIFE {
            commands.entity(entity).despawn();
            continue;
        }
        particle.velocity.y -= GRAVITY * dt;
        transform.translation += (particle.velocity * dt).extend(0.0);
        transform.rotate_z(8.0 * dt);
        // Solid at first, then fading.
        sprite
            .color
            .set_alpha((2.0 * (1.0 - particle.age / LIFE)).min(1.0));
    }
}

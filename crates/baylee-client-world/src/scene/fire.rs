//! Bronze fire bowls. Share a small cycle of meshes across a whole scene,
//! including the sparks, so each animated flame needs only one draw.

mod flame;
mod iron;
#[cfg(test)]
mod tests;

use std::f32::consts::TAU;
use std::sync::Arc;

use baylee_world_protocol::Footprint;
use bevy::light::NotShadowCaster;
use bevy::prelude::*;

use super::{MotionSettings, Painter};

const FRAMES: usize = 48;
type Cycle = Arc<[Handle<Mesh>; FRAMES]>;

#[derive(Clone)]
pub(super) struct Kit {
    wall: Handle<Mesh>,
    standing: Handle<Mesh>,
    glow: Handle<StandardMaterial>,
    frames: Cycle,
}

impl Kit {
    fn new(meshes: &mut Assets<Mesh>, materials: &mut Assets<StandardMaterial>) -> Self {
        Self {
            wall: meshes.add(iron::basket(false)),
            standing: meshes.add(iron::basket(true)),
            glow: materials.add(StandardMaterial {
                unlit: true,
                fog_enabled: false,
                alpha_mode: AlphaMode::Blend,
                ..default()
            }),
            frames: Arc::new(std::array::from_fn(|i| {
                meshes.add(flame::frame(i as f32 / FRAMES as f32))
            })),
        }
    }
}

#[derive(Component)]
pub(crate) struct Hearth {
    frames: Cycle,
    phase: f32,
    power: f32,
    lamp: Entity,
}

impl Hearth {
    fn mesh(&self, cycle: f32) -> &Handle<Mesh> {
        &self.frames[(cycle * FRAMES as f32) as usize % FRAMES]
    }

    fn intensity(&self, cycle: f32) -> f32 {
        // The tall inner tongue swells three times and ripples seven times.
        // The coals continue to cast light through the troughs.
        let phase = cycle * TAU;
        self.power * (1.0 + 0.116 * (phase * 3.0).sin() + 0.052 * (phase * 7.0).sin())
    }
}

/// Keep the flame and metalwork visible only with the supporting masonry.
#[derive(Component)]
pub(crate) struct Mount(pub Entity);

/// Pairs of bracket anchors on the southern faces of the dungeon walls,
/// in world metres. Each bowl extends another 0.44 m south of its anchor.
/// The map and the scene use the same positions, even after layout edits.
pub fn sconces(obstacles: &[Footprint]) -> Vec<[Vec3; 2]> {
    let mut walls = Vec::new();
    for &wall in obstacles {
        if let Footprint::Rect { min, max } = wall
            && wall.valid()
            && max.z < 240
            && max.x - min.x > (max.z - min.z).max(12)
        {
            walls.push((min.z, max.z, min.x, max.x));
        }
    }
    walls.sort_unstable();
    walls
        .windows(2)
        .filter_map(|pair| {
            let (top, face, _, left) = pair[0];
            let (next_top, next_face, right, _) = pair[1];
            if (top, face) != (next_top, next_face) || !(20..=120).contains(&(right - left)) {
                return None;
            }
            let z = f32::from(face) * 0.1;
            Some([
                Vec3::new(f32::from(left) * 0.1 - 0.55, 1.28, z),
                Vec3::new(f32::from(right) * 0.1 + 0.55, 1.28, z),
            ])
        })
        // Bound extra point lights on a dense map independently of its props.
        .take(8)
        .collect()
}

pub(super) fn sconce(draw: &mut Painter, wall: Entity, anchor: Vec3) {
    kindle(draw, anchor + 0.44 * Vec3::Z, 1.0, Some(wall));
}

pub(super) fn gate(draw: &mut Painter, arch: Entity, at: Vec3) {
    for side in [-2.39, 2.39] {
        kindle(draw, at + Vec3::new(side, 1.53, 0.88), 0.9, Some(arch));
    }
}

pub(super) fn prop(draw: &mut Painter, at: Vec3, scale: f32) {
    kindle(draw, at + Vec3::Y * scale, scale, None);
}

fn kindle(draw: &mut Painter, at: Vec3, scale: f32, support: Option<Entity>) {
    let kit = draw
        .fire
        .get_or_insert_with(|| Kit::new(draw.meshes, draw.materials))
        .clone();
    let pose = Transform::from_translation(at).with_scale(Vec3::splat(scale));
    let iron = if support.is_some() {
        kit.wall
    } else {
        kit.standing
    };
    let basket = draw.prop(iron, draw.matte.clone(), pose);
    let power = 56_000.0 * scale * scale;
    let lamp = draw
        .commands
        .spawn((
            ChildOf(draw.parent),
            PointLight {
                color: Color::srgb(1.0, 0.526, 0.184),
                intensity: power,
                range: 5.4 * scale,
                radius: 0.21 * scale,
                shadow_maps_enabled: false,
                ..default()
            },
            Transform::from_translation(at + Vec3::Y * (0.28 * scale)),
        ))
        .id();
    let hearth = Hearth {
        frames: kit.frames,
        phase: (at.x * 0.173 + at.z * 0.269).rem_euclid(1.0),
        power,
        lamp,
    };
    let id = draw.prop(hearth.mesh(hearth.phase).clone(), kit.glow, pose);
    draw.commands.entity(id).insert((NotShadowCaster, hearth));
    if let Some(support) = support {
        draw.commands.entity(id).insert(Mount(support));
        draw.commands.entity(basket).insert(Mount(support));
    }
}

pub(crate) fn animate(
    time: Res<Time>,
    settings: Res<MotionSettings>,
    mut flames: Query<(&Hearth, &mut Mesh3d, &mut Transform)>,
    mut lights: Query<&mut PointLight>,
) {
    if settings.reduced {
        return;
    }
    let t = time.elapsed_secs_wrapped();
    for (hearth, mut mesh, mut pose) in &mut flames {
        let cycle = (hearth.phase + t * 0.5).fract();
        let frame = hearth.mesh(cycle);
        if mesh.0 != *frame {
            mesh.0 = frame.clone();
        }
        let p = pose.translation;
        let gust = 0.55
            + 0.30 * (t * 1.1 + p.x * 0.27 + p.z * 0.18).sin()
            + 0.15 * (t * 2.7 + p.z * 0.5).sin();
        let mut next = *pose;
        next.rotation = Quat::from_rotation_z(-0.2 * gust);
        pose.set_if_neq(next);
        if let Ok(mut lamp) = lights.get_mut(hearth.lamp) {
            let intensity = hearth.intensity(cycle);
            if (lamp.intensity - intensity).abs() > 0.1 {
                lamp.intensity = intensity;
            }
        }
    }
}

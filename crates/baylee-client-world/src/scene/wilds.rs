//! The road from Sonnenhain to Sternhafen. The editor's rectangles are
//! crops, open water and lava beds. Discs support fruit trees, willows
//! and crags. Keep both scenery and its depth occluder on the same anchor.

mod fen;
mod meadow;
mod ridge;
#[cfg(test)]
mod tests;

use baylee_world_protocol::{Footprint, Zone};
use bevy::{light::NotShadowCaster, prelude::*};

use super::{
    Cover, Drift, GOLD, MotionSettings, Painter, Patch, Scatter, garden, geometry::rgb, matte,
    radial, terrain, wood,
};
use crate::ground;

const TIMBER: u32 = 0x55_32_25;
const OAK: u32 = 0x9a_5b_32u32;
const IRON: u32 = 0x32_2c_35;

fn tint(hex: u32) -> Vec3 {
    Vec4::from_array(rgb(hex)).truncate()
}

/// Face-aligned stone grain with a quieter finish than polished paving.
/// A separate instance lets exactly one sight-line obstruction fade.
fn weathered(draw: &mut Painter) -> Handle<StandardMaterial> {
    let mut surface = draw
        .inlay
        .as_ref()
        .and_then(|id| draw.materials.get(id))
        .cloned()
        .unwrap_or_else(matte);
    surface.perceptual_roughness = 0.81;
    surface.metallic = 0.025;
    draw.materials.add(surface)
}

#[derive(Component)]
pub(crate) struct Wheel(f32);

/// The entire rotor moves as a rigid unit. Its support stays still so
/// turning the vanes does not invalidate the line of sight every frame.
pub(crate) fn blades(
    settings: Res<MotionSettings>,
    time: Res<Time>,
    mut rotors: Query<(&Wheel, &mut Transform)>,
) {
    if !settings.reduced {
        for (rate, mut pose) in &mut rotors {
            pose.rotate_local_z(rate.0 * time.delta_secs());
            pose.rotation = pose.rotation.normalize();
        }
    }
}

struct Mill {
    tower: Patch,
    rotor: Patch,
    hub: Vec3,
    height: f32,
    speed: f32,
    radius: f32,
}

impl Mill {
    /// Share a private material between the rotor and its support. Both
    /// fade together when they obscure the hero.
    fn mount(self, draw: &mut Painter, at: Vec3, radius: f32) {
        let scale = radius / self.radius;
        let material = weathered(draw);
        let pose = Transform::from_translation(at)
            .with_rotation(Quat::from_rotation_y(0.31))
            .with_scale(Vec3::splat(scale));
        let tower = draw.meshes.add(self.tower.dressed(pose));
        let body = draw.prop(tower, material.clone(), pose);
        draw.commands.entity(body).insert(Cover {
            radius: radius * 1.15,
            height: self.height * scale,
            transparent: false,
        });
        draw.commands.spawn((
            Mesh3d(draw.meshes.add(self.rotor.dressed(Transform::IDENTITY))),
            MeshMaterial3d(material),
            Transform::from_translation(self.hub).with_rotation(Quat::from_rotation_z(0.6)),
            Pickable::IGNORE,
            Wheel(self.speed),
            ChildOf(body),
        ));
    }
}

/// One local batch for scene highlights. Colour above one feeds the existing
/// bloom pass. Airborne motes move in the same time domain as the rest of the
/// scene and stop with reduced motion.
fn radiance(draw: &mut Painter, patch: Patch, origin: Vec3, gain: Vec3) -> Entity {
    let material = draw.materials.add(StandardMaterial {
        base_color: Color::linear_rgb(gain.x, gain.y, gain.z),
        unlit: true,
        ..matte()
    });
    let mesh = draw.meshes.add(patch.mesh());
    let id = draw.prop(mesh, material, Transform::from_translation(origin));
    draw.commands.entity(id).insert(NotShadowCaster);
    id
}

fn motes(draw: &mut Painter, pond: Rect, gain: Vec3, rng: &mut Scatter) {
    let mut dust = Patch::default();
    let centre = pond.center();
    let origin = Vec3::new(centre.x, 0.6, centre.y);
    for _ in 0..31 {
        let v = pond.size() * Vec2::new(rng.range(-0.49, 0.49), rng.range(-0.49, 0.49));
        let p = Vec3::new(v.x, rng.range(-0.19, 0.84), v.y);
        let size = rng.range(0.008, 0.031);
        dust.bud(p, Vec3::splat(size), rng.pick(&[0xff_ff_ff, 0xba_c7_c4]));
    }
    let id = radiance(draw, dust, origin, gain);
    draw.commands.entity(id).insert(Drift {
        origin,
        speed: rng.range(0.71, 1.4),
        swing: Vec3::new(0.25, 0.23, -0.07),
        spin: 0.,
    });
}

fn blocked(at: Vec3, obstacles: &[Footprint]) -> bool {
    obstacles.iter().any(|&item| match item {
        Footprint::Rect { min, max } => {
            let lo = ground(min);
            let hi = ground(max);
            (lo.x..hi.x).contains(&at.x) && (lo.z..hi.z).contains(&at.z)
        }
        Footprint::Disc { center, radius } => {
            ground(center).distance_squared(at) < (f32::from(radius) * 0.1).powi(2)
        }
    })
}

/// Split the ground cover into sectors. A close view only draws the nearby
/// verge, and the distant view reuses the garden's compact wind proxies.
fn verge(draw: &mut Painter, zone: Zone, obstacles: &[Footprint]) {
    let mut seed = Scatter(0x54f1_7be1);
    for x in -2..2 {
        for z in -2..2 {
            let mut herbs = garden::Planting::default();
            let mut pebbles = Patch::default();
            let mut grass = false;
            let mut stones = false;
            let mut cluster = || {
                Vec3::new(
                    (x as f32 + seed.unit()) * 14.,
                    -0.007,
                    (z as f32 + seed.unit()) * 14.,
                )
            };
            let mut rng = Scatter(((x + 2) * 4 + z + 2) as u32);
            for _ in 0..84 {
                let p = cluster();
                let margin = terrain::trail_distance(zone, p.xz());
                if margin < 1.75 || blocked(p, obstacles) {
                    continue;
                }
                let clump = rng.range(0.48, 1.06);
                if zone == Zone::Ridge || rng.unit() < 0.21 {
                    let extent = rng.range(0.04, 0.19);
                    wood::slate(
                        &mut pebbles,
                        p,
                        Vec3::new(1.0, 0.54, 0.71) * extent,
                        &mut rng,
                    );
                    stones = true;
                    if zone == Zone::Ridge && rng.unit() < 0.67 {
                        continue;
                    }
                }
                for _ in 0..3 {
                    let delta = Vec3::new(rng.range(-0.4, 0.4), 0., rng.range(-0.4, 0.4));
                    garden::tuft(&mut herbs, p + delta, clump, &mut rng);
                }
                let roadside = zone == Zone::Meadow && margin < 4.;
                let chance = if roadside { 0.18 } else { 0.073 };
                if zone != Zone::Ridge && rng.unit() < chance {
                    let size = if zone == Zone::Meadow { 1.15 } else { 0.61 };
                    garden::flowering_bush(&mut herbs, p, size * clump, &mut rng);
                }
                grass = true;
            }
            if grass {
                garden::bed(draw, herbs, Vec3::ZERO);
            }
            if stones {
                draw.detail(pebbles, Vec3::ZERO);
            }
        }
    }
}

pub(super) fn paint(draw: &mut Painter, zone: Zone, obstacles: &[Footprint]) {
    let mut rng = Scatter(0xb39c_7d2f);
    let mut beds = 0;
    let mut landmark = false;
    for &base in obstacles {
        if !base.valid() {
            continue;
        }
        match base {
            Footprint::Rect { min, max } => {
                let rect = Rect {
                    min: ground(min).xz(),
                    max: ground(max).xz(),
                };
                // Keep editor changes bounded. Dense planting, sockets for
                // moving lights and shore furniture are limited per region.
                let rich = beds < 4 && rect.size().min_element() >= 3.;
                beds += 1;
                match zone {
                    Zone::Meadow => meadow::grain(draw, rect, rich, &mut rng),
                    Zone::Fen => fen::shore(draw, rect, rich, &mut rng),
                    Zone::Ridge => ridge::fissure(draw, rect, rich, &mut rng),
                    _ => {}
                }
            }
            Footprint::Disc { center, radius } => {
                let at = ground(center);
                let r = f32::from(radius) / 10.;
                match zone {
                    Zone::Meadow | Zone::Ridge if !landmark && (20..=30).contains(&radius) => {
                        let mill = if zone == Zone::Meadow {
                            meadow::windmill(&mut rng)
                        } else {
                            ridge::winding_house(&mut rng)
                        };
                        mill.mount(draw, at, r);
                        landmark = true;
                    }
                    Zone::Meadow if radius >= 10 => meadow::hay(draw, at, r),
                    Zone::Meadow => meadow::orchard(draw, at, r, &mut rng),
                    Zone::Fen => fen::willow(draw, at, r, &mut rng),
                    Zone::Ridge => ridge::crag(draw, at, r, &mut rng),
                    _ => {}
                }
            }
        }
    }
    verge(draw, zone, obstacles);
}

//! Field, marsh, ridge, glacier and canyon. Rectangles are banks, fields
//! or ice shelves. Discs support trees, crags and local landmarks.
//! Keep scenery and its depth occluder on the same anchor.

mod beacons;
mod fen;
mod frost;
mod gorge;
mod groundcover;
mod grove;
mod meadow;
mod ridge;
#[cfg(test)]
mod tests;

use baylee_world_protocol::{Footprint, Point, Prop, Zone};
use bevy::{light::NotShadowCaster, prelude::*};

use super::{
    Cover, Drift, GOLD, MotionSettings, Painter, Patch, Scatter, garden, geometry::rgb, matte,
    radial, terrain, wood,
};
use crate::ground;

const TIMBER: u32 = 0x55_32_25;
const OAK: u32 = 0x9a_5b_32u32;
const IRON: u32 = 0x32_2c_35;

pub(super) fn tint(hex: u32) -> Vec3 {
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

/// The axle faces the main road. The tower owns its independently turning
/// wheel and its fading material, including for the two celestial beacons.
struct Mechanism {
    tower: Patch,
    rotor: Patch,
    hub: Vec3,
    height: f32,
    speed: f32,
    radius: f32,
}

impl Mechanism {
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

pub(super) fn outcrop(
    draw: &mut Painter,
    art: Patch,
    pose: Transform,
    radius: f32,
    height: f32,
) -> Entity {
    let mesh = draw.meshes.add(art.dressed(pose));
    let material = weathered(draw);
    let entity = draw.prop(mesh, material, pose);
    draw.commands.entity(entity).insert(Cover {
        radius,
        height,
        transparent: false,
    });
    entity
}

/// One local batch for scene highlights. Colour above one feeds the existing
/// bloom pass. Airborne motes move in the same time domain as the rest of the
/// scene and stop with reduced motion.
pub(super) fn radiance(draw: &mut Painter, patch: Patch, origin: Vec3, gain: Vec3) -> Entity {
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

pub(super) fn blocked(at: Vec3, obstacles: &[Footprint]) -> bool {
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

/// Reuse the same culled sectors across the highlands.
pub(super) fn understory(draw: &mut Painter, zone: Zone, obstacles: &[Footprint]) {
    groundcover::paint(draw, zone, obstacles, true);
}

/// In the outer camps the collision circles under stalls, columns and crates
/// are painted by the scenery kit. Older compact maps have no such markers.
fn supplied_by_kit(zone: Zone, center: Point, radius: i16, scenery: &[Prop]) -> bool {
    matches!(zone, Zone::Meadow | Zone::Fen | Zone::Ridge)
        && !center.within(Point::COMPACT)
        && matches!(radius, 1..=6 | 16..=18)
        && scenery
            .iter()
            .any(|prop| prop.at.distance_squared(center) <= i64::from(radius).pow(2))
}

pub(super) fn paint(
    draw: &mut Painter,
    zone: Zone,
    obstacles: &[Footprint],
    extent: i16,
    scenery: &[Prop],
) {
    let mut rng = Scatter(0xb39c_7d2f);
    let mut beds = 0;
    let mut landmarks = 0;
    let expanded = extent > Point::COMPACT;
    let (max_beds, max_mills) = if expanded { (7, 2) } else { (4, 1) };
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
                let rich = beds < max_beds && rect.size().min_element() >= 3.;
                beds += 1;
                match zone {
                    Zone::Meadow => meadow::grain(draw, rect, rich, &mut rng),
                    Zone::Fen => fen::shore(draw, rect, rich, &mut rng),
                    Zone::Ridge => ridge::fissure(draw, rect, rich, &mut rng),
                    Zone::Frost => frost::ice(draw, rect, rich, &mut rng),
                    Zone::Gorge => gorge::oasis(draw, rect, rich, &mut rng),
                    _ => {}
                }
            }
            Footprint::Disc { center, radius } => {
                let at = ground(center);
                let r = f32::from(radius) / 10.;
                if supplied_by_kit(zone, center, radius, scenery) {
                    continue;
                }
                match zone {
                    Zone::Meadow | Zone::Ridge
                        if landmarks < max_mills && (20..=30).contains(&radius) =>
                    {
                        let mill = if zone == Zone::Meadow {
                            meadow::windmill(&mut rng)
                        } else {
                            ridge::winding_house(&mut rng)
                        };
                        mill.mount(draw, at, r);
                        landmarks += 1;
                    }
                    Zone::Frost | Zone::Gorge if landmarks == 0 && (30..=34).contains(&radius) => {
                        beacons::mount(draw, zone, at, r);
                        landmarks += 1;
                    }
                    Zone::Meadow if radius >= 10 => meadow::hay(draw, at, r),
                    Zone::Meadow => meadow::orchard(draw, at, r, &mut rng),
                    Zone::Fen => fen::willow(draw, at, r, &mut rng),
                    Zone::Ridge => ridge::crag(draw, at, r, &mut rng),
                    Zone::Frost if radius >= 20 => frost::spire(draw, at, r, &mut rng),
                    Zone::Frost => frost::fir(draw, at, r, &mut rng),
                    Zone::Gorge if radius >= 20 => gorge::mesa(draw, at, r, &mut rng),
                    Zone::Gorge => gorge::palm(draw, at, r, &mut rng),
                    _ => {}
                }
            }
        }
    }
    groundcover::paint(draw, zone, obstacles, expanded);
}

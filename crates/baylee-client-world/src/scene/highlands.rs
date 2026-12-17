//! The moon grove and the storm citadel. Every solid landmark is rooted
//! at an authored blocker. Loose petals, grass and rubble stay ankle high.

mod bloom;
mod storm;
#[cfg(test)]
mod tests;

use baylee_world_protocol::{Footprint, Zone};
use bevy::prelude::*;

use super::{
    Cover, Drift, MotionSettings, Painter, Patch, Scatter,
    dungeon::Wall,
    fire::Mount,
    garden::{self, Planting, Print},
    geometry::rgb,
    radial,
    wilds::{self, outcrop, radiance, tint},
    wood,
};
use crate::ground;

/// Each moving layer is one rigid mesh. A fork of lightning keeps both
/// endpoints on the axis. The moths drift above the ponds and roots.
#[derive(Component)]
pub(crate) enum Halo {
    Moths { phase: f32, centre: Vec3 },
    Lightning { phase: f32 },
}

pub(crate) fn animate(
    settings: Res<MotionSettings>,
    time: Res<Time>,
    mut layers: Query<(&Halo, &mut Transform)>,
) {
    if settings.reduced {
        return;
    }
    let t = time.elapsed_secs_wrapped();
    for (layer, mut pose) in &mut layers {
        match *layer {
            Halo::Moths { phase, centre } => {
                let beat = 1.37 * t + phase;
                pose.translation = centre
                    + Vec3::new(
                        0.13 * beat.sin(),
                        0.18 * (1.3 * beat).sin(),
                        0.15 * beat.cos(),
                    );
                pose.rotation = Quat::from_rotation_y(0.23 * t + phase);
            }
            Halo::Lightning { phase } => {
                let charge = (1.9 * t + phase).sin();
                let radius = 0.83 + charge * 0.13 + 0.041 * (phase + 6. * t).cos();
                pose.scale = Vec3::new(radius, 1., radius);
                pose.rotation = Quat::from_rotation_y(phase - 0.58 * t + 0.13 * charge);
            }
        }
    }
}

/// Keep lights independent of the ornaments hidden by the sight-line pass.
fn glow(draw: &mut Painter, at: Vec3, color: Color) {
    draw.commands.spawn((
        ChildOf(draw.parent),
        PointLight {
            color,
            intensity: 30_000.,
            range: 5.2,
            radius: 0.35,
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_translation(at),
    ));
}

pub(super) fn paint(draw: &mut Painter, zone: Zone, obstacles: &[Footprint]) {
    if !matches!(zone, Zone::Bloom | Zone::Summit) {
        return;
    }
    let mut rng = Scatter(0x20c3_bd91);
    let mut landmark = false;
    let mut conductors = 0;
    let mut discs = 0;
    let mut banks = 0;
    for &base in obstacles {
        if !base.valid() {
            continue;
        }
        // An edited zone may contain many more obstacles than the shipped
        // valley. Keep the collision silhouettes, limit the ornaments.
        match base {
            Footprint::Disc { center, radius } => {
                let at = ground(center);
                let r = f32::from(radius) * 0.1;
                let prime = !landmark && (26..=36).contains(&radius);
                landmark |= prime;
                discs += 1;
                if !prime && (discs > 24 || radius > 36) {
                    let mut rock = Patch::default();
                    let h = r.min(2.5);
                    rock.stem(Vec3::NEG_Y * 0.04, Vec3::Y * h, r, 0.7 * r, 9, 0x4c_51_60);
                    let mesh = draw.meshes.add(rock.mesh());
                    draw.building(mesh, Transform::from_translation(at), r, h);
                } else if zone == Zone::Bloom {
                    bloom::tree(draw, at, r, prime, &mut rng);
                } else if radius >= 20 {
                    // Reserve the eighth light for the main crown, even
                    // when the editor places that tower after the others.
                    let crown = if prime {
                        storm::Crown::High
                    } else if conductors < 7 {
                        conductors += 1;
                        storm::Crown::Charged
                    } else {
                        storm::Crown::Dormant
                    };
                    storm::tower(draw, at, r, crown, &mut rng);
                } else {
                    storm::crag(draw, at, r, &mut rng);
                }
            }
            Footprint::Rect { min, max } => {
                let rect = Rect {
                    min: ground(min).xz(),
                    max: ground(max).xz(),
                };
                if zone == Zone::Bloom {
                    if banks < 6 && rect.size().min_element() >= 3. {
                        bloom::pool(draw, rect, &mut rng);
                    }
                } else {
                    let ornate = banks < 12 && rect.size().min_element() >= 0.8;
                    storm::wall(draw, rect, ornate, &mut rng);
                }
                banks += 1;
            }
        }
    }
    wilds::understory(draw, zone, obstacles);
}

/// A few blades per clump, clustered on the same road-free sectors as
/// the lower valleys. The fallen petals give way to wind-blown scree.
pub(super) fn understory(
    herbs: &mut Planting,
    litter: &mut Patch,
    zone: Zone,
    p: Vec3,
    clump: f32,
    rng: &mut Scatter,
) {
    let moon = zone == Zone::Bloom;
    let (print, colors, rock) = if moon {
        (
            Print::Fern,
            [0x12_2a_40, 0x37_67_72, 0x79_c1_ab],
            rng.pick(&[0xdc_a1_e2, 0x95_70_cf, 0x71_62_ae]),
        )
    } else {
        (
            Print::Grass,
            [0x28_33_45, 0x56_67_70, 0x9a_ac_98],
            rng.pick(&[0x76_89_94, 0x43_52_66, 0x46_71_74]),
        )
    };
    let palette = colors.map(tint);
    let offset = rng.0 % 12;
    for i in 0..3 {
        let v = radial(offset + i * 4, 12);
        let direction = v * 0.23 + Vec3::Y * rng.range(0.18, 0.39);
        herbs.leaf(
            print,
            p,
            clump * direction,
            clump * 0.13,
            palette,
            [0., 0.053],
        );
        let tip = v * clump * rng.range(0.24, 0.53);
        let side = v.cross(Vec3::Y);
        let centre = p + tip + 0.024 * Vec3::Y;
        let size = if moon { 0.054 } else { 0.125 } * clump;
        let edge = centre + side * size;
        let peak = centre + Vec3::Y * size * 0.48;
        litter.tri(centre - v * size, peak, edge, rock);
        litter.tri(centre + v * size, edge, peak, rock);
    }
    if moon && rng.unit() < 0.16 {
        let tip = p + Vec3::Y * clump * 0.45;
        herbs.stem(p, tip, 0.012, palette[1], [0., 0.059]);
        let petals = [0x7d_4c_92, 0xd3_80_dc, 0xff_df_ef].map(tint);
        for i in 0..5 {
            let span = (radial(i, 5) + Vec3::Y * 0.62) * clump * 0.134;
            herbs.leaf(
                Print::Petal,
                tip,
                span,
                0.051 * clump,
                petals,
                [0.059, 0.093],
            );
        }
    }
}

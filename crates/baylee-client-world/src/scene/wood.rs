//! The woodland uses one canopy per grove. The darker evergreen silhouettes
//! make the copper path and the half-buried jade gates easy to read.

use baylee_world_protocol::{Point, Snapshot, Zone};
use bevy::prelude::*;

use super::{Landmark, Painter, Patch, Scatter, garden, geometry::rgb, radial};

const COPSE_X: f32 = 14.0;
const ROWS: [f32; 3] = [-13.0, 0.0, 13.0];
const RUIN_ROWS: [f32; 4] = [-18.2, -15.7, -13.1, -10.6];

/// The narrow cross trails reach the gaps between groves. Use the same
/// margin to paint the track and to keep plants back from its centre.
pub(super) fn trail_margin(p: Vec2) -> f32 {
    let main = 1.6 * (0.32 * p.y).sin() + 0.61 * (0.68 * p.y).cos();
    let crossing = (p.y + 0.51 * (p.x * 0.52).sin()).abs();
    let detour = (crossing - 6.5).abs().min((crossing - 20.3).abs());
    (main - p.x).abs().min(detour + 1.18)
}

/// Split slate catches the sun on the crown and darkens into the moss.
pub(super) fn slate(art: &mut Patch, at: Vec3, radii: Vec3, rng: &mut Scatter) {
    let twist = Quat::from_rotation_y(rng.range(0.0, std::f32::consts::TAU));
    let top = at + Vec3::Y * radii.y;
    let shoulder = Vec3::new(rng.range(-0.2, 0.2), 0.0, rng.range(-0.16, 0.16));
    let edges: [_; 8] = std::array::from_fn(|i| {
        let edge = radial(i as u32, 8) * rng.range(0.77, 1.15);
        let foot = edge - Vec3::Y * 0.33;
        let rim = edge * rng.range(0.79, 1.0) + shoulder + Vec3::Y * rng.range(0.38, 0.75);
        let cap = edge * 0.63 + shoulder + Vec3::Y * rng.range(0.76, 1.0);
        [foot, rim, cap].map(|v| at + twist * (v * radii))
    });
    let wet = rgb(0x15_23_23);
    let rock = rgb(rng.pick(&[0x46_50_57, 0x55_55_51, 0x52_54_62, 0x42_51_4b]));
    let moss = rng.pick(&[0x56_66_3b, 0x3d_5d_40, 0x49_67_43, 0x66_72_54]);
    for (i, &[lo, edge, cap]) in edges.iter().enumerate() {
        let [next, wall, lid] = edges[(i + 1) % edges.len()];
        let fleck = rng.pick(&[0x67_6a_65, 0x70_78_7b, 0x5c_62_63, moss]);
        art.tri_coloured(lo, next, edge, [wet, wet, rock]);
        art.tri_coloured(edge, next, wall, [rock, wet, rock]);
        art.tri_coloured(edge, wall, lid, [rock, rock, rgb(fleck)]);
        art.tri_coloured(edge, lid, cap, [rock, rgb(fleck), rgb(fleck)]);
        art.tri(cap, lid, top, if rng.unit() < 0.65 { moss } else { fleck });
    }
}

/// A snap near the trail exposes the pale heartwood of a windfall.
/// The two broken limbs and a fern obscure its other end in the moss.
fn windfall(
    herbs: &mut garden::Planting,
    floor: &mut Patch,
    start: Vec3,
    inward: Vec3,
    rng: &mut Scatter,
) {
    let axis = (inward + Vec3::Z * rng.range(-0.49, 0.49)).normalize();
    let a = start + Vec3::Y * 0.27;
    let b = a + axis * 2.43 - Vec3::Y * 0.18;
    garden::limb::<10>(herbs, &[(a, 0.23), (a.lerp(b, 0.5), 0.19), (b, 0.15)]);
    for (r, color) in [
        (0.214, 0x61_3e_2a),
        (0.193, 0xb5_85_55),
        (0.134, 0x99_68_3c),
        (0.117, 0xa9_77_49),
        (0.079, 0x8c_5a_41),
    ] {
        floor.stem(a, a - axis * (0.018 - r * 0.061), r, r, 12, color);
    }
    for (t, sign) in [(0.27, -1.), (0.69, 1.)] {
        let p = a.lerp(b, t);
        let v = axis * 0.24 + Vec3::Y * 0.35 + Vec3::Z * sign * 0.34;
        floor.stem(p, p + v, 0.087, 0.033, 6, 0x53_3d_31);
        floor.stem(p + v, p + v * 1.029, 0.029, 0.023, 5, 0xd2_a7_67);
        garden::tuft(herbs, p + Vec3::Z * sign * 0.21 - Vec3::Y * p.y, 1.32, rng);
    }
    garden::shrub(herbs, b - Vec3::Y * b.y, 0.91, rng);
}

fn grove(draw: &mut Painter, centre: Vec3, rng: &mut Scatter) {
    let mut grove = garden::Planting::default();
    let mut bushes = garden::Planting::default();
    let mut floor = Patch::default();
    let clearing = rng.pick(&[-1, 0, 1]);
    let inward = Vec3::X * centre.x.signum();
    let gap = Vec3::Z * (clearing as f32 * 2.05) - inward * 5.41;
    windfall(&mut bushes, &mut floor, gap, inward, rng);
    for x in -2..=2 {
        for z in -2..=2 {
            if z == clearing && x as f32 * inward.x < 0. {
                continue;
            }
            let tree = Vec3::new(
                x as f32 * 2.37 + rng.range(-0.78, 0.78),
                0.0,
                z as f32 * 2.03 + rng.range(-0.76, 0.76),
            );
            let outer = tree.x.abs() > 3.7 || tree.z.abs() > 3.85;
            let size = if outer {
                rng.range(0.59, 1.21)
            } else {
                rng.range(1.02, 1.37)
            };
            if rng.unit() < 0.35 {
                let palette = rng.pick(&[
                    [0x12_30_2d, 0x28_54_41, 0x76_93_4d],
                    [0x18_30_25, 0x53_74_39, 0xbc_b6_5c],
                    [0x11_2c_30, 0x36_62_51, 0x8a_a8_69],
                ]);
                garden::tree(&mut grove, tree, size, palette, rng);
                if outer {
                    garden::leaf_litter(&mut bushes, tree, rng);
                }
            } else {
                garden::pine(&mut grove, tree, size, rng);
            }
            if rng.unit() < 0.62 {
                let size = rng.range(0.34, 1.05);
                let rock = Vec3::new(1.02, rng.range(0.32, 0.95), 0.91) * size;
                let offset = radial(rng.0 % 27, 27) * 0.63;
                slate(&mut floor, tree + offset, rock, rng);
            }
        }
    }
    for _ in 0..52 {
        let p = Vec3::new(rng.range(-6.0, 6.0), 0.0, rng.range(-5.0, 5.0));
        garden::shrub(&mut bushes, p, rng.range(0.85, 1.64), rng);
    }
    draw.detail(floor, centre);
    garden::bed(draw, bushes, centre);
    garden::canopy(draw, grove, centre, 6.8, 8.5);
}

fn clearing(draw: &mut Painter, rng: &mut Scatter) {
    let mut herbs = garden::Planting::default();
    let mut rocks = Patch::default();
    for _ in 0..3_400 {
        let z = rng.range(-25.0, 25.0);
        let x = rng.range(-8.6, 8.6);
        if x.hypot(z + 14.0) < 5.71 || x.hypot(z - 20.0) < 2.57 {
            continue;
        }
        let distance = trail_margin(Vec2::new(x, z));
        let at = Vec3::new(x, -0.011, z);
        if distance > rng.range(1.58, 2.29) {
            garden::tuft(&mut herbs, at, rng.range(0.61, 1.34), rng);
            if distance > 2.45 && rng.unit() < 0.043 {
                let size = rng.range(0.35, 0.65);
                slate(&mut rocks, at, Vec3::new(0.63, 0.27, 0.39) * size, rng);
                garden::flowering_bush(&mut herbs, at + Vec3::X * 0.19, size, rng);
                garden::shrub(&mut herbs, at - Vec3::Z * 0.31, size * 0.85, rng);
            }
        } else if distance > 1.35 {
            let extent = rng.range(0.035, 0.124);
            slate(&mut rocks, at, Vec3::new(1.0, 0.44, 0.63) * extent, rng);
        }
    }
    for s in [-1.0, 1.0] {
        for row in ROWS {
            for _ in 0..22 {
                let p = Vec3::new(s * rng.range(7.98, 9.3), 0.0, row + rng.range(-4.83, 4.83));
                garden::flowering_bush(&mut herbs, p, rng.range(0.62, 1.15), rng);
            }
        }
    }
    garden::bed(draw, herbs, Vec3::ZERO);
    draw.detail(rocks, Vec3::ZERO);
}

fn sanctuary(draw: &mut Painter, rng: &mut Scatter) {
    let mut stones = Patch::default();
    for i in 0..36 {
        let v = radial(i, 36);
        let next = radial((i + 1) % 36, 36);
        for inside in [1.71, 2.14, 4.62, 5.53] {
            if rng.unit() < 0.11 {
                continue;
            }
            let outside = inside + rng.range(0.18, 0.31);
            let c = Vec3::Y * 0.01;
            let a = v.lerp(next, 0.02);
            let b = next.lerp(v, 0.02);
            stones.quad(
                c + a * inside,
                c + a * outside,
                c + b * outside,
                c + b * inside,
                rng.pick(&[0x41_51_49, 0x3e_58_55, 0x43_54_56]),
            );
        }
    }
    for r in [1.71, 2.44, 4.62, 4.83, 5.66] {
        stones.band(Vec3::Y * 0.016, r, r + 0.042, 96, 0xac_83_46);
    }
    draw.inlay(stones, Vec3::new(0.0, 0.0, -14.0));

    for s in [-1.0, 1.0] {
        for z in RUIN_ROWS {
            let p = Vec3::new(s * 5.1, 0.0, z);
            draw.landmark(Landmark::Ruin, p, -s * rng.range(0.25, 1.5));
        }
    }
}

pub(super) fn paint(draw: &mut Painter, snapshot: &Snapshot) {
    let expanded = snapshot.routes.radius(Zone::Forest) > Point::COMPACT;
    let mut rng = Scatter(0x5cf1_9537);
    for sign in [-1.0, 1.0] {
        for row in ROWS {
            grove(draw, Vec3::new(COPSE_X * sign, 0.0, row), &mut rng);
        }
        if expanded {
            continue;
        }
        // The rim used to wrap two sides of the zone in one very large
        // batch. Cull and simplify each stretch of five or six pines.
        let mut edges: [[garden::Planting; 2]; 5] = default();
        // The south and east borders are between the lens and the player.
        // Leave the walkable square visible even at z=24. Scale the southern
        // silhouettes so the tallest crowns sit below the hero's sight line.
        let (east, south, height) = if sign > 0.0 {
            (3.75, 6.6, 0.64)
        } else {
            (0.0, 0.0, 1.0)
        };
        for j in -13..14 {
            let [vertical, horizontal] = &mut edges[((j + 13) / 6) as usize];
            let at = Vec3::new(sign * rng.range(25.5, 28.5) + east, 0.0, j as f32 * 2.9);
            garden::pine(vertical, at, rng.range(0.95, 1.62), &mut rng);
            let at = Vec3::new(j as f32 * 2.62, 0.0, sign * rng.range(25.6, 28.5) + south);
            garden::pine(horizontal, at, rng.range(1.15, 1.8) * height, &mut rng);
        }
        for grove in edges.into_iter().flatten() {
            garden::bed(draw, grove, Vec3::ZERO);
        }
    }
    clearing(draw, &mut rng);
    sanctuary(draw, &mut rng);
    if expanded {
        super::outskirts::paint(draw, snapshot);
    }
}

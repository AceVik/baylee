//! The woodland uses one canopy per grove. The darker evergreen silhouettes
//! make the copper path and the half-buried jade gates easy to read.

use bevy::prelude::*;

use super::{Drift, IVORY, Landmark, Painter, Patch, Scatter, garden, geometry::rgb, radial};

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

fn grove(draw: &mut Painter, centre: Vec3, rng: &mut Scatter) {
    let mut grove = garden::Planting::default();
    let mut bushes = garden::Planting::default();
    let mut floor = Patch::default();
    for x in -2..=2 {
        for z in -2..=2 {
            let tree = Vec3::new(
                x as f32 * 2.41 + rng.range(-0.55, 0.55),
                0.0,
                z as f32 * 2.05 + rng.range(-0.48, 0.48),
            );
            let size = rng.range(0.92, 1.38);
            if rng.unit() < 0.35 {
                garden::tree(
                    &mut grove,
                    tree,
                    size,
                    [0x12_30_2d, 0x28_54_41, 0x76_93_4d],
                    rng,
                );
            } else {
                garden::pine(&mut grove, tree, size, rng);
            }
            let size = rng.range(0.49, 1.12);
            let rock = Vec3::new(1.17, rng.range(0.44, 1.29), 1.03) * size;
            slate(&mut floor, tree, rock, rng);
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
    let mut motes = Patch::default();
    for _ in 0..185 {
        let p = Vec3::new(
            rng.range(-8.2, 8.2),
            rng.range(0.18, 3.92),
            rng.range(-24.0, 24.0),
        );
        let r = rng.range(0.011, 0.035);
        motes.bud(
            p,
            Vec3::splat(r),
            rng.pick(&[0x9f_ff_f6, 0xed_ff_8c, IVORY]),
        );
    }
    draw.sparkle(
        motes,
        Drift {
            speed: 0.74,
            swing: Vec3::new(0.09, 0.3, 0.21),
            spin: 0.0,
            origin: Vec3::ZERO,
        },
    );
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

pub(super) fn paint(draw: &mut Painter) {
    let mut rng = Scatter(0x5cf1_9537);
    for sign in [-1.0, 1.0] {
        for row in ROWS {
            grove(draw, Vec3::new(COPSE_X * sign, 0.0, row), &mut rng);
        }
        let mut rim = garden::Planting::default();
        // The south and east borders are between the lens and the player.
        // Leave the walkable square visible even at z=24. Scale the southern
        // silhouettes so the tallest crowns sit below the hero's sight line.
        let (east, south, height) = if sign > 0.0 {
            (3.75, 6.6, 0.64)
        } else {
            (0.0, 0.0, 1.0)
        };
        for j in -13..14 {
            let at = Vec3::new(sign * rng.range(25.5, 28.5) + east, 0.0, j as f32 * 2.9);
            garden::pine(&mut rim, at, rng.range(0.95, 1.62), &mut rng);
            let at = Vec3::new(j as f32 * 2.62, 0.0, sign * rng.range(25.6, 28.5) + south);
            garden::pine(&mut rim, at, rng.range(1.15, 1.8) * height, &mut rng);
        }
        garden::bed(draw, rim, Vec3::ZERO);
    }
    clearing(draw, &mut rng);
    sanctuary(draw, &mut rng);
}

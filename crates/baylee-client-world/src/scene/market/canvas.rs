//! Stitched cloth. A sampled surface gives the roof a sag between beams and
//! smaller flutes between seams. Piping follows the same surface exactly.

use std::f32::consts::PI;

use bevy::prelude::*;

use super::{BRONZE, GOLD, Patch, rgb};

const TONES: [usize; 9] = [0, 1, 0, 2, 1, 2, 0, 1, 0];
const PANELS: usize = TONES.len();

fn roof(u: f32, t: f32, side: f32) -> Vec3 {
    let x = u / PANELS as f32 * 2.0 - 1.0;
    let fold = (u * PI).sin().powi(2);
    let sag = 0.18 * (t * PI).sin() + 0.084 * (1.0 - x * x);
    let y = 2.74 - 0.61 * t - sag - 0.048 * fold * t;
    Vec3::new(x * (1.53 + 0.07 * t), y, side * t * 1.08)
}

fn normal(u: f32, t: f32, side: f32) -> Vec3 {
    let across = roof(u + 0.01, t, side) - roof(u - 0.01, t, side);
    let down = roof(u, t + 0.01, side) - roof(u, t - 0.01, side);
    side * down.cross(across).normalize()
}

fn apron(u: f32, t: f32, side: f32) -> Vec3 {
    let fold = (PI * u).sin().powi(2);
    let h = 0.13 + 0.122 * fold.sqrt();
    roof(u, 1.0, side) + t * Vec3::new(0.0, -h, side * 0.052 * (1.0 - fold))
}

fn hems(patch: &mut Patch, side: f32, u: f32, v: f32, dye: u32) {
    let point = |t| apron(u, t, side);
    let next = |t| apron(v, t, side);
    for (a, b, color) in [
        (0.0, 0.12, BRONZE),
        (0.12, 0.75, dye),
        (0.75, 0.86, GOLD),
        (0.86, 1.0, BRONZE),
    ] {
        patch.quad(point(a), next(a), next(b), point(b), color);
    }
}

fn cloth(patch: &mut Patch, side: f32, panel: usize, dye: u32) {
    let pigment = Vec4::from_array(rgb(dye)).truncate();
    for x in 0..8 {
        let u = panel as f32 + x as f32 * 0.125;
        let v = u + 0.125;
        hems(patch, side, u, v, dye);
        for j in 0..9 {
            let t = j as f32 / 9.0;
            let w = (j + 1) as f32 / 9.0;
            let mut corners = [(u, t), (u, w), (v, w), (v, t)];
            if side < 0.0 {
                corners.reverse();
            }
            let points = corners.map(|(a, b)| roof(a, b, side));
            let normals = corners.map(|(a, b)| normal(a, b, side));
            let colors = corners.map(|(a, b)| {
                let fade = 1.26 - 0.42 * b - 0.29 * (PI * a).sin().powi(2);
                (pigment * fade).extend(1.0).to_array()
            });
            for tri in [[0, 1, 2], [2, 3, 0]] {
                patch.tri_smooth(
                    tri.map(|i| points[i]),
                    tri.map(|i| normals[i]),
                    tri.map(|i| colors[i]),
                );
            }
        }
    }
}

fn piping(patch: &mut Patch, side: f32, seam: usize) {
    let u = seam as f32;
    let outer = seam == 0 || seam == PANELS;
    let color = if outer || seam == 3 || seam == 6 {
        GOLD
    } else {
        BRONZE
    };
    let width = if outer { 0.047 } else { 0.021 };
    let point = |x, j: usize| roof(x, j as f32 / 9.0, side) + Vec3::Y * 0.006;
    for j in 0..9 {
        patch.quad(
            point(u - width, j),
            point(u - width, j + 1),
            point(u + width, j + 1),
            point(u + width, j),
            color,
        );
    }
}

/// A climbing sprig embroidered across the central gore, fitted to the
/// curvature of the cloth in the same coordinates as the piping.
fn sprig(patch: &mut Patch, side: f32) {
    let point = |x: f32, t: f32| roof(4.5 + x, t, side) + Vec3::Y * 0.014;
    for i in 0..7 {
        let t = 0.23 + i as f32 * 0.09;
        patch.quad(
            point(-0.02, t),
            point(0.02, t),
            point(0.02, t + 0.09),
            point(-0.02, t + 0.09),
            GOLD,
        );
        let x: f32 = if i % 2 == 0 { 0.29 } else { -0.29 };
        patch.quad(
            point(0.02 * x.signum(), t + 0.09),
            point(x, t + 0.03),
            point(x, t - 0.05),
            point(x * 0.46, t - 0.015),
            GOLD,
        );
    }
}

pub(super) fn canopy(patch: &mut Patch, east: bool) {
    let dyes = if east {
        [0x13_3f_4c, 0x18_58_59, 0x1d_6d_69]
    } else {
        [0x56_1b_31, 0x76_24_35, 0x99_34_39]
    };
    for side in [-1.0, 1.0] {
        for (i, tone) in TONES.into_iter().enumerate() {
            cloth(patch, side, i, dyes[tone]);
        }
        for i in 0..=PANELS {
            piping(patch, side, i);
        }
        sprig(patch, side);
    }
}

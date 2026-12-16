//! Three shared meshes per ward. Additive vertex paint keeps the cage
//! luminous through bloom while leaving the players and world readable.

use super::{HEIGHT, SIDES};
use crate::scene::geometry::{Patch, Scatter, radial, rgb};
use bevy::prelude::*;

const GOLD: u32 = 0xff_cb_6e;
const ICE: u32 = 0x7d_f6_ff;
const LAVENDER: u32 = 0xbd_a9_ff;
const BLUE: u32 = 0x62_9b_ff;

pub(super) struct Art {
    pub(super) layers: [Handle<Mesh>; 3],
    pub(super) light: Handle<StandardMaterial>,
}

impl Art {
    pub(super) fn new(meshes: &mut Assets<Mesh>, materials: &mut Assets<StandardMaterial>) -> Self {
        Self {
            layers: [seal(), cage(), sparks()].map(|mesh| meshes.add(mesh)),
            light: materials.add(StandardMaterial {
                base_color: Color::linear_rgba(2.6, 2.6, 2.6, 1.0),
                alpha_mode: AlphaMode::Add,
                unlit: true,
                cull_mode: None,
                ..default()
            }),
        }
    }
}

fn tint(colour: u32, alpha: f32) -> [f32; 4] {
    let [r, g, b, _] = rgb(colour);
    [r, g, b, alpha]
}

fn quad(patch: &mut Patch, points: [Vec3; 4], colours: [[f32; 4]; 4]) {
    let [a, b, c, d] = points;
    let [ca, cb, cc, cd] = colours;
    patch.tri_coloured(a, b, c, [ca, cb, cc]);
    patch.tri_coloured(a, c, d, [ca, cc, cd]);
}

fn wash(patch: &mut Patch, inner: (f32, f32), outer: (f32, f32), colour: u32) {
    let a = tint(colour, inner.1);
    let b = tint(colour, outer.1);
    for i in 0..SIDES {
        let u = radial(i, SIDES);
        let v = radial(i + 1, SIDES);
        let at = Vec3::Y * 0.058;
        quad(
            patch,
            [
                at + u * inner.0,
                at + u * outer.0,
                at + v * outer.0,
                at + v * inner.0,
            ],
            [a, b, b, a],
        );
    }
}

fn stroke(patch: &mut Patch, a: Vec3, b: Vec3, half: f32, paint: [f32; 4]) {
    let side = Vec3::Y.cross(b - a).normalize_or_zero() * half;
    quad(patch, [a - side, b - side, b + side, a + side], [paint; 4]);
}

fn seal() -> Mesh {
    let mut patch = Patch::default();
    for (inner, outer, colour) in [
        ((0.60, 0.), (0.945, 0.12), BLUE),
        ((0.945, 0.12), (1.025, 0.), BLUE),
        ((0.973, 0.), (0.982, 0.94), ICE),
        ((0.982, 0.94), (0.994, 0.), ICE),
        ((0.807, 0.), (0.815, 0.59), GOLD),
        ((0.815, 0.59), (0.826, 0.), GOLD),
        ((0.740, 0.), (0.746, 0.4), LAVENDER),
        ((0.746, 0.4), (0.754, 0.), LAVENDER),
    ] {
        wash(&mut patch, inner, outer, colour);
    }
    let up = Vec3::Y * 0.061;
    for i in 0..12 {
        let outward = radial(i, 12);
        let tangent = Vec3::Y.cross(outward);
        let at = up + outward * 0.894;
        let colour = tint(if i.is_multiple_of(3) { ICE } else { GOLD }, 0.70);
        let point = |x, y| at + outward * x + tangent * y;
        if i.is_multiple_of(3) {
            quad(
                &mut patch,
                [
                    point(0.046, 0.),
                    point(0., 0.026),
                    point(-0.046, 0.),
                    point(0., -0.026),
                ],
                [colour; 4],
            );
            stroke(
                &mut patch,
                point(0.062, 0.038),
                point(-0.054, 0.038),
                0.003,
                colour,
            );
            stroke(
                &mut patch,
                point(0.062, -0.038),
                point(-0.054, -0.038),
                0.003,
                colour,
            );
        } else {
            stroke(
                &mut patch,
                point(-0.038, -0.029),
                point(0.037, 0.021),
                0.004,
                colour,
            );
            stroke(
                &mut patch,
                point(0.025, -0.024),
                point(0.025, 0.044),
                0.004,
                colour,
            );
            stroke(
                &mut patch,
                point(-0.025, 0.005),
                point(-0.011, 0.046),
                0.004,
                colour,
            );
        }
        stroke(
            &mut patch,
            up + outward * 0.74,
            up + radial(i + 1, 12) * 0.74,
            0.0038,
            tint(ICE, 0.31),
        );
        stroke(
            &mut patch,
            point(0.044, 0.084),
            point(0.044, 0.118),
            0.003,
            tint(ICE, 0.38),
        );
    }
    patch.mesh()
}

const RIB: [(f32, f32, f32); 7] = [
    (0.064, 0.98, 0.52),
    (0.39, 0.99, 0.43),
    (0.90, 0.96, 0.27),
    (1.70, 0.86, 0.18),
    (2.42, 0.70, 0.30),
    (2.95, 0.45, 0.50),
    (HEIGHT, 0.20, 0.07),
];

fn cage() -> Mesh {
    let mut patch = Patch::default();
    let apron = tint(BLUE, 0.105);
    let clear = tint(BLUE, 0.);
    for i in 0..SIDES {
        let u = radial(i, SIDES) * 0.985;
        let v = radial(i + 1, SIDES) * 0.985;
        quad(
            &mut patch,
            [
                u + Vec3::Y * 0.064,
                v + Vec3::Y * 0.064,
                v + Vec3::Y * 0.57,
                u + Vec3::Y * 0.57,
            ],
            [apron, apron, clear, clear],
        );
    }
    for i in 0_u32..16 {
        for pair in RIB.windows(2) {
            let [(low, a, glow), (high, b, next)] = [pair[0], pair[1]];
            let twist = |height| {
                let angle = height * if i.is_multiple_of(2) { -0.135 } else { 0.135 };
                Quat::from_rotation_y(angle) * radial(i, 16)
            };
            let u = twist(low);
            let v = twist(high);
            let left = u + Vec3::Y * low;
            let right = v + Vec3::Y * high;
            let tangent = |at| Vec3::Y.cross(at) * 0.008;
            let colour = if i.is_multiple_of(2) { ICE } else { LAVENDER };
            let from = tint(colour, glow);
            let to = tint(colour, next);
            quad(
                &mut patch,
                [
                    left * Vec3::new(a, 1., a) - tangent(u),
                    left * Vec3::new(a, 1., a) + tangent(u),
                    right * Vec3::new(b, 1., b) + tangent(v),
                    right * Vec3::new(b, 1., b) - tangent(v),
                ],
                [from, from, to, to],
            );
        }
    }
    for (height, radius, width, colour, power) in [
        (0.34, 0.994, 0.013, ICE, 0.45),
        (1.69, 0.858, 0.014, BLUE, 0.21),
        (2.94, 0.455, 0.013, GOLD, 0.36),
        (3.20, 0.245, 0.018, ICE, 0.48),
    ] {
        for i in 0..SIDES {
            if (i / 4) % 4 == 2 {
                continue;
            }
            let u = radial(i, SIDES) * radius + Vec3::Y * height;
            let v = radial(i + 1, SIDES) * radius + Vec3::Y * height;
            let band = Vec3::Y * width;
            quad(
                &mut patch,
                [u - band, v - band, v + band, u + band],
                [tint(colour, power); 4],
            );
        }
    }
    patch.mesh()
}

fn sparks() -> Mesh {
    let mut patch = Patch::default();
    let mut scatter = Scatter(0x10ad_a3ed);
    for i in 0..96 {
        let height = scatter.range(0.16, 3.04);
        let at = radial(i, 96) * scatter.range(0.73, 1.04) * (1.0 - 0.06 * height * height)
            + Vec3::Y * height;
        let colour = scatter.pick(&[ICE, GOLD, LAVENDER]);
        let width = scatter.range(0.004, 0.012);
        let length = scatter.range(0.016, 0.066);
        let light = tint(colour, scatter.range(0.40, 0.89));
        let fade = tint(colour, 0.);
        for side in [Vec3::X, Vec3::Z] {
            let left = at - side * width;
            let right = at + side * width;
            patch.tri_coloured(left, right, at + Vec3::Y * length, [light, light, fade]);
            patch.tri_coloured(
                right,
                left,
                at - Vec3::Y * length * 0.52,
                [light, light, fade],
            );
        }
    }
    patch.mesh()
}

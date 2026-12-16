//! Small planting uses the same masks and light-to-dark strokes as the large
//! trees. Flower heads inherit the stem tip's motion before their petals flex.

use std::f32::consts::TAU;

use bevy::prelude::*;

use super::foliage::{GOLDEN_ANGLE, heading, pigment, spray};
use super::{Planting, Scatter, atlas::Print, radial};

fn blossom(plants: &mut Planting, at: Vec3, size: f32, petals: Vec3, bend: f32) {
    let throat = petals * 0.39;
    let pollen = pigment(0xff_b4_49);
    let uv = Print::Solid.uv(0.5, 0.5);
    let heart = plants.vertex(at + Vec3::Y * size * 0.44, Vec3::Y, pollen, bend, uv);
    for i in 0..5 {
        let span = (radial(i, 5) + Vec3::Y * 0.42) * size;
        plants.leaf(
            Print::Petal,
            at,
            span,
            size * 0.49,
            [throat, petals, petals * 1.33],
            [bend, bend + size * 0.06],
        );
        let rim = |index| at + (radial(index, 5) + Vec3::Y * 0.42) * size * 0.29;
        let a = plants.vertex(rim(i), Vec3::Y, pollen * 0.61, bend, uv);
        let b = plants.vertex(rim((i + 1) % 5), Vec3::Y, pollen * 0.85, bend, uv);
        plants.triangle(heart, a, b);
    }
}

pub(in crate::scene) fn shrub(plants: &mut Planting, at: Vec3, size: f32, seed: &mut Scatter) {
    plants.root_height = at.y;
    let shade = pigment(0x10_28_26);
    let mid = pigment(seed.pick(&[0x25_48_37, 0x31_55_41, 0x21_46_43]));
    let light = pigment(seed.pick(&[0x65_8d_4e, 0x68_8d_67, 0x95_a9_52]));
    let phase = seed.range(0.0, TAU);
    let print = seed.pick(&[Print::Oak, Print::Fern, Print::Ivy]);
    for j in 0..11 {
        let t = j as f32 * 0.1;
        let v = heading(phase + j as f32 * GOLDEN_ANGLE);
        let height = seed.range(0.24, 0.34) + 0.42 * t;
        let spread = seed.range(0.54, 0.71) - 0.38 * t;
        let span = (v * spread + Vec3::Y * height) * size;
        spray(
            plants,
            print,
            at,
            span,
            size * 0.235,
            [shade, mid, mid.lerp(light, t)],
            seed,
        );
    }
}

fn wildflower(plants: &mut Planting, at: Vec3, span: Vec3, radius: f32, tint: Vec3) {
    let flex = span.length() * 0.095;
    let tip = at + span;
    let green = pigment(0x68_83_39);
    plants.stem(at, tip, radius * 0.088, green, [0.0, flex]);
    let side = Vec3::Y.cross(span).normalize_or(Vec3::X);
    let leaf = (side + Vec3::Y * 0.67) * radius * 1.51;
    plants.leaf(
        Print::Ivy,
        at + span * 0.46,
        leaf,
        radius * 0.51,
        [green * 0.38, green * 0.68, green],
        [flex * 0.46, flex],
    );
    blossom(plants, tip, radius, tint, flex);
}

pub(in crate::scene) fn flowering_bush(
    plants: &mut Planting,
    at: Vec3,
    size: f32,
    seed: &mut Scatter,
) {
    shrub(plants, at, size, seed);
    let dye = pigment(seed.pick(&[0xd7_5b_48, 0xad_2a_4b, 0xfa_a5_3a, 0xff_d8_a2, 0xad_81_cb]));
    for j in 0..5 {
        let dir = heading(j as f32 * GOLDEN_ANGLE);
        let p = dir * seed.range(0.11, 0.42) + Vec3::Y * seed.range(0.49, 0.74);
        wildflower(plants, at, p * size, seed.range(0.064, 0.116) * size, dye);
    }
}

/// Three curved sheaves make a tuft from all sides in twelve triangles.
/// Neighbouring groups share a tint to break up stippling in the distance.
pub(in crate::scene) fn tuft(plants: &mut Planting, at: Vec3, size: f32, seed: &mut Scatter) {
    let shadow = pigment(0x17_2f_28);
    let meadow = (0.71 * at.x + 0.49 * at.z).sin() + 0.5 * (1.9 * at.z).cos();
    let tint = if meadow < -0.3 {
        pigment(seed.pick(&[0x59_73_3f, 0x49_6e_50]))
    } else {
        pigment(seed.pick(&[0x89_99_59, 0xab_a2_53]))
    };
    let phase = seed.range(0.0, TAU);
    let fern = seed.unit() < 0.12;
    for j in 0..3 {
        let v = heading(phase + j as f32 * GOLDEN_ANGLE);
        let length = if fern { 0.29 } else { seed.range(0.08, 0.18) };
        let span = v * length + Vec3::Y * seed.range(0.19, 0.36);
        let print = if fern { Print::Fern } else { Print::Grass };
        plants.leaf(
            print,
            at + v * (size * 0.037),
            span * size,
            size * seed.range(0.105, 0.166),
            [shadow, shadow.lerp(tint, 0.41), tint],
            [0.0, size * 0.072],
        );
    }
    if seed.unit() < 0.068 {
        let span = (heading(phase) * 0.06 + Vec3::Y * 0.37) * size;
        let dye = pigment(seed.pick(&[0xdb_b8_82, 0xdd_8a_45, 0xb9_86_b8]));
        wildflower(plants, at, span, 0.062 * size, dye);
    }
}

/// Sparse curtains of leaves trail over the stonework in the editor.
pub(super) fn ivy(plants: &mut Planting, top: Vec3, length: f32, seed: &mut Scatter) {
    let root = pigment(0x15_33_2b);
    let tip = pigment(seed.pick(&[0x6a_8c_55, 0x5d_88_6d, 0x9a_9f_53]));
    let mut p = top;
    for i in 0..(length / 0.067) as u32 {
        let q = p + Vec3::new(seed.range(-0.027, 0.027), -0.067, seed.range(-0.017, 0.017));
        let bend = i as f32 * 0.003;
        plants.stem(p, q, 0.005, pigment(0x53_51_32u32), [bend, bend + 0.003]);
        let sign = if i % 2 == 0 { 1.0 } else { -1.0 };
        let span = Vec3::new(sign * seed.range(0.05, 0.12), -0.11, seed.range(0.03, 0.12));
        plants.leaf(
            Print::Ivy,
            p,
            span,
            0.058,
            [root, root.lerp(tip, 0.53), tip * seed.range(0.44, 1.24)],
            [bend, bend + 0.03],
        );
        p = q;
    }
}

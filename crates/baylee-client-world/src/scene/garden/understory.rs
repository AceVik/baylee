//! Small planting uses the same light-to-dark strokes as the large trees.
//! Flower heads and stems share the opaque patch of the leaves beneath.

use std::f32::consts::TAU;

use bevy::prelude::*;

use super::foliage::{GOLDEN_ANGLE, heading, leaf, pigment, spray};
use super::{Patch, Scatter, radial};

fn blossom(patch: &mut Patch, at: Vec3, size: f32, petals: Vec3) {
    let throat = petals * 0.39;
    for i in 0..5 {
        let span = (radial(i, 5) + Vec3::Y * 0.42) * size;
        leaf(patch, at, span, size * 0.41, throat, petals);
        let centre = at + Vec3::Y * size * 0.49;
        patch.tri(
            centre,
            at + span * 0.29,
            at + (radial((i + 1) % 5, 5) + Vec3::Y * 0.42) * size * 0.29,
            0xff_b4_49,
        );
    }
}

pub(in crate::scene) fn shrub(patch: &mut Patch, at: Vec3, size: f32, seed: &mut Scatter) {
    let shade = pigment(0x10_28_26);
    let mid = pigment(seed.pick(&[0x25_48_37, 0x31_55_41, 0x21_46_43]));
    let light = pigment(seed.pick(&[0x65_8d_4e, 0x68_8d_67, 0x95_a9_52]));
    let phase = seed.range(0.0, TAU);
    for j in 0..11 {
        let t = j as f32 * 0.1;
        let v = heading(phase + j as f32 * GOLDEN_ANGLE);
        let height = seed.range(0.24, 0.34) + 0.42 * t;
        let spread = seed.range(0.54, 0.71) - 0.38 * t;
        let span = (v * spread + Vec3::Y * height) * size;
        spray(
            patch,
            at,
            span,
            size * 0.28,
            [shade, mid, mid.lerp(light, t)],
            seed,
        );
    }
}

pub(in crate::scene) fn flowering_bush(patch: &mut Patch, at: Vec3, size: f32, seed: &mut Scatter) {
    shrub(patch, at, size, seed);
    let dye = pigment(seed.pick(&[0xd7_5b_48, 0xad_2a_4b, 0xfa_a5_3a, 0xff_d8_a2, 0xad_81_cb]));
    for j in 0..5 {
        let dir = heading(j as f32 * GOLDEN_ANGLE);
        let p = dir * seed.range(0.11, 0.42) + Vec3::Y * seed.range(0.49, 0.74);
        let tip = at + p * size;
        patch.stem(at, tip, 0.009 * size, 0.006 * size, 3, 0x54_6e_3d);
        blossom(patch, tip, seed.range(0.065, 0.114) * size, dye);
    }
}

/// A dozen triangles for a tuft. Only a few carry a flower above the tips.
pub(in crate::scene) fn tuft(patch: &mut Patch, at: Vec3, size: f32, seed: &mut Scatter) {
    let shadow = pigment(0x1b_35_26);
    let tint = pigment(seed.pick(&[0x6a_88_52, 0x59_73_3f, 0x97_98_4e, 0x49_6e_50]));
    let phase = seed.range(0.0, TAU);
    for j in 0..6 {
        let v = heading(phase + j as f32 * GOLDEN_ANGLE);
        let span = v * seed.range(0.05, 0.21) + Vec3::Y * seed.range(0.11, 0.31);
        leaf(
            patch,
            at,
            span * size,
            seed.range(0.018, 0.04) * size,
            shadow,
            tint,
        );
    }
    if seed.unit() < 0.068 {
        let tip = at + (heading(phase) * 0.06 + Vec3::Y * 0.31) * size;
        patch.stem(at, tip, 0.008 * size, 0.004 * size, 3, 0x56_72_34);
        let tint = pigment(seed.pick(&[0xdb_b8_82, 0xdd_8a_45, 0xb9_86_b8]));
        blossom(patch, tip, 0.063 * size, tint);
    }
}

/// Sparse curtains of leaves creep down from the arch in the editor.
pub(super) fn ivy(patch: &mut Patch, top: Vec3, length: f32, seed: &mut Scatter) {
    let root = pigment(0x15_33_2b);
    let tip = pigment(seed.pick(&[0x6a_8c_55, 0x5d_88_6d, 0x9a_9f_53]));
    let mut p = top;
    for i in 0..(length / 0.067) as u32 {
        let q = p + Vec3::new(seed.range(-0.027, 0.027), -0.067, seed.range(-0.017, 0.017));
        patch.stem(p, q, 0.005, 0.005, 4, 0x53_51_32u32);
        let sign = if i % 2 == 0 { 1.0 } else { -1.0 };
        let span = Vec3::new(sign * seed.range(0.05, 0.12), -0.11, seed.range(0.03, 0.12));
        leaf(patch, p, span, 0.046, root, tip * seed.range(0.44, 1.24));
        p = q;
    }
}

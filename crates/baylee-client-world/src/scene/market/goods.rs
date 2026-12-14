//! Dark oak counters, worn brass hardware and the merchants' wares.

use bevy::prelude::*;

use super::{BRASS, BRONZE, GOLD, INK, Patch, Scatter, TIMBER, turned};

fn flask(patch: &mut Patch, at: Vec3, color: u32) {
    turned(
        patch,
        at,
        9,
        &[
            (0.0, 0.05, INK),
            (0.031, 0.061, color),
            (0.13, 0.061, color),
            (0.18, 0.024, BRONZE),
            (0.21, 0.024, GOLD),
            (0.23, 0.033, TIMBER),
            (0.25, 0.026, BRASS),
            (0.25, 0.0, BRASS),
        ],
    );
    let accent = at + Vec3::new(0.014, 0.09, 0.053);
    patch.stem(
        accent,
        accent + 0.041 * Vec3::Y,
        0.005,
        0.009,
        4,
        0x9c_d8_d0,
    );
}

fn fruit(patch: &mut Patch, at: Vec3, dye: u32) {
    turned(
        patch,
        at,
        9,
        &[
            (0.0, 0.026, dye),
            (0.042, 0.064, dye),
            (0.083, 0.067, dye),
            (0.116, 0.042, dye),
            (0.106, 0.0, TIMBER),
        ],
    );
    let stem = at + Vec3::Y * 0.107;
    patch.stem(
        stem,
        stem + Vec3::new(0.01, 0.041, 0.0),
        0.005,
        0.003,
        4,
        TIMBER,
    );
    patch.quad(
        stem,
        stem + Vec3::new(0.041, 0.039, 0.027),
        stem + Vec3::new(0.069, 0.036, 0.007),
        stem + Vec3::new(0.035, 0.03, -0.02),
        0x6b_8c_42,
    );
}

fn barrel(patch: &mut Patch, at: Vec3) {
    turned(
        patch,
        at,
        18,
        &[
            (0.0, 0.253, TIMBER),
            (0.078, 0.268, INK),
            (0.14, 0.279, BRONZE),
            (0.403, 0.301, TIMBER),
            (0.687, 0.277, INK),
            (0.741, 0.27, TIMBER),
            (0.78, 0.266, BRASS),
            (0.78, 0.243, TIMBER),
            (0.757, 0.243, BRONZE),
            (0.757, 0.0, BRONZE),
        ],
    );
    for i in -3..=3 {
        let x = i as f32 * 0.067;
        let z = (0.242_f32.powi(2) - x * x).sqrt();
        patch.block(
            at + Vec3::new(x, 0.759, 0.0),
            Vec3::new(0.006, 0.003, z * 2.0),
            TIMBER,
        );
    }
}

fn tray(patch: &mut Patch, at: Vec3) {
    patch.block(at, Vec3::new(0.633, 0.046, 0.529), TIMBER);
    for side in [-1.0, 1.0] {
        let end = at + Vec3::new(0.0, 0.046, side * 0.256);
        patch.block(end, Vec3::new(0.636, 0.09, 0.023), 0x8c_58_36);
        let rim = at + Vec3::new(0.307 * side, 0.046, 0.0);
        patch.block(rim, Vec3::new(0.026, 0.09, 0.49), BRONZE);
        for x in [-0.28, 0.28] {
            patch.bud(
                end + Vec3::new(x, 0.016, 0.013 * side),
                Vec3::splat(0.014),
                BRASS,
            );
        }
    }
}

pub(super) fn counter(patch: &mut Patch, seed: &mut Scatter, east: bool) {
    patch.block(
        Vec3::new(0.0, 0.39, 0.48),
        Vec3::new(2.78, 0.77, 0.65),
        0x2d_1d_20,
    );
    for j in 0..15 {
        let plank = Vec3::new(0.181 * (j as f32 - 7.0), 0.41, 0.819);
        let hue = seed.pick(&[0x5d_39_2a, 0x6b_42_2d, 0x4e_2c_21]);
        patch.block(plank, Vec3::new(0.175, 0.76, 0.04), hue);
    }
    for y in [0.09, 0.68] {
        patch.block(
            Vec3::new(0.0, y, 0.839),
            Vec3::new(2.8, 0.087, 0.063),
            BRONZE,
        );
        for j in -3..=3 {
            patch.bud(
                Vec3::new(j as f32 * 0.44, y, 0.872),
                Vec3::splat(0.017),
                BRASS,
            );
        }
    }
    for j in 0..4 {
        let centre = Vec3::new(0.0, 0.81, 0.215 + 0.188 * j as f32);
        patch.block(
            centre,
            Vec3::new(2.93, 0.075, 0.184),
            seed.pick(&[TIMBER, BRONZE]),
        );
    }
    for i in 0..4 {
        let at = Vec3::new(i as f32 * 0.69 - 1.035, 0.871, 0.57);
        tray(patch, at);
        let color = if east {
            [0x38_58_ac, 0x92_49_a4, 0xee_8c_39, 0x2d_c8_b1][i]
        } else {
            [0xb5_21_31, 0xeb_a5_35, 0xca_56_1d, 0x80_99_37][i]
        };
        for j in 0..12 {
            let x = (j % 4) as f32 * 0.145 - 0.2175 + seed.range(-0.005, 0.005);
            let z = (j / 4) as f32 * 0.151 - 0.151 + seed.range(-0.011, 0.011);
            let base = at + Vec3::new(x, 0.023, z);
            if east {
                flask(patch, base, color);
            } else {
                fruit(patch, base, color);
            }
        }
        if !east {
            for j in 0..3 {
                fruit(
                    patch,
                    at + Vec3::new(j as f32 * 0.145 - 0.145, 0.103, 0.072),
                    color,
                );
            }
        }
    }
    barrel(patch, Vec3::new(-1.09, 0.0, -0.49));
    barrel(patch, Vec3::new(1.09, 0.0, -0.49));
}

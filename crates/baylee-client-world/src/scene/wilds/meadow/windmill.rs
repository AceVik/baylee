//! A stone foot, limewashed tapered tower, cedar shakes and four flax sails.
//! Build the rotor about its axle, independently of the mill's world yaw.

use super::super::{GOLD, IRON, Mechanism, OAK, Patch, Scatter, TIMBER, radial};
use bevy::prelude::*;

pub(in crate::scene::wilds) fn windmill(rng: &mut Scatter) -> Mechanism {
    let mut tower = Patch::default();
    let up = Vec3::Y;
    tower.stem(-0.02 * up, 3.99 * up, 1.67, 1.05, 24, 0xf3_ce_98);
    for (y, radius, height, paint) in [
        (0., 1.82, 0.21, 0x71_62_51),
        (0.21, 1.71, 0.52, 0xbb_96_73),
        (0.73, 1.68, 0.11, TIMBER),
        (1.91, 1.49, 0.15, TIMBER),
        (2.12, 1.42, 0.06, OAK),
        (3.38, 1.24, 0.14, TIMBER),
        (3.86, 1.29, 0.12, OAK),
        (3.98, 1.43, 0.12, TIMBER),
    ] {
        tower.column(up * y, height, radius, 24, paint);
    }
    for i in 0..12 {
        let v = radial(i, 12);
        let right = radial(i + 1, 12);
        let lower = v * 1.57 + up * 0.79;
        let upper = v * 1.06 + up * 3.91;
        tower.stem(lower, upper, 0.077, 0.057, 6, TIMBER);
        if i % 2 == 0 {
            tower.stem(
                v * 1.4 + up * 1.96,
                right * 1.16 + up * 3.38,
                0.046,
                0.04,
                5,
                OAK,
            );
        } else {
            let at = (v + right).normalize() * 1.34 + up * 2.73;
            let x = (right - v).normalize() * 0.18;
            let y = up * 0.32;
            tower.quad(at - x - y, at + x - y, at + x + y, at - x + y, 0x54_97_91);
            for f in [-1., 0., 1.] {
                tower.stem(at + x * f - y, at + x * f + y, 0.023, 0.023, 4, TIMBER);
                tower.stem(at + y * f - x, at + y * f + x, 0.026, 0.026, 4, OAK);
            }
        }
    }
    // A broad lintel over a recessed plank door.
    for i in -3..=3 {
        let h = 1.75 - (i * i) as f32 * 0.023;
        let colour = rng.pick(&[0x1d_56_58, 0x1e_62_61, 0x23_78_6f]);
        tower.block(
            Vec3::new(i as f32 * 0.14, h * 0.5, 1.71),
            Vec3::new(0.134, h, 0.073),
            colour,
        );
    }
    for y in [0.42, 1.35] {
        tower.block(Vec3::new(0., y, 1.75), Vec3::new(0.99, 0.072, 0.04), IRON);
    }
    tower.block(
        Vec3::new(0., 1.89, 1.64),
        Vec3::new(1.33, 0.16, 0.54),
        TIMBER,
    );
    tower.bud(Vec3::new(0.34, 0.94, 1.79), Vec3::splat(0.07), GOLD);
    roof(&mut tower, rng);
    let hub = Vec3::new(0., 3.46, 2.06);
    tower.stem(hub - Vec3::Z, hub, 0.18, 0.15, 12, IRON);
    Mechanism {
        tower,
        rotor: sails(),
        hub,
        height: 6.29,
        speed: -0.57,
        radius: 2.3,
    }
}

fn roof(tower: &mut Patch, rng: &mut Scatter) {
    for layer in 0..6 {
        let t = layer as f32 / 6.;
        let base = Vec3::Y * (4.08 + 0.27 * layer as f32);
        let radius = 1.58 - t * 1.41;
        let start = layer % 2;
        for i in 0..24 {
            let left = radial(2 * i + start, 48);
            let right = radial(2 * i + 2 + start, 48);
            let shade = rng.pick(&[0xac_3c_22, 0x9b_35_25, 0xcc_52_21, 0xa2_42_2d]);
            let rise = Vec3::Y * 0.32;
            let rim = radius - 0.37;
            tower.quad(
                base + left * radius,
                base + right * radius,
                base + right * rim + rise,
                base + left * rim + rise,
                shade,
            );
        }
        tower.column(base, 0.062, radius - 0.016, 24, 0x73_30_21);
    }
    let crest = Vec3::Y * 5.61;
    tower.stem(crest, crest + Vec3::Y * 0.26, 0.34, 0.06, 16, GOLD);
    tower.column(crest, 0.54, 0.046, 8, IRON);
    tower.bud(crest + Vec3::Y * 0.53, Vec3::splat(0.12), GOLD);
}

fn sails() -> Patch {
    let mut rotor = Patch::default();
    for i in 0..4 {
        let dir = radial(i, 4).xzy();
        let side = Vec3::Z.cross(dir);
        rotor.stem(Vec3::ZERO, dir * 2.75, 0.085, 0.042, 6, TIMBER);
        let corner = |j: u32| {
            let t = j as f32 / 8.;
            let hem = dir * (0.87 + t * 1.75);
            let tip = hem + side * (0.37 + t * 0.26) + Vec3::Z * (0.092 - 0.1 * t * t);
            (hem, tip)
        };
        for j in 0..8 {
            let (start, end) = corner(j);
            let (next, outer) = corner(j + 1);
            let tint = match j {
                1 | 6 => 0xc6_48_29,
                0 | 7 => 0xed_b7_52,
                _ => 0xff_eb_c4,
            };
            rotor.quad(start, next, outer, end, tint);
            rotor.stem(start, end, 0.014, 0.014, 4, OAK);
            rotor.stem(end, outer, 0.027, 0.027, 4, TIMBER);
        }
        let (start, end) = corner(8);
        rotor.stem(start, end, 0.031, 0.031, 4, TIMBER);
    }
    rotor.stem(Vec3::NEG_Z * 0.13, Vec3::Z * 0.1, 0.23, 0.23, 16, IRON);
    rotor.bud(Vec3::Z * 0.12, Vec3::splat(0.15), GOLD);
    rotor
}

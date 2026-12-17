//! A timber headframe above the seam. The winding drum, roofed platforms
//! and the ore wagon share the fade of the supports.

use super::super::{GOLD, IRON, Mechanism, OAK, Patch, Scatter, TIMBER, radial};
use bevy::prelude::*;

pub(in crate::scene::wilds) fn winding_house(rng: &mut Scatter) -> Mechanism {
    let mut tower = Patch::default();
    for x in [-1., 1.] {
        let v = Vec3::X * x;
        let z = Vec3::Z;
        for side in [-1., 1.] {
            let foot = v * 1.33 + side * z * 1.16;
            let peak = v * 0.81 + side * z * 0.57 + Vec3::Y * 4.93;
            tower.column(foot, 0.48, 0.38, 6, 0x67_4a_40);
            tower.column(foot + Vec3::Y * 0.44, 0.15, 0.29, 6, IRON);
            tower.stem(foot, peak, 0.182, 0.126, 6, TIMBER);
            tower.stem(foot, peak - z * side * 1.14, 0.099, 0.099, 5, OAK);
            for j in 1..4 {
                let t = j as f32 * 0.25;
                let p = foot.lerp(peak, t);
                tower.column(p, 0.13, 0.194, 6, IRON);
                tower.column(p, 0.044, 0.201, 6, GOLD);
            }
        }
        tower.stem(
            v * 1.42 + Vec3::Y * 0.42 - z,
            -v * 0.88 + Vec3::Y * 4.17 - z * 0.63,
            0.104,
            0.084,
            5,
            OAK,
        );
        let edge = Vec3::Y * 4.83 + v * 1.67;
        let cap = Vec3::Y * 5.67;
        for j in 0..15 {
            let along = z * (j as f32 - 7.) * 0.158;
            let w = z * 0.077;
            let color = rng.pick(&[0x4c_65_69, 0x50_81_79, 0x67_93_87, 0x7d_53_3b]);
            tower.quad(
                cap + along - w,
                edge + along - w,
                edge + along + w,
                cap + along + w,
                color,
            );
        }
        tower.stem(cap + z * 1.19, edge + z * 1.19, 0.103, 0.103, 6, TIMBER);
        tower.stem(edge - z * 1.2, edge + z * 1.2, 0.1, 0.1, 6, OAK);
    }
    let deck = Vec3::Y * 2.43;
    for z in -5..=5 {
        let dye = rng.pick(&[OAK, TIMBER, 0x83_4d_30]);
        tower.block(
            deck + Vec3::Z * (z as f32 * 0.23),
            Vec3::new(3.21, 0.14, 0.222),
            dye,
        );
    }
    tower.block(deck + Vec3::Z * 1.24, Vec3::new(3.36, 0.18, 0.17), IRON);
    tower.block(deck + Vec3::Z * 1.34, Vec3::new(3.12, 0.042, 0.048), GOLD);
    tower.block(Vec3::new(0., 4.71, 0.), Vec3::new(2.94, 0.31, 1.89), TIMBER);
    tower.block(Vec3::new(0., 3.64, 0.74), Vec3::new(2.27, 0.2, 0.22), IRON);
    let hub = Vec3::new(0., 3.64, 1.32);
    tower.stem(hub - Vec3::Z * 1.98, hub, 0.12, 0.12, 12, IRON);
    for x in [-1.17, 1.17] {
        tower.column(Vec3::new(x, 0., 0.69), 4.71, 0.032, 5, IRON);
    }
    wagon(&mut tower, rng);
    Mechanism {
        tower,
        rotor: drum(),
        hub,
        height: 5.69,
        speed: 0.45,
        radius: 2.4,
    }
}

fn wagon(tower: &mut Patch, rng: &mut Scatter) {
    for x in [-0.38, 0.38] {
        tower.block(
            Vec3::new(x, 0.086, 0.18),
            Vec3::new(0.096, 0.13, 4.08),
            IRON,
        );
        for z in [0.61, 1.38] {
            let axle = Vec3::new(x, 0.33, z);
            tower.stem(
                axle - Vec3::X * 0.07,
                axle + Vec3::X * 0.07,
                0.206,
                0.206,
                9,
                OAK,
            );
        }
    }
    for i in 0..8 {
        tower.block(
            Vec3::new(0., 0.042, i as f32 * 0.51 - 1.66),
            Vec3::new(1.25, 0.089, 0.17),
            TIMBER,
        );
    }
    tower.block(
        Vec3::new(0., 0.75, 1.),
        Vec3::new(1.04, 0.54, 1.32),
        0x48_6a_67,
    );
    for y in [0.53, 0.94] {
        tower.block(Vec3::new(0., y, 1.), Vec3::new(1.08, 0.085, 1.38), IRON);
    }
    for _ in 0..35 {
        let p = Vec3::new(rng.range(-0.43, 0.43), 1.06, rng.range(0.52, 1.5));
        tower.bud(
            p,
            Vec3::splat(rng.range(0.091, 0.184)),
            rng.pick(&[0x4d_36_34, 0xed_8a_29, 0x53_8b_7d]),
        );
    }
}

fn drum() -> Patch {
    let mut rotor = Patch::default();
    rotor.stem(Vec3::NEG_Z * 0.12, Vec3::Z * 0.17, 0.23, 0.23, 12, GOLD);
    rotor.stem(Vec3::Z * 0.16, Vec3::Z * 0.25, 0.16, 0.16, 6, IRON);
    for j in 0..24 {
        let v = radial(j, 24).xzy();
        let w = radial(j + 1, 24).xzy();
        rotor.stem(v, w, 0.091, 0.091, 6, IRON);
        rotor.stem(v * 0.87, w * 0.87, 0.045, 0.045, 5, GOLD);
        if j % 3 == 0 {
            rotor.stem(Vec3::ZERO, v, 0.079, 0.055, 5, OAK);
            rotor.bud(v + Vec3::Z * 0.072, Vec3::splat(0.062), GOLD);
        }
    }
    rotor
}

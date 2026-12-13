//! Stitched market awnings, cargo and the hand-painted produce shelves.

use bevy::prelude::*;

use super::{BRONZE, GOLD, INK, IVORY, OAK, Painter, Patch, Scatter, TEAL, radial};

fn canopy(p: &mut Patch, colour: u32) {
    // Drop panels at the eaves alternate with the bands of the pitched fabric.
    let slope = |i: u32, z: f32, h: f32| Vec3::new(i as f32 * 0.38 - 1.52, h, z);
    for j in 0..8 {
        let c = if j % 2 == 0 { colour } else { IVORY };
        for s in [-1.0, 1.0] {
            let a = slope(j, 1.05 * s, 2.03);
            let b = slope(j + 1, 1.05 * s, 2.03);
            p.quad(a, b, slope(j + 1, 0.0, 2.57), slope(j, 0.0, 2.57), c);
            p.quad(a, b, b - Vec3::Y * 0.18, a - Vec3::Y * 0.18, c);
            p.tri(
                a - Vec3::Y * 0.18,
                b - Vec3::Y * 0.18,
                a.midpoint(b) - Vec3::Y * 0.31,
                c,
            );
            p.stem(a, b, 0.018, 0.018, 4, GOLD);
        }
    }
    for x in [-1.47, 1.47] {
        let ridge = Vec3::new(x, 2.57, 0.0);
        for z in [-0.88, 0.88] {
            let post = Vec3::new(x, 0.0, z);
            p.column(post, 2.09, 0.065, 6, BRONZE);
            p.stem(post + Vec3::Y * 2.05, ridge, 0.077, 0.077, 6, OAK);
            p.bud(post + Vec3::Y * 2.17, Vec3::splat(0.109), GOLD);
        }
        p.bud(ridge, Vec3::new(0.14, 0.22, 0.14), GOLD);
    }
    p.block(Vec3::Y * 2.56, Vec3::new(3.1, 0.09, 0.1), BRONZE);
}

fn crates(p: &mut Patch, seed: &mut Scatter, eastern: bool) {
    p.block(Vec3::new(0.0, 0.42, 0.52), Vec3::new(2.85, 0.84, 0.68), OAK);
    p.block(
        Vec3::new(0.0, 0.81, 0.52),
        Vec3::new(2.96, 0.08, 0.71),
        BRONZE,
    );
    for i in 0..4 {
        let x = i as f32 * 0.69 - 1.035;
        let crate_foot = Vec3::new(x, 0.85, 0.57);
        p.block(
            crate_foot - Vec3::Y * 0.58 + Vec3::Z * 0.3,
            Vec3::new(0.6, 0.52, 0.06),
            0x75_42_29,
        );
        for j in 0..3 {
            p.block(
                crate_foot + Vec3::new(0.0, -0.5 + j as f32 * 0.17, 0.33),
                Vec3::new(0.63, 0.13, 0.06),
                0xb3_79_4d,
            );
        }
        p.block(crate_foot, Vec3::new(0.64, 0.113, 0.54), 0xc9_8d_55);
        let dye = if eastern {
            [0x61_84_e6, 0xb7_81_e8, 0xfe_bf_65, 0x4a_ca_c4][i]
        } else {
            [0xba_26_3c, 0xff_c6_4a, 0xf2_77_2a, 0x9d_cb_48][i]
        };
        for j in 0..4 {
            for k in 0..3 {
                let v = crate_foot
                    + Vec3::new(
                        j as f32 * 0.142 - 0.218,
                        seed.range(0.1, 0.18),
                        k as f32 * 0.14 - 0.145,
                    );
                if eastern {
                    // Crystal bottles packed in their wooden tray.
                    p.bud(v, Vec3::new(0.067, 0.118, 0.067), dye);
                    p.column(v + Vec3::Y * 0.084, 0.073, 0.032, 5, GOLD);
                } else {
                    p.bud(v, Vec3::splat(0.088), dye);
                }
            }
        }
    }
    let barrel = Vec3::new(-1.09, 0.0, -0.49);
    p.column(barrel, 0.88, 0.29, 10, OAK);
    for h in [0.08, 0.7, 0.82] {
        p.column(barrel + Vec3::Y * h, 0.066, 0.30, 10, INK);
    }
}

pub(super) fn stalls(draw: &mut Painter, rng: &mut Scatter) {
    for x in [-4.0, 4.0] {
        let mut stall = Patch::default();
        let dye = if x < 0.0 { 0xc9_4b_53 } else { TEAL };
        canopy(&mut stall, dye);
        crates(&mut stall, rng, x > 0.0);
        let mesh = draw.meshes.add(stall.mesh());
        draw.building(mesh, Transform::from_xyz(x, 0.0, -7.2), 1.75, 2.53);
    }
}

/// Strings sag in arcs between pairs of anchors. Keep the centre clear so
/// flags don't cross the hero or the names behind them in the default view.
pub(super) fn bunting(p: &mut Patch, start: Vec3, end: Vec3) {
    let n = 12;
    let at = |i: u32| {
        let t = i as f32 / n as f32;
        start.lerp(end, t) - Vec3::Y * (t * (1.0 - t) * 2.4)
    };
    for i in 0..n {
        let l = at(i);
        let r = at(i + 1);
        p.stem(l, r, 0.012, 0.012, 3, 0x6d_48_2f);
        let foot = l.midpoint(r) - Vec3::Y * 0.39 + 0.08 * radial(i, 5);
        let hue = [TEAL, IVORY, 0xe5_75_50, GOLD][i as usize % 4];
        p.tri(l.lerp(r, 0.1), foot, r.lerp(l, 0.1), hue);
    }
}

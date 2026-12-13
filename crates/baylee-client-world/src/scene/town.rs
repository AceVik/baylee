//! Sonnenhain. The shops open onto an inlaid stone plaza; the north road
//! crosses a canal under the crystal gate.

use std::f32::consts::FRAC_PI_2;

use bevy::prelude::*;

use super::{
    BRONZE, Drift, GOLD, INK, IVORY, Landmark, Painter, Patch, Scatter, TEAL, garden, market,
    radial,
};

const HOUSES: [(f32, f32); 6] = [
    (-9.0, -4.0),
    (9.0, -4.0),
    (-9.0, 6.0),
    (9.0, 6.0),
    (-9.0, -18.0),
    (9.0, -18.0),
];

fn compass(p: &mut Patch) {
    // Concentric rings inlaid in the pavers, with split-colour enamel petals.
    let origin = Vec3::Y * 0.006;
    for (inner, outer, paint) in [
        (1.56, 1.77, INK),
        (1.77, 1.83, GOLD),
        (1.83, 2.04, 0x4e_9e_9c),
        (2.04, 2.285, IVORY),
        (2.285, 2.36, TEAL),
        (3.04, 3.09, GOLD),
        (3.09, 3.13, BRONZE),
        (5.16, 5.29, BRONZE),
        (5.29, 5.36, IVORY),
    ] {
        p.band(origin, inner, outer, 96, paint);
    }
    for i in 0..24 {
        let v = radial(i, 24);
        let side = v.cross(Vec3::Y);
        let tip = origin + v * if i % 3 == 0 { 3.04 } else { 2.74 };
        let base = origin + v * 2.36;
        let heart = origin + v * 2.49;
        p.tri(base, tip, heart + side * 0.15, TEAL);
        p.tri(tip, base, heart - side * 0.15, 0x68_b4_b1);
        let marker = origin * 1.5 + radial(2 * i + 1, 48) * 2.18;
        p.band(marker, 0.0, 0.05, 6, GOLD);
    }
    for i in 0..96 {
        let a = radial(i, 96);
        let b = radial((i + 1) % 96, 96);
        let shade = if i % 2 == 0 { 0x40_82_80 } else { 0x54_98_96 };
        p.quad(
            origin + a * 4.93,
            origin + a * 5.16,
            origin + b * 5.16,
            origin + b * 4.93,
            shade,
        );
        let mid = origin * 1.5 + (a + b) * 2.522;
        p.band(mid, 0.0, 0.055, 4, IVORY);
    }
}

fn roads(draw: &mut Painter, rng: &mut Scatter) {
    let mut tile = Patch::default();
    let mut garden = Patch::default();
    let mut decor = Patch::default();
    // Southern plaza, northern gate court, connecting bridge and side streets.
    for sign in [-1.0, 1.0] {
        let start = if sign < 0.0 { -13.0 } else { -9.0 };
        let centre = start + sign * 36.0;
        garden.floor(
            Vec3::new(0.0, -0.035, centre),
            Vec2::new(130.0, 72.0),
            0x76_ad_67,
        );
        for x in [-17.2, 17.2] {
            tile.floor(
                Vec3::new(x, -0.012, centre),
                Vec2::new(3.2, 72.0),
                0xe7_ee_e6,
            );
        }
    }
    // A continuous light stone square, bordered by bands of planted earth.
    for (z, length) in [(0.8, 19.6), (-18.8, 11.6)] {
        tile.floor(Vec3::new(0.0, 0.0, z), Vec2::new(12.88, length), 0xe9_f7_fe);
        for x in [-5.71, 5.71] {
            decor.floor(Vec3::new(x, 0.005, z), Vec2::new(0.09, length), 0x8c_81_72);
        }
    }
    tile.floor(Vec3::new(0.0, 0.0, -11.0), Vec2::new(5.3, 4.0), 0xf0_fa_ff);
    tile.floor(Vec3::new(0.0, 0.0, 21.3), Vec2::new(5.6, 21.4), 0xe7_f5_ff);
    for side in [-1.0, 1.0] {
        for z in [0.98, 9.79, -8.13, -14.1, -22.74] {
            tile.floor(
                Vec3::new(side * 17.9, -0.006, z),
                Vec2::new(23.0, 2.35),
                0xe1_e7_eb,
            );
        }
    }
    for _ in 0..500 {
        let x = rng.range(-6.3, 6.3);
        let z = rng.range(-8.6, 10.1);
        if x.abs() > 5.2 || ((z - 6.0).abs() < 2.3 && x.abs() > 3.6) {
            let at = Vec3::new(x, 0.014, z);
            decor.band(
                at,
                0.0,
                rng.range(0.018, 0.058),
                5,
                rng.pick(&[0x99_89_4a, 0xba_9d_59, 0xe3_99_87, IVORY]),
            );
        }
    }
    compass(&mut decor);
    draw.detail(garden, Vec3::ZERO);
    draw.detail(decor, Vec3::ZERO);
    draw.paving(tile);
}

fn water(draw: &mut Painter, rng: &mut Scatter) {
    let mut canal = Patch::default();
    let mut waves = Patch::default();
    let mut spray = Patch::default();
    for x in [-1.0, 1.0] {
        for (z, sign) in [(-9.0, 1.0), (-13.0, -1.0)] {
            let post = Vec3::new(x * 2.63, 0.0, z);
            draw.landmark(Landmark::Lamp, post + Vec3::Y * 0.04, 0.0);
            let wall = Vec3::new(x * 33.65, -0.77, z + sign * 0.09);
            canal.block(wall, Vec3::new(62.0, 1.89, 0.32), 0x84_77_66);
            canal.block(wall + Vec3::Y * 0.98, Vec3::new(62.0, 0.18, 0.45), IVORY);
            for j in 0..24 {
                let base = wall + Vec3::new(x * (j as f32 * 1.95 - 30.85), 1.28, 0.0);
                canal.column(base - Vec3::Y * 0.42, 0.71, 0.135, 8, BRONZE);
                canal.bud(base + Vec3::Y * 0.31, Vec3::splat(0.148), GOLD);
                canal.block(base + Vec3::X * x * 0.98, Vec3::new(1.95, 0.11, 0.1), TEAL);
            }
        }
        let edge = Vec3::new(x * 2.65, 0.0, -11.0);
        canal.block(edge - Vec3::Y * 0.59, Vec3::new(0.38, 1.6, 4.5), 0xca_ab_7e);
        canal.block(edge + Vec3::Y * 0.21, Vec3::new(0.45, 0.12, 4.5), IVORY);
        for y in [0.43, 0.77] {
            canal.block(edge + Vec3::Y * y, Vec3::new(0.084, 0.084, 4.0), TEAL);
        }
        for i in 0..7 {
            let at = edge + Vec3::Z * (i as f32 - 3.0) * 0.58;
            canal.column(at, 0.81, 0.054, 6, TEAL);
            canal.bud(at + Vec3::Y * 0.82, Vec3::splat(0.086), GOLD);
        }
    }
    for j in 0..13 {
        let z = -13.0 + (j as f32 + 0.5) * 4.0 / 13.0;
        let hue = [0x36_79_7b, 0x35_9a_9c, 0x4c_b4_b1, 0x53_c2_b1][j.min(12 - j).min(3)];
        canal.floor(Vec3::new(0.0, -0.67, z), Vec2::new(130.0, 0.311), hue);
    }
    for _ in 0..380 {
        let at = Vec3::new(rng.range(-34.0, 34.0), -0.66, rng.range(-12.95, -9.05));
        let r = Vec2::new(rng.range(0.08, 0.81), rng.range(0.014, 0.065));
        waves.floor(at, r, rng.pick(&[0x8c_de_cf, 0x33_9d_9c, 0xce_ff_f0]));
    }

    for i in 0..8 {
        for _ in 0..7 {
            let drop = radial(i, 8) * rng.range(1.05, 1.29)
                + Vec3::Y * rng.range(0.45, 0.58)
                + Vec3::X * rng.range(-0.09, 0.09);
            spray.bud(drop, Vec3::splat(rng.range(0.008, 0.027)), 0xca_ff_fc);
        }
    }
    draw.detail(canal, Vec3::ZERO);
    draw.sparkle(
        waves,
        Drift {
            speed: 0.42,
            swing: Vec3::X * 0.67,
            spin: 0.0,
            origin: Vec3::ZERO,
        },
    );
    draw.sparkle(
        spray,
        Drift {
            speed: 4.4,
            swing: Vec3::Y * 0.046,
            spin: 0.0,
            origin: Vec3::ZERO,
        },
    );
}

fn houses(draw: &mut Painter, rng: &mut Scatter) {
    for ((x, z), landmark) in HOUSES.into_iter().zip([
        Landmark::Tavern,
        Landmark::House,
        Landmark::House,
        Landmark::Townhouse,
        Landmark::Townhouse,
        Landmark::Clock,
    ]) {
        draw.landmark(landmark, Vec3::new(x, 0.0, z), -0.13 * x.signum());
    }
    let mut pennants = Patch::default();
    for s in [-1.0, 1.0] {
        for z in [-1.58, 3.52] {
            draw.landmark(Landmark::Lamp, Vec3::new(s * 5.91, 0.0, z), 0.0);
        }
        market::bunting(
            &mut pennants,
            Vec3::new(s * 6.18, 3.87, -2.11),
            Vec3::new(s * 6.18, 3.87, 4.1),
        );
        for z in [-27.0, -17.7, -4.0, 5.6, 14.2, 23.3, 31.7] {
            draw.landmark(
                Landmark::Townhouse,
                Vec3::new(s * 28.0, 0.0, z),
                -s * FRAC_PI_2,
            );
        }
        for (x, house) in [
            (4.1, Landmark::House),
            (12.3, Landmark::Tavern),
            (20.5, Landmark::Townhouse),
            (28.7, Landmark::House),
        ] {
            draw.landmark(house, Vec3::new(s * x, 0.0, -29.0), 0.0);
        }
        for x in [9.5, 17.0, 24.5] {
            for z in [-20.3, -6.5, 5.9, 15.4, 21.0] {
                let mut park = Patch::default();
                let r = rng.range(0.95, 1.57);
                garden::tree(
                    &mut park,
                    Vec3::ZERO,
                    r,
                    [0x24_6e_60, 0x45_90_76, 0x7b_b6_61],
                    rng,
                );
                let mesh = draw.meshes.add(park.mesh());
                draw.building(
                    mesh,
                    Transform::from_xyz(s * (x + 4.15), 0.0, z),
                    1.35 * r,
                    4.1 * r,
                );
            }
        }
    }
    draw.detail(pennants, Vec3::ZERO);
}

pub(super) fn paint(draw: &mut Painter) {
    let mut rng = Scatter(0x530a_e942);
    roads(draw, &mut rng);
    draw.landmark(Landmark::Fountain, Vec3::ZERO, 0.0);
    market::stalls(draw, &mut rng);
    garden::planters(draw, &mut rng);
    houses(draw, &mut rng);
    water(draw, &mut rng);
    garden::lawns(draw, &mut rng);
}

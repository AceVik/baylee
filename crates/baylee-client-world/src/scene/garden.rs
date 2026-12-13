//! Garden planting, pollarded trees and the character editor's moon dial.

use std::f32::consts::TAU;

use bevy::prelude::*;

use super::{
    BRONZE, Drift, GOLD, INK, IVORY, JADE, LEAF, MOSS, Painter, Patch, Scatter, TEAL, radial,
};

pub(super) fn flowering_bush(patch: &mut Patch, at: Vec3, size: f32, seed: &mut Scatter) {
    let c = seed.pick(&[0x49_82_67, 0x4d_90_59, 0x7f_a7_52, 0x58_8f_4c]);
    let blossom = seed.pick(&[0xff_af_7b, 0xf0_6e_85, 0xff_c2_52, 0xff_ed_cd, 0xd8_b2_fe]);
    patch.bud(
        at + Vec3::Y * 0.26 * size,
        Vec3::new(0.65, 0.5, 0.64) * size,
        c,
    );
    for j in 0..6 {
        let v = radial(j, 6);
        let flower = at + (v * 0.39 + Vec3::Y * seed.range(0.5, 0.63)) * size;
        patch.bud(flower, Vec3::new(0.15, 0.09, 0.12) * size, blossom);
    }
}

pub(super) fn tree(patch: &mut Patch, p: Vec3, r: f32, colour: [u32; 3], seed: &mut Scatter) {
    let crown = p + Vec3::new(0.08, 2.45, 0.06) * r;
    patch.stem(p - Vec3::Y * 0.15, crown, 0.24 * r, 0.1 * r, 8, BRONZE);
    for i in 0..4 {
        let v = radial(i, 4);
        let end = crown + (v * 0.77 + Vec3::Y * seed.range(-0.2, 0.35)) * r;
        patch.stem(
            p + Vec3::Y * 1.15 * r,
            end,
            0.12 * r,
            0.04 * r,
            5,
            0x76_46_33,
        );
        patch.stem(
            p + Vec3::Y * 0.56 * r,
            p + v * (0.7 * r),
            0.18 * r,
            0.05 * r,
            5,
            BRONZE,
        );
        patch.bud(end, Vec3::new(0.89, 0.72, 0.85) * r, colour[i as usize % 2]);
        patch.bud(
            end + Vec3::Y * r * 0.48,
            Vec3::new(0.66, 0.54, 0.66) * r,
            colour[2],
        );
    }
    patch.bud(
        crown + Vec3::Y * r * 0.95,
        Vec3::new(0.99, 0.84, 0.96) * r,
        colour[2],
    );
}

/// Blossoms along the backs of the houses, matching the ivory and mint of
/// the town. The sizes are part of the authored scenery, not collision radii.
pub(super) fn planters(draw: &mut Painter, rng: &mut Scatter) {
    for x in [-1.0, 1.0] {
        let mut crowns = Patch::default();
        for z in [-5.7, 4.55, 7.55] {
            let at = Vec3::new(x * 6.24, 0.0, z);
            let pink = (z > 7.0) == (x > 0.0);
            let foliage = if pink {
                [0xc8_4f_76, 0xe8_75_82, 0xfc_a2_9e]
            } else {
                [0x49_87_65, 0x6d_a9_54, 0xb5_ca_60]
            };
            let mut sapling = Patch::default();
            tree(&mut sapling, Vec3::ZERO, 1.04, foliage, rng);
            let mesh = draw.meshes.add(sapling.mesh());
            draw.building(mesh, Transform::from_translation(at), 1.46, 4.3);
        }

        for z in [-4.0, 6.0] {
            let at = Vec3::new(x * 6.1, 0.0, z);
            crowns.block(at + Vec3::Y * 0.12, Vec3::new(0.56, 0.23, 4.85), IVORY);
            for j in 0..12 {
                let centre = at + Vec3::new(0.0, 0.19, -2.13 + j as f32 * 0.39);
                flowering_bush(&mut crowns, centre, 0.59, rng);
            }
        }
        draw.detail(crowns, Vec3::ZERO);
    }
}

/// The little side gardens interrupt the paving only along its edges. Keep
/// brush low where players can walk, leaving the central road unobstructed.
pub(super) fn lawns(draw: &mut Painter, rng: &mut Scatter) {
    let mut garden = Patch::default();
    for s in [-1.0, 1.0] {
        for i in 0..27 {
            let x = s * (3.25 + 0.44 * i as f32);
            let at = Vec3::new(x, -0.047, 11.44 + rng.range(-0.2, 0.3));
            flowering_bush(&mut garden, at, rng.range(0.55, 0.96), rng);
        }
        for z in [-21.12, -14.96, -0.91, 8.3] {
            for i in 0..13 {
                if (5..8).contains(&i) {
                    continue;
                }
                let at = Vec3::new(s * (6.62 + 0.4 * i as f32), -0.047, z);
                flowering_bush(&mut garden, at, rng.range(0.45, 0.69), rng);
            }
        }
    }
    for _ in 0..8_000 {
        let x = rng.range(-28.5, 28.5);
        let z = rng.range(-28.5, 28.5);
        let side = x.abs();
        if (-13.0..-9.0).contains(&z)
            || (side < 6.56 && (-24.6..10.6).contains(&z))
            || (side < 2.88 && z > 10.59)
            || (15.54..18.86).contains(&side)
            || [0.98, 9.79, -8.13, -14.1, -22.74]
                .iter()
                .any(|street| (z - street).abs() < 1.25)
        {
            continue;
        }
        let centre = Vec3::new(x, -0.04, z);
        let paint = rng.pick(&[MOSS, JADE, 0x78_a4_50, 0x61_9c_55]);
        for i in 0..3 {
            let v = radial(i, 3) * 0.088;
            let side = v.cross(Vec3::Y) * 0.35;
            garden.tri(
                centre - side,
                centre + side,
                centre + v + Vec3::Y * rng.range(0.08, 0.19),
                paint,
            );
        }
        if rng.unit() < 0.09 {
            let point = centre + Vec3::Y * 0.164;
            garden.bud(
                point,
                Vec3::new(0.078, 0.072, 0.065),
                rng.pick(&[IVORY, 0xff_bc_53, 0xff_8d_9c]),
            );
        }
    }
    draw.detail(garden, Vec3::ZERO);
}

fn medallion(art: &mut Patch, radius: f32, width: f32, z: f32, color: u32) {
    let point = |v: Vec3, r: f32| Vec3::new(v.x * r, 0.74 + v.z * r, z);
    for i in 0..96 {
        let a = radial(i, 96);
        let b = radial((i + 1) % 96, 96);
        art.quad(
            point(a, radius),
            point(a, radius - width),
            point(b, radius - width),
            point(b, radius),
            color,
        );
    }
}

fn backdrop(p: &mut Patch) {
    p.block(
        Vec3::new(0.0, 1.0, -2.3),
        Vec3::new(26.0, 14.0, 0.4),
        0x13_29_37,
    );
    for (r, width, tint) in [
        (2.03, 0.53, 0x27_48_52),
        (1.66, 0.042, BRONZE),
        (1.56, 0.1, 0x46_79_80),
        (1.46, 0.022, GOLD),
        (1.38, 0.008, 0x7f_b5_a6),
        (1.1, 0.012, 0x6a_ad_a3),
    ] {
        medallion(p, r, width, -1.6 + (2.04 - r) * 0.1, tint);
    }
    // A circular, lacquered sunburst, darker at the perimeter.
    let rim = super::geometry::rgb(0x22_46_55);
    let sun = super::geometry::rgb(0x5d_9c_91);
    let origin = Vec3::new(0.0, 0.74, -1.8);
    let edge = |i| {
        let direction = radial(i, 96);
        origin + Vec3::new(direction.x, direction.z, 0.0) * 1.46
    };
    for i in 0..96 {
        p.tri_coloured(origin, edge((i + 1) % 96), edge(i), [sun, rim, rim]);
    }
    for i in 0..40 {
        let v = radial(i, 40);
        let mark = Vec3::new(v.x, v.z, 0.0);
        let center = Vec3::new(0.0, 0.74, -1.42);
        let start = if i % 5 == 0 { 1.17 } else { 1.29 };
        p.stem(
            center + mark * start,
            center + mark * 1.36,
            0.006,
            0.016,
            4,
            GOLD,
        );
        if i % 5 == 0 {
            p.bud(center + mark * 1.45, Vec3::splat(0.061), IVORY);
        }
    }
}

/// A close-up of the garden cloister, built as its own compact scene.
/// No walkable geometry or NPCs remain on screen while the editor is open.
pub(super) fn portrait(draw: &mut Painter) {
    let mut scene = Patch::default();
    let mut seed = Scatter(0x0062_8f3b);
    backdrop(&mut scene);
    scene.floor(Vec3::new(0.0, -0.29, 0.0), Vec2::splat(24.0), INK);
    for (radius, bottom, height, paint) in [
        (1.52, -0.32, 0.14, 0x26_47_58),
        (1.39, -0.18, 0.06, BRONZE),
        (1.37, -0.12, 0.035, GOLD),
        (1.33, -0.085, 0.065, TEAL),
        (1.23, -0.02, 0.02, 0x76_ad_ac),
    ] {
        scene.column(Vec3::Y * bottom, height, radius, 64, paint);
    }
    for r in [0.63, 0.66, 1.08, 1.12] {
        scene.band(Vec3::Y * 0.002, r, r + 0.013, 96, IVORY);
    }
    for i in 0..12 {
        let v = radial(i, 12);
        let side = v.cross(Vec3::Y);
        let a = Vec3::Y * 0.003 + v * 0.84;
        let b = a + side * 0.05;
        let c = a - side * 0.05;
        scene.tri(b, c, a + 0.18 * v, GOLD);
        scene.tri(c, b, a - 0.11 * v, IVORY);
    }
    for sign in [-1.0, 1.0] {
        let foot = Vec3::new(sign * 1.85, -0.3, -0.84);
        scene.column(foot, 4.4, 0.23, 10, 0x88_aa_ab);
        for y in [0.12, 0.4, 0.52, 2.62] {
            scene.column(foot + Vec3::Y * y, 0.075, 0.28, 12, GOLD);
        }
        for i in 0..11 {
            let offset = Vec3::new(
                sign * seed.range(-0.44, 0.53),
                0.053,
                seed.range(-0.1, 1.25),
            );
            flowering_bush(&mut scene, foot + offset, 0.65, &mut seed);
            let bottom = foot + Vec3::Y * 2.08 + Vec3::X * (i as f32 * 0.07 - 0.36);
            scene.bud(
                bottom + Vec3::Y * seed.range(0.6, 1.1),
                Vec3::new(0.4, 0.45, 0.4),
                seed.pick(&[LEAF, MOSS, JADE]),
            );
        }
    }
    draw.detail(scene, Vec3::ZERO);
    let mut dust = Patch::default();
    for _ in 0..56 {
        let p = Vec3::new(
            seed.range(-1.6, 1.6),
            seed.range(0.0, 2.6),
            seed.range(-1.35, -0.36),
        );
        let size = seed.range(0.004, 0.018);
        dust.quad(
            p - Vec3::X * size,
            p - Vec3::Y * size * 2.0,
            p + Vec3::X * size,
            p + Vec3::Y * size * 2.0,
            0xff_e6_a3,
        );
    }
    draw.sparkle(
        dust,
        Drift {
            speed: TAU / 9.0,
            swing: Vec3::new(0.072, 0.12, 0.01),
            spin: 0.0,
            origin: Vec3::ZERO,
        },
    );
}

//! Planting along the walls of Sonnenhain and the editor's moon dial.

mod atlas;
mod dial;
mod foliage;
mod trees;
mod understory;
mod wind;

use std::f32::consts::TAU;

use bevy::prelude::*;

use super::{
    BRONZE, Drift, GOLD, INK, IVORY, Painter, Patch, Scatter, TEAL, geometry::rgb, radial,
};
use atlas::Print;
pub(super) use foliage::Planting;
use foliage::{heading, pigment};
pub(super) use trees::{pine, tree};
pub(super) use understory::{flowering_bush, shrub, tuft};
pub(crate) use wind::GardenPlugin;
pub(super) use wind::{bed, canopy};

/// Thin limestone copings over dark mortar and courses of worn stone.
fn trough(patch: &mut Patch, at: Vec3, seed: &mut Scatter) {
    patch.block(at + Vec3::Y * 0.1, Vec3::new(0.61, 0.21, 4.77), 0x3e_32_2c);
    for side in [-1.0, 1.0] {
        let start = at + Vec3::X * (side * 0.3);
        for j in 0..8 {
            let p = start + Vec3::Z * (j as f32 - 3.5) * 0.6;
            let block = seed.pick(&[0x76_69_54, 0x83_73_5e, 0x64_62_55]);
            patch.block(p + Vec3::Y * 0.1, Vec3::new(0.096, 0.2, 0.589), block);
            patch.block(
                p + Vec3::Y * 0.235,
                Vec3::new(0.134, 0.066, 0.595),
                0x9a_88_6e,
            );
        }
        let end = at + Vec3::Z * side * 2.37;
        patch.block(
            end + Vec3::Y * 0.13,
            Vec3::new(0.61, 0.265, 0.09),
            0x81_72_5c,
        );
    }
}

fn leaf_litter(patch: &mut Planting, at: Vec3, seed: &mut Scatter) {
    for _ in 0..49 {
        let dir = heading(seed.range(0.0, TAU));
        let p = at + dir * seed.range(0.45, 2.04) + Vec3::Y * seed.range(0.022, 0.032);
        let tint = pigment(seed.pick(&[0xb2_69_35, 0x7d_3b_24, 0xb9_93_42, 0x95_51_32u32]));
        let span = heading(seed.range(0.0, TAU)) * seed.range(0.068, 0.152);
        patch.leaf(
            Print::Ivy,
            p,
            span,
            0.051,
            [tint * 0.47, tint, tint * 1.15],
            [0.0; 2],
        );
    }
}

/// Keep each crown independently fadeable while batching the two borders.
pub(super) fn planters(draw: &mut Painter, rng: &mut Scatter) {
    for x in [-1.0, 1.0] {
        let mut border = Planting::default();
        let mut masonry = Patch::default();
        for z in [-4.5, 4.55, 7.85] {
            let at = Vec3::new(x * 6.04, 0.0, z);
            let russet = (z > 7.0) == (x > 0.0);
            let foliage = if russet {
                [0x39_1d_26, 0x8c_36_26, 0xe7_91_47]
            } else {
                [0x10_2c_2b, 0x39_63_3a, 0xac_b3_57]
            };
            let size = if x < 0.0 && z < 0.0 {
                1.3
            } else {
                rng.range(0.89, 1.09)
            };
            let mut sapling = Planting::default();
            tree(&mut sapling, Vec3::ZERO, size, foliage, rng);
            canopy(draw, sapling, at, 1.86 * size, 4.3 * size);
            leaf_litter(&mut border, at, rng);
        }

        for z in [-4.0, 6.0] {
            let at = Vec3::new(x * 6.1, 0.0, z);
            trough(&mut masonry, at, rng);
            for j in 0..13 {
                let centre = at + Vec3::new(rng.range(-0.15, 0.15), 0.19, -2.13 + j as f32 * 0.35);
                flowering_bush(&mut border, centre, rng.range(0.44, 0.81), rng);
            }
        }
        bed(draw, border, Vec3::ZERO);
        draw.detail(masonry, Vec3::ZERO);
    }
}

fn on_street_or_water(x: f32, z: f32) -> bool {
    let side = x.abs();
    (-13.0..-9.0).contains(&z)
        || (side < 6.56 && (-24.6..10.6).contains(&z))
        || (side < 2.88 && z > 10.59)
        || (15.54..18.86).contains(&side)
        || [0.98, 9.79, -8.13, -14.1, -22.74]
            .iter()
            .any(|street| (z - street).abs() < 1.25)
}

/// Local batches let the renderer cull the meadows beyond the camera.
pub(super) fn lawns(draw: &mut Painter, rng: &mut Scatter) {
    for s in [-1.0, 1.0] {
        let mut garden = Planting::default();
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
        bed(draw, garden, Vec3::ZERO);

        for row in [-19.0, 0.0, 19.0] {
            let mut verge = Planting::default();
            for _ in 0..267 {
                let x = s * rng.range(0.0, 28.5);
                let z = row + rng.range(-9.5, 9.5);
                let size = rng.range(0.54, 1.16);
                for _ in 0..5 {
                    let x = x + rng.range(-0.5, 0.5);
                    let z = z + rng.range(-0.5, 0.5);
                    if !on_street_or_water(x, z) {
                        tuft(&mut verge, Vec3::new(x, -0.04, z), size, rng);
                    }
                }
            }
            bed(draw, verge, Vec3::ZERO);
        }
    }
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
        0x0b_17_23,
    );
    for (r, width, tint) in [
        (2.03, 0.53, 0x19_32_3c),
        (1.85, 0.012, 0xa2_76_49),
        (1.78, 0.09, 0x28_4d_51),
        (1.72, 0.009, BRONZE),
        (1.66, 0.042, BRONZE),
        (1.56, 0.1, 0x32_56_58),
        (1.51, 0.009, 0xab_7b_46),
        (1.46, 0.019, GOLD),
        (1.38, 0.008, 0x7f_b5_a6),
        (1.1, 0.008, 0x6a_ad_a3),
    ] {
        medallion(p, r, width, -1.6 + (2.04 - r) * 0.1, tint);
    }
    // A circular, lacquered sunburst, darker at the perimeter.
    let rim = rgb(0x12_25_34);
    let sun = rgb(0x46_73_6c);
    let origin = Vec3::new(0.0, 0.74, -1.8);
    let edge = |i| {
        let direction = radial(i, 96);
        origin + Vec3::new(direction.x, direction.z, 0.0) * 1.46
    };
    for i in 0..96 {
        let next = (i + 1) % 96;
        p.tri_coloured(origin, edge(next), edge(i), [sun, rim, rim]);
        let point = |index, r| origin.lerp(edge(index), r) + 0.31 * Vec3::Z;
        p.tri(
            point(i, 1.15),
            point(i, 1.08),
            point(next, 1.09),
            0x96_69_3f,
        );
        p.tri(
            point(i, 1.15),
            point(next, 1.09),
            point(next, 1.17),
            0x59_47_37,
        );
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
    }
}

fn cloister(patch: &mut Patch, planting: &mut Planting, side: f32, seed: &mut Scatter) {
    let foot = Vec3::new(side * 1.85, -0.3, -0.84);
    patch.column(foot, 4.4, 0.23, 24, 0x37_4d_51);
    for i in 0..14 {
        let start = foot + radial(i, 14) * 0.224 + Vec3::Y * 0.54;
        patch.column(start, 2.08, 0.031, 6, 0x53_6c_69);
    }
    for y in [0.12, 0.4, 0.52, 2.62] {
        let p = foot + Vec3::Y * y;
        patch.column(p, 0.075, 0.28, 24, BRONZE);
        patch.column(p + Vec3::Y * 0.021, 0.026, 0.29, 24, GOLD);
    }
    for i in 0..14 {
        let offset = Vec3::new(
            side * seed.range(-0.49, 0.83),
            0.031,
            seed.range(-0.1, 1.25),
        );
        flowering_bush(planting, foot + offset, seed.range(0.52, 0.89), seed);
        let x = i as f32 * 0.085;
        let top = foot + Vec3::new(side * (0.46 - x), 2.75, seed.range(0.16, 0.42));
        shrub(planting, top - Vec3::Y * 0.18, seed.range(0.53, 1.03), seed);
        understory::ivy(
            planting,
            top,
            seed.range(0.38, 1.68) * (1.25 - x * 0.78),
            seed,
        );
    }
}

/// A close-up of the garden cloister, built as its own compact scene.
/// No walkable geometry or NPCs remain on screen while the editor is open.
pub(super) fn portrait(draw: &mut Painter, images: &mut Assets<Image>) {
    let mut scene = Patch::default();
    let mut seed = Scatter(0x0062_8f3b);
    backdrop(&mut scene);
    dial::window(draw, images);
    scene.floor(Vec3::new(0.0, -0.29, 0.0), Vec2::splat(24.0), INK);
    for (radius, bottom, height, paint) in [
        (1.52, -0.32, 0.14, 0x26_47_58),
        (1.39, -0.18, 0.06, BRONZE),
        (1.37, -0.12, 0.035, GOLD),
        (1.33, -0.085, 0.065, TEAL),
        (1.23, -0.02, 0.02, 0x38_57_59),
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
    let mut vines = Planting::default();
    cloister(&mut scene, &mut vines, -1.0, &mut seed);
    cloister(&mut scene, &mut vines, 1.0, &mut seed);
    bed(draw, vines, Vec3::ZERO);
    draw.detail(scene, Vec3::ZERO);
    let mut dust = Patch::default();
    for _ in 0..56 {
        let p = Vec3::new(
            seed.range(-1.6, 1.6),
            seed.range(0.0, 2.6),
            seed.range(-1.35, -0.36),
        );
        let size = seed.range(0.0015, 0.006);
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

//! Planting along the walls of Sonnenhain and the character plinth.

mod atlas;
mod foliage;
mod trees;
mod understory;
mod wind;

use std::f32::consts::TAU;

use bevy::prelude::*;

use super::{BRONZE, GOLD, IVORY, Painter, Patch, Scatter, geometry::rgb, radial};
pub(super) use atlas::Print;
pub(super) use foliage::{Planting, spray};
use foliage::{heading, pigment};
pub(super) use trees::{limb, pine, tree};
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

pub(super) fn leaf_litter(patch: &mut Planting, at: Vec3, seed: &mut Scatter) {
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

/// Keep the animated foliage on the edge of the dais so the landscape can
/// reach the ground and the silhouette remains clear during rotation.
pub(super) fn portrait(draw: &mut Painter) {
    let mut scene = Patch::default();
    for (radius, bottom, height, paint) in [
        (1.36, -0.32, 0.18, 0x20_22_28),
        (1.33, -0.14, 0.044, BRONZE),
        (1.31, -0.096, 0.012, GOLD),
        (1.29, -0.084, 0.064, 0x30_31_3a),
        (1.23, -0.02, 0.02, 0x41_42_47),
    ] {
        scene.column(Vec3::Y * bottom, height, radius, 96, paint);
    }
    for r in [0.63, 0.66, 1.08, 1.12] {
        scene.band(Vec3::Y * 0.002, r, r + 0.009, 96, 0xb9_92_63);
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
    draw.detail(scene, Vec3::ZERO);
    let mut seed = Scatter(0x0062_8f3b);
    let mut vines = Planting::default();
    for side in [-1., 1.] {
        for i in 0..13 {
            let angle = -0.6 + i as f32 * 0.098;
            let direction = Vec3::new(side * angle.cos(), 0., angle.sin());
            flowering_bush(
                &mut vines,
                1.24 * direction - Vec3::Y * 0.04,
                seed.range(0.25, 0.55),
                &mut seed,
            );
            understory::ivy(
                &mut vines,
                1.35 * direction,
                seed.range(0.13, 0.46),
                &mut seed,
            );
        }
    }
    bed(draw, vines, Vec3::ZERO);
}

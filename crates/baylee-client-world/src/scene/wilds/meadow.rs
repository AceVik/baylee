//! Goldauen. Stubble and the lower side of each barley ear stay dark
//! against the bright crowns. The wind shader sweeps the crop in waves.

mod windmill;
pub(super) use windmill::windmill;

use super::{Cover, IRON, OAK, Painter, Patch, Scatter, TIMBER, garden, radial, tint, weathered};
use bevy::prelude::*;

pub(super) fn orchard(draw: &mut Painter, at: Vec3, radius: f32, rng: &mut Scatter) {
    let size = (radius * 1.28).min(1.34);
    let mut tree = garden::Planting::default();
    let mut fruit = Patch::default();
    let mut bushes = garden::Planting::default();
    let color = rng.pick(&[
        [0x2d_3a_1c, 0x7d_8d_1d, 0xdb_d7_56],
        [0x27_3e_21, 0x4c_80_2e, 0xce_d3_4d],
        [0x53_3d_1b, 0xb5_66_1c, 0xff_cc_55],
    ]);
    garden::tree(&mut tree, Vec3::ZERO, size, color, rng);
    for i in 0..29 {
        let v = radial(i, 29);
        let apple = v * rng.range(0.74, 1.13) + Vec3::Y * rng.range(2.12, 2.73);
        let hue = rng.pick(&[0xbf_2d_16u32, 0xfc_5f_21, 0xe9_2c_0c]);
        // Fruit in the crown sways on the same trunk as its branch.
        let diameter = rng.range(0.12, 0.19) * size;
        let p = apple * size;
        let tint = tint(hue);
        for axis in [Vec3::X, Vec3::Z] {
            tree.leaf(
                garden::Print::Petal,
                p,
                (-Vec3::Y + axis * 0.14) * diameter,
                diameter * 0.54,
                [tint * 1.4, tint, tint * 0.51],
                [0.03, 0.04],
            );
        }
        let p = v * rng.range(0.19, 0.96);
        if i % 4 == 0 {
            fruit.bud(p + Vec3::Y * 0.052, Vec3::splat(0.083), hue);
        } else {
            garden::tuft(&mut bushes, p, 0.68, rng);
        }
    }
    garden::bed(draw, bushes, at);
    draw.detail(fruit, at);
    garden::canopy(draw, tree, at, size * 1.82, size * 4.3);
}

pub(super) fn hay(draw: &mut Painter, at: Vec3, radius: f32) {
    let mut art = Patch::default();
    let mut straw = Scatter(0x71a4_b6ea);
    for x in [-0.48_f32, 0., 0.48] {
        let p = Vec3::new(
            x,
            if x == 0. { 1.24 } else { 0.44 },
            straw.range(-0.15, 0.09),
        );
        let z = Vec3::Z * 0.59;
        art.stem(p - z, p + z, 0.47, 0.47, 16, 0xbc_86_38);
        for j in 0..6 {
            let r = 0.42 - 0.073 * j as f32;
            let d = z + 0.007 * (1 + j) as f32 * Vec3::Z;
            let color = if j % 2 == 0 { 0xe2_bb_62 } else { 0xcd_a8_4c };
            art.stem(p - d, p + d, r, r, 16, color);
        }
        // Loose strands rise between the two ties and break the edges
        // of the rolled straw. Taper the ends into the adjacent layers.
        for j in 0..145 {
            let n = radial(j, 145).xzy();
            let side = Vec3::Z.cross(n);
            let foot = p + n * 0.465 + z * straw.range(-1., 1.);
            let spread = side * straw.range(0.012, 0.029);
            let tip = foot + n * straw.range(0.02, 0.047) + Vec3::Z * straw.range(0.15, 0.41);
            let hue = straw.pick(&[0x97_62_24, 0xe0_b3_51, 0xf6_ce_74]);
            art.tri(foot - spread, foot + spread, tip, hue);
        }
        for f in [-0.36, 0.36] {
            for j in 0..16 {
                let v = |i| p + Vec3::Z * f + radial(i, 16).xzy() * 0.471;
                art.stem(v(j), v(j + 1), 0.017, 0.017, 4, TIMBER);
            }
        }
    }
    for i in 0..83 {
        let p = radial(i, 83) * straw.range(0.72, 1.15) + Vec3::Y * 0.018;
        let dir = radial(straw.0 % 27, 27);
        let side = dir.cross(Vec3::Y) * 0.019;
        art.tri(
            p - side,
            p + side,
            p + dir * straw.range(0.09, 0.35),
            0xcf_a8_4d,
        );
    }
    let pose = Transform::from_translation(at)
        .with_rotation(Quat::from_rotation_y(-0.09))
        .with_scale(Vec3::splat(radius));
    let mesh = draw.meshes.add(art.dressed(pose));
    let material = weathered(draw);
    let entity = draw.prop(mesh, material, pose);
    draw.commands.entity(entity).insert(Cover {
        radius,
        height: radius * 1.78,
        transparent: false,
    });
}

fn barley(plants: &mut garden::Planting, p: Vec3, size: f32, rng: &mut Scatter) {
    let dark = tint(0x74_42_13);
    let stem = tint(rng.pick(&[0xc4_7a_27, 0xb0_74_22, 0xd7_96_3b]));
    let grain = tint(rng.pick(&[0xff_e8_8c, 0xff_ce_48, 0xf6_b1_46]));
    let v = radial(rng.0 % 29, 29);
    for dir in [v, v.cross(Vec3::Y)] {
        plants.leaf(
            garden::Print::Grass,
            p,
            (Vec3::Y + dir * 0.25) * size,
            0.23,
            [dark, stem, grain],
            [0., 0.18],
        );
    }
    let ear = p + (Vec3::Y + v * 0.17) * size * 0.83;
    plants.stem(p, ear, 0.011, stem, [0., 0.14]);
    plants.leaf(
        garden::Print::Pine,
        ear,
        (Vec3::Y + v * 0.35) * size * 0.27,
        0.054,
        [stem, grain * 1.21, grain],
        [0.14, 0.21],
    );
}

pub(super) fn grain(draw: &mut Painter, field: Rect, rich: bool, rng: &mut Scatter) {
    let span = field.size();
    let centre = field.center();
    let origin = Vec3::new(centre.x, 0., centre.y);
    let mut earth = Patch::default();
    earth.floor(Vec3::Y * 0.003, span, 0x87_50_29);
    let mut crop = garden::Planting::default();
    let cap = if rich { 44 } else { 9 };
    let rows = ((span.x / 0.27).ceil() as u32).clamp(1, cap);
    let count = ((span.y / 0.22).ceil() as u32).clamp(1, cap);
    for i in 0..rows {
        let x = ((i as f32 + 0.5) / rows as f32 - 0.5) * span.x;
        earth.floor(
            Vec3::new(x, 0.013, 0.),
            Vec2::new(0.61 * span.x / rows as f32, span.y),
            0x5d_39_1d,
        );
        for j in 0..count {
            let z = ((j as f32 + 0.5) / count as f32 - 0.5) * span.y;
            let p = Vec3::new(x + rng.range(-0.06, 0.06), 0., z + rng.range(-0.09, 0.09));
            let size = 0.97 + 0.09 * (x * 1.1 + z).cos() + rng.range(-0.08, 0.14);
            barley(&mut crop, p, size, rng);
        }
    }
    // Long split rails are a visible boundary, including in the low
    // motion profile and on the north side behind the grain.
    if rich {
        for sign in [-1., 1.] {
            let z = sign * (span.y * 0.5 - 0.07);
            let sections = (span.x / 1.7).ceil() as u32;
            for i in 0..=sections {
                let x = (span.x - 0.14) * (i as f32 / sections as f32 - 0.5);
                let foot = Vec3::new(x, 0., z);
                earth.column(foot, 1.05, 0.076, 5, TIMBER);
                earth.column(foot + Vec3::Y * 0.94, 0.075, 0.083, 5, IRON);
            }
            for y in [0.44, 0.86] {
                earth.block(Vec3::new(0., y, z), Vec3::new(span.x, 0.085, 0.063), OAK);
            }
        }
    }
    draw.detail(earth, origin);
    garden::bed(draw, crop, origin);
}

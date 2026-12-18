//! Sonnenklamm. The wind undercuts the soft layers of red sandstone.
//! Palms bend towards the sun. Blue agaves turn green along spring banks.

use super::{Painter, Patch, Scatter, garden, motes, outcrop, radial, rgb, tint};
use bevy::prelude::*;

pub(super) fn yucca(plants: &mut garden::Planting, at: Vec3, size: f32, rng: &mut Scatter) {
    let count = rng.0 % 4 + 5;
    let phase = rng.0 % 29;
    let colour = tint(rng.pick(&[0x5d_88_72, 0x82_9a_67, 0xb7_88_3c, 0x83_88_46]));
    for i in 0..count {
        let v = radial(phase + i * 11, 29);
        let reach = v * rng.range(0.17, 0.49) + Vec3::Y * rng.range(0.15, 0.49);
        plants.leaf(
            garden::Print::Petal,
            at,
            reach * size,
            0.086 * size,
            [tint(0x43_39_2f), colour, tint(0xdd_b7_73)],
            [0., 0.035 * size],
        );
    }
    if rng.unit() < 0.09 {
        let tip = Vec3::Y * size * 0.67;
        plants.stem(at, at + tip, 0.016 * size, colour, [0., 0.063]);
        for i in 0..6 {
            let span = (radial(i, 6) + Vec3::Y * 0.72) * size * 0.14;
            plants.leaf(
                garden::Print::Petal,
                at + tip,
                span,
                0.06 * size,
                [tint(0xab_3b_24), tint(0xff_65_21), tint(0xff_e8_74)],
                [0.063, 0.071],
            );
        }
    }
}

pub(super) fn grit(patch: &mut Patch, at: Vec3, size: f32, rng: &mut Scatter) {
    let paint = rng.pick(&[0xa6_5c_42, 0x8a_45_33, 0xea_9e_63]);
    let span = Vec3::new(0.25, rng.range(0.06, 0.18), 0.18) * size;
    patch.bud(at, span, paint);
}

pub(super) fn palm(draw: &mut Painter, at: Vec3, radius: f32, rng: &mut Scatter) {
    let mut tree = garden::Planting::default();
    let mut stones = Patch::default();
    let size = (radius * rng.range(0.91, 1.14)).min(1.4);
    let phase = rng.0 % 79;
    let sweep = radial(phase, 79) * rng.range(0.51, 1.17);
    let height = rng.range(3.35, 4.52);
    let trunk = |t: f32| (Vec3::Y * (t * height) + sweep * (1.97 * t - 0.93 * t * t)) * size;
    let path: [_; 10] = std::array::from_fn(|i| {
        let t = i as f32 / 9.;
        (trunk(t), size * (0.232 - 0.113 * t))
    });
    garden::limb::<9>(&mut tree, &path);
    for i in 0..21 {
        let t = i as f32 / 21.;
        let end = (i + 1) as f32 / 21.;
        let stem = rng.pick(&[0x8d_56_36, 0xbb_88_48, 0xb5_62_38]);
        tree.stem(
            trunk(t),
            trunk(end),
            (0.32 - 0.13 * t) * size,
            tint(stem),
            [0.04 * t, 0.04 * end],
        );
        let dir = radial(i * 3 + phase, 8);
        let p = trunk(t) + dir * size * 0.13;
        tree.leaf(
            garden::Print::Petal,
            p,
            (dir * 0.14 + Vec3::Y * 0.21) * size,
            0.13 * size,
            [tint(0x41_31_28), tint(stem), tint(0x9a_66_3b)],
            [0.04 * t, 0.04 * end],
        );
        if i % 2 == 0 {
            grit(
                &mut stones,
                dir * radius * rng.range(0.38, 0.74),
                size * 1.35,
                rng,
            );
            tree.nearby(|tree| yucca(tree, dir * radius * 0.67, size * 1.14, rng));
        }
    }
    fronds(&mut tree, trunk(1.), size, phase, rng);
    draw.detail(stones, at);
    garden::canopy(draw, tree, at, 2.92 * size, (height + 1.47) * size);
}

fn fronds(tree: &mut garden::Planting, top: Vec3, size: f32, phase: u32, rng: &mut Scatter) {
    let fronds = rng.pick(&[16, 19, 21]);
    for i in 0..fronds {
        let v = radial((i * 30 + phase) % 79, 79);
        let side = v.cross(Vec3::Y);
        let tier = i as f32 / fronds as f32;
        let width = rng.range(1.84, 2.68) - tier * 0.79;
        let droop = tier * 2.46 - rng.range(1.16, 1.75);
        let arc = rng.range(2.12, 3.54);
        let curve = Vec3::X * rng.range(0.13, 0.44) + side * rng.range(-0.25, 0.25);
        let tip = |t: f32| {
            top + size
                * (v * t * width + Vec3::Y * (t * droop + t * (1. - t) * arc) + curve * t * t)
        };
        let bend = |t: f32| 0.04 + 0.13 * t;
        let shade = tint(rng.pick(&[0x29_6a_3a, 0x42_7f_34, 0x6a_8c_32u32]));
        for j in 0..12 {
            let t = j as f32 / 12.;
            let next = (j + 1) as f32 / 12.;
            tree.stem(
                tip(t),
                tip(next),
                size * (0.059 - 0.046 * t),
                shade,
                [bend(t), bend(next)],
            );
            for sign in [-1., 1.] {
                let reach = side * (sign * (0.65 - 0.41 * t)) + v * rng.range(0.34, 0.48)
                    - Vec3::Y * rng.range(0.14, 0.44);
                tree.leaf(
                    garden::Print::Petal,
                    tip(t),
                    reach * size,
                    rng.range(0.043, 0.084) * size,
                    [
                        shade * 0.51,
                        shade * rng.range(1.12, 1.43),
                        shade.lerp(tint(0xce_c8_68), tier * 0.68),
                    ],
                    [bend(t), bend(t) + 0.04],
                );
            }
        }
        if i % 4 == 0 {
            let p = top + v * 0.34 * size;
            tree.leaf(
                garden::Print::Pine,
                p,
                (-Vec3::Y + v * 0.14) * 0.63 * size,
                0.21 * size,
                [tint(0x68_48_16u32), tint(0xff_9f_22), tint(0x9d_47_17)],
                [0.04, 0.08],
            );
        }
    }
}

/// Each ledge shares a cross-section with the one below it. A series of
/// shallow ledges followed by a deep recess reads as a wind-cut pedestal.
fn pedestal(art: &mut Patch, at: Vec3, width: f32, height: f32, rng: &mut Scatter) {
    let rim: [_; 10] =
        std::array::from_fn(|i| radial(i as u32, 10) * width * rng.range(0.82, 1.08));
    let lean = radial(rng.0 % 13, 13) * width * 0.21;
    let layers = [
        (-0.03, 1., 0x74_3e_32u32),
        (0.13, 0.95, 0xab_4e_31),
        (0.22, 0.72, 0xc0_64_46),
        (0.28, 0.74, 0xef_9b_55),
        (0.31, 0.76, 0xc7_5b_32u32),
        (0.54, 0.54, 0x8e_39_2b),
        (0.63, 0.61, 0xaf_4b_34),
        (0.68, 0.79, 0xd7_78_43),
        (0.72, 0.81, 0xa5_45_2b),
        (0.89, 0.76, 0xbc_5c_3c),
        (0.93, 0.89, 0xe1_8b_53),
        (0.97, 0.83, 0xd7_6f_39),
        (1., 0.68, 0xf5_b3_6b),
    ];
    let mut previous = rim.map(|v| at + v - Vec3::Y * height * 0.05);
    for (t, r, dye) in layers {
        let centre = at + Vec3::Y * t * height + lean * t;
        let top = rim.map(|v| centre + v * r + Vec3::Y * width * (v.x * 0.05 + v.z * 0.067));
        let dark = rgb(dye);
        let light = (tint(dye) * 1.31).extend(1.).to_array();
        for j in 0..rim.len() {
            let k = (j + 1) % rim.len();
            art.tri_coloured(previous[j], previous[k], top[j], [dark, dark, light]);
            art.tri_coloured(top[j], previous[k], top[k], [light, dark, light]);
        }
        previous = top;
    }
    for j in 0..rim.len() {
        art.tri(
            previous[j],
            previous[(j + 1) % rim.len()],
            at + Vec3::Y * height + lean,
            0xd9_86_50,
        );
    }
}

pub(super) fn mesa(draw: &mut Painter, at: Vec3, radius: f32, rng: &mut Scatter) {
    let mut rocks = Patch::default();
    let height = rng.range(1.73, 2.67);
    pedestal(&mut rocks, Vec3::ZERO, 0.74, height, rng);
    for i in 0..7 {
        let v = radial(i, 7);
        let p = v * 0.69;
        let shoulder = rng.range(0.19, 0.42);
        let rise = height * rng.range(0.16, 0.61);
        pedestal(&mut rocks, p, shoulder, rise, rng);
    }
    let scale = Vec3::new(radius, radius.min(2.4), radius);
    let pose = Transform::from_translation(at).with_scale(scale);
    outcrop(draw, rocks, pose, radius, height * scale.y);
}

fn stairs(art: &mut Patch, bank: Vec3, along: Vec3, edge: Vec3) {
    for i in 0..6 {
        let step = i as f32;
        let centre = bank - edge * (0.29 * step) + Vec3::Y * (0.29 - step * 0.069);
        let span = along.abs() * 2.05 + edge.abs() * 0.32 + Vec3::Y * 0.16;
        art.block(
            centre,
            span,
            if i % 2 == 0 { 0xd4_8a_54 } else { 0xeb_b2_79 },
        );
    }
    for side in [-1., 1.] {
        let p = bank + along * side * 1.08;
        art.column(p, 0.84, 0.23, 8, 0xc1_6f_43);
        art.column(p + Vec3::Y * 0.76, 0.09, 0.26, 8, 0x21_86_78);
        art.bud(p + Vec3::Y * 0.87, Vec3::splat(0.18), 0xe8_a0_31);
    }
}

pub(super) fn oasis(draw: &mut Painter, pond: Rect, rich: bool, rng: &mut Scatter) {
    let centre = pond.center();
    let origin = Vec3::new(centre.x, 0.04, centre.y);
    let half = Vec3::new(pond.width(), 0., pond.height()) * 0.5;
    let mut shore = Patch::default();
    let mut reeds = garden::Planting::default();
    let facing = if centre.x.abs() > centre.y.abs() {
        Vec3::X * -centre.x.signum()
    } else {
        Vec3::Z * -centre.y.signum()
    };
    for edge in [Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z] {
        let along = edge.cross(Vec3::Y);
        let bank = edge * half;
        let reach = along.abs().dot(half);
        let n = if rich {
            ((reach * 5.).ceil() as u32).clamp(8, 41)
        } else {
            3
        };
        if rich && edge == facing {
            stairs(&mut shore, bank, along, edge);
        }
        for i in 0..n {
            let distance = 2. * i as f32 / n as f32 - 1.;
            if rich && edge == facing && (distance * reach).abs() < 1.27 {
                continue;
            }
            let p = bank + along * distance * reach;
            let erosion =
                distance.powi(6) * 1.26 + 0.54 * (distance * 7.7 + centre.y).sin().max(0.);
            let y = rng.range(0.15, 0.47);
            shore.bud(p - edge * 0.21, Vec3::new(0.71, y, 0.62), 0xb9_65_3e);
            if rich {
                let ledge = p - edge * (0.28 + erosion);
                shore.bud(ledge, Vec3::new(0.68, y * 0.58, 0.66), 0xe3_a3_65);
                yucca(&mut reeds, p, rng.range(1.02, 1.98), rng);
                let v = ledge - edge * 0.42;
                garden::tuft(&mut reeds, v, 1.42, rng);
                if rng.unit() < 0.21 {
                    garden::shrub(&mut reeds, ledge, 0.92, rng);
                }
            }
        }
    }
    draw.detail(shore, origin);
    if rich {
        garden::bed(draw, reeds, origin);
        motes(draw, pond, Vec3::new(3.84, 2.32, 0.87), rng);
    }
}

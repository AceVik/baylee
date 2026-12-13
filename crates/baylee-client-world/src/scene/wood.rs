//! The woodland uses one canopy per grove. The darker evergreen silhouettes
//! make the copper path and the half-buried jade gates easy to read.

use bevy::prelude::*;

use super::{
    Drift, GOLD, IVORY, JADE, LEAF, Landmark, MOSS, Painter, Patch, Scatter, TEAL, garden, radial,
};

const COPSE_X: f32 = 14.0;
const ROWS: [f32; 3] = [-13.0, 0.0, 13.0];
const RUIN_ROWS: [f32; 4] = [-18.2, -15.7, -13.1, -10.6];

fn trail(x: f32) -> f32 {
    1.6 * (0.32 * x).sin() + 0.61 * (0.68 * x).cos()
}

fn earth(draw: &mut Painter, rng: &mut Scatter) {
    let mut terrain = Patch::default();
    terrain.floor(Vec3::Y * -0.048, Vec2::splat(127.0), 0x3e_76_60);
    for j in -28..28 {
        for k in -28..28 {
            let at = Vec3::new(j as f32 * 1.3, -0.039, k as f32 * 1.3);
            // Interlocking irregular patches avoid a visible tile grid under the trees.
            let hue = rng.pick(&[0x52_76_46, 0x58_89_55, 0x56_87_50, 0x56_89_58]);
            let p = at
                + Vec3::new(
                    rng.range(-0.4, 0.4),
                    rng.range(0.0, 0.014),
                    rng.range(-0.4, 0.4),
                );
            terrain.band(p, 0.0, rng.range(1.02, 1.87), 7, hue);
        }
    }
    for i in -78..78 {
        let z = i as f32 * 0.46;
        for (dy, r, color) in [
            (-0.018, 2.67, 0x83_88_56),
            (-0.013, 1.89, 0xa5_84_58),
            (-0.01, 1.23, 0xba_94_66),
        ] {
            let at = Vec3::new(trail(z), dy, z);
            terrain.band(at, 0.0, r * rng.range(0.82, 1.19), 10, color);
        }
        for _ in 0..7 {
            let at = Vec3::new(
                trail(z) + rng.range(-2.2, 2.2),
                -0.005,
                z + rng.range(-0.23, 0.23),
            );
            terrain.band(
                at,
                0.0,
                rng.range(0.025, 0.12),
                5,
                rng.pick(&[0x85_5b_49, 0x80_6a_51, 0xd4_b8_80]),
            );
        }
    }
    draw.detail(terrain, Vec3::ZERO);
}

fn pine(art: &mut Patch, at: Vec3, size: f32, rng: &mut Scatter) {
    art.stem(
        at - Vec3::Y * 0.13,
        at + Vec3::Y * size * 4.1,
        size * 0.27,
        size * 0.045,
        7,
        0x59_40_34,
    );
    let shades = [
        0x10_43_4b,
        0x19_59_53,
        0x20_70_65,
        rng.pick(&[0x52_8f_64u32, 0x54_84_68, 0x3e_7d_63]),
    ];
    for (i, hue) in shades.into_iter().enumerate() {
        let r = size * (1.45 - 0.22 * i as f32);
        let b = at + Vec3::Y * (1.3 + i as f32 * 0.89) * size;
        art.stem(b, b + Vec3::Y * 2.4 * size, r, 0.0, 9, hue);
    }
}

fn grove(draw: &mut Painter, centre: Vec3, rng: &mut Scatter) {
    let mut grove = Patch::default();
    let mut floor = Patch::default();
    for x in -2..=2 {
        for z in -2..=2 {
            let tree = Vec3::new(
                x as f32 * 2.41 + rng.range(-0.55, 0.55),
                0.0,
                z as f32 * 2.05 + rng.range(-0.48, 0.48),
            );
            let size = rng.range(0.92, 1.38);
            if rng.unit() < 0.35 {
                garden::tree(
                    &mut grove,
                    tree,
                    size,
                    [0x2d_65_55, 0x34_74_57, 0x78_a3_3f],
                    rng,
                );
            } else {
                pine(&mut grove, tree, size, rng);
            }
            floor.bud(
                tree,
                Vec3::new(1.67, rng.range(0.42, 1.33), 1.82),
                rng.pick(&[0x59_71_58, 0x53_6e_66, 0x59_76_72]),
            );
        }
    }
    for _ in 0..52 {
        let p = Vec3::new(rng.range(-6.0, 6.0), 0.0, rng.range(-5.0, 5.0));
        floor.bud(
            p,
            Vec3::splat(rng.range(0.49, 1.27)),
            rng.pick(&[LEAF, 0x39_5c_4b, 0x22_53_42]),
        );
    }
    draw.detail(floor, centre);
    let mesh = draw.meshes.add(grove.mesh());
    draw.building(mesh, Transform::from_translation(centre), 6.0, 6.1);
}

fn clearing(draw: &mut Painter, rng: &mut Scatter) {
    let mut herbs = Patch::default();
    for _ in 0..2_700 {
        let z = rng.range(-25.0, 25.0);
        let x = rng.range(-8.6, 8.6);
        if (x - trail(z)).abs() < 1.85 {
            continue;
        }
        let at = Vec3::new(x, -0.044, z);
        let hue = rng.pick(&[MOSS, LEAF, JADE, 0x8d_b4_58]);
        for i in 0..4 {
            let lean = radial(i, 4) * 0.095;
            let tangent = Vec3::Y.cross(lean) * 0.32;
            let top = at + lean + Vec3::Y * rng.range(0.11, 0.31);
            herbs.tri(at + tangent, at - tangent, top, hue);
        }
        if rng.unit() < 0.08 {
            herbs.bud(
                at + Vec3::Y * 0.24,
                Vec3::new(0.083, 0.08, 0.091),
                rng.pick(&[0x92_67_e1, 0xd7_9e_f0, 0xff_c0_54]),
            );
        }
    }
    for s in [-1.0, 1.0] {
        for i in 0..80 {
            let p = Vec3::new(s * rng.range(7.92, 9.0), 0.0, i as f32 * 0.56 - 21.9);
            garden::flowering_bush(&mut herbs, p, rng.range(0.54, 1.15), rng);
        }
    }
    draw.detail(herbs, Vec3::ZERO);
    let mut motes = Patch::default();
    for _ in 0..185 {
        let p = Vec3::new(
            rng.range(-8.2, 8.2),
            rng.range(0.18, 3.92),
            rng.range(-24.0, 24.0),
        );
        let r = rng.range(0.011, 0.035);
        motes.bud(
            p,
            Vec3::splat(r),
            rng.pick(&[0x9f_ff_f6, 0xed_ff_8c, IVORY]),
        );
    }
    draw.sparkle(
        motes,
        Drift {
            speed: 0.74,
            swing: Vec3::new(0.09, 0.3, 0.21),
            spin: 0.0,
            origin: Vec3::ZERO,
        },
    );
}

fn sanctuary(draw: &mut Painter, rng: &mut Scatter) {
    let mut stones = Patch::default();
    stones.band(Vec3::ZERO, 0.0, 6.14, 16, 0x6a_6e_63);
    for i in 0..36 {
        let v = radial(i, 36);
        let next = radial((i + 1) % 36, 36);
        for j in 0..5 {
            let inside = 1.75 + j as f32 * 0.84;
            let outside = inside + 0.81;
            let c = Vec3::Y * 0.01;
            let a = v.lerp(next, 0.02);
            let b = next.lerp(v, 0.02);
            stones.quad(
                c + a * inside,
                c + a * outside,
                c + b * outside,
                c + b * inside,
                rng.pick(&[0x8a_96_94, 0x7d_90_90, 0x73_90_92]),
            );
        }
    }
    for r in [1.71, 2.44, 4.62, 4.83, 5.94] {
        stones.band(Vec3::Y * 0.016, r, r + 0.066, 96, GOLD);
    }
    stones.band(Vec3::Y * 0.013, 0.0, 1.7, 64, TEAL);
    draw.detail(stones, Vec3::new(0.0, 0.0, -14.0));

    for s in [-1.0, 1.0] {
        for z in RUIN_ROWS {
            let p = Vec3::new(s * 5.1, 0.0, z);
            draw.landmark(Landmark::Ruin, p, -s * rng.range(0.25, 1.5));
        }
    }
}

pub(super) fn paint(draw: &mut Painter) {
    let mut rng = Scatter(0x5cf1_9537);
    earth(draw, &mut rng);
    for sign in [-1.0, 1.0] {
        for row in ROWS {
            grove(draw, Vec3::new(COPSE_X * sign, 0.0, row), &mut rng);
        }
        let mut rim = Patch::default();
        // The south and east borders are between the lens and the player.
        // Leave the entire walkable square visible even at z=24: the tallest
        // southern tree is 7.34 m, below the sight line at z=32.2 (7.99 m).
        let (east, south, height) = if sign > 0.0 {
            (3.75, 6.6, 0.64)
        } else {
            (0.0, 0.0, 1.0)
        };
        for j in -13..14 {
            let at = Vec3::new(sign * rng.range(25.5, 28.5) + east, 0.0, j as f32 * 2.9);
            pine(&mut rim, at, rng.range(0.95, 1.62), &mut rng);
            let at = Vec3::new(j as f32 * 2.62, 0.0, sign * rng.range(25.6, 28.5) + south);
            pine(&mut rim, at, rng.range(1.15, 1.8) * height, &mut rng);
        }
        draw.detail(rim, Vec3::ZERO);
    }
    clearing(draw, &mut rng);
    sanctuary(draw, &mut rng);
}

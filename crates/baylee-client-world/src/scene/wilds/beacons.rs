//! An observatory and a sun temple on opposite sides of the pass.
//! The pole star and sun wheel share the axle and accessibility controls
//! of the windmill. Only the two clock faces are animated geometry.

use super::{GOLD, Mechanism, Painter, Patch, Zone, radial};
use bevy::prelude::*;

const AZURE: u32 = 0x24_5c_84;
const BRASS: u32 = 0xe9_a7_40;
const JADE: u32 = 0x1a_8e_8d;
const SNOW: u32 = 0xda_f4_ff;
const LAPIS: u32 = 0x1b_31_58;

pub(super) fn mount(draw: &mut Painter, zone: Zone, at: Vec3, radius: f32) {
    let north = zone == Zone::Frost;
    let (tower, hub) = if north { observatory() } else { temple() };
    let mechanism = Mechanism {
        tower,
        rotor: dial(north),
        hub,
        height: 7.6,
        speed: if north { -0.21 } else { 0.32 },
        radius: 3.2,
    };
    mechanism.mount(draw, at, radius);
    let lamp = Quat::from_rotation_y(0.31) * (hub + Vec3::Z * 1.33);
    draw.commands.spawn((
        ChildOf(draw.parent),
        PointLight {
            color: if north {
                Color::srgb(0.34, 0.94, 1.)
            } else {
                Color::srgb(1., 0.63, 0.21)
            },
            intensity: 270_000.,
            range: 8.6,
            radius: 1.15,
            ..default()
        },
        Transform::from_translation(at + lamp * (radius / 3.2)),
    ));
}

fn dial(north: bool) -> Patch {
    let mut art = Patch::default();
    let jewel = if north { 0x63_ff_f5 } else { 0xff_7f_28 };
    let rim = if north { SNOW } else { BRASS };
    for edge in [0.54, 1.25] {
        for j in 0..36 {
            let from = radial(j, 36).xzy() * edge;
            let to = radial(j + 1, 36).xzy() * edge;
            art.stem(
                from,
                to,
                0.038,
                0.038,
                5,
                if j % 3 == 0 { rim } else { GOLD },
            );
        }
    }
    let count = if north { 8 } else { 18 };
    for i in 0..count {
        let v = radial(i, count).xzy();
        let side = v.cross(Vec3::Z);
        let height = if north && i % 2 == 0 { 1.79 } else { 1.47 };
        let shoulder = v * 0.83;
        let width = side * if north { 0.19 } else { 0.10 };
        let crest = shoulder + Vec3::Z * 0.175;
        let foot = v * 0.21;
        let tip = v * height + if north { Vec3::ZERO } else { side * 0.19 };
        art.tri(foot, shoulder - width, crest, BRASS);
        art.tri(foot, crest, shoulder + width, GOLD);
        art.tri(shoulder - width, tip, crest, rim);
        art.tri(
            shoulder + width,
            crest,
            tip,
            if north { AZURE } else { 0xe8_62_1f },
        );
        art.bud(v * 1.25 + Vec3::Z * 0.072, Vec3::splat(0.085), jewel);
    }
    art.stem(-Vec3::Z * 0.31, Vec3::Z * 0.2, 0.28, 0.36, 16, GOLD);
    art.bud(Vec3::Z * 0.2, Vec3::new(0.34, 0.34, 0.23), jewel);
    art
}

fn observatory() -> (Patch, Vec3) {
    let mut art = Patch::default();
    let up = Vec3::Y;
    for (y, rise, radius, paint) in [
        (-0.08, 0.42, 3., 0x52_6b_83),
        (0.34, 0.11, 3.02, SNOW),
        (0.45, 0.34, 2.52, AZURE),
        (0.79, 0.12, 2.56, BRASS),
        (0.91, 0.19, 2.49, SNOW),
        (1.1, 2.09, 1.81, LAPIS),
        (3.19, 0.14, 2., GOLD),
        (3.33, 0.22, 2.06, SNOW),
    ] {
        art.column(up * y, rise, radius, 16, paint);
    }
    // Radial fluting and tall lancet windows inlaid in the drum.
    for i in 0..16 {
        let v = radial(i, 16);
        let side = up.cross(v);
        let lower = v * 2.45 + up * 0.73;
        let upper = v * 1.88 + up * 3.22;
        art.stem(lower, upper, 0.16, 0.085, 6, AZURE);
        let dir = radial(i * 2 + 1, 32);
        let p = dir * 1.81 + up * 1.47;
        let w = side * 0.17;
        let h = up * 1.07;
        art.quad(p - w, p + w, p + w + h, p - w + h, 0x55_ca_df);
        art.tri(p - w + h, p + w + h, p + 1.39 * h, SNOW);
        if i % 2 == 0 {
            art.stem(lower, lower + up * 1.4, 0.21, 0.073, 6, 0x65_bd_d7);
            art.bud(lower + up * 1.41, Vec3::splat(0.12), GOLD);
        }
    }
    let centre = up * 3.55;
    for j in 0..6 {
        let (a, b) = ((j as f32) * 0.24, (j + 1) as f32 * 0.24);
        let ring = |i, t: f32| centre + radial(i, 24) * (1.85 * t.cos()) + up * (1.6 * t.sin());
        for i in 0..24 {
            let colour = if j >= 4 {
                SNOW
            } else if i % 2 == 0 {
                AZURE
            } else {
                LAPIS
            };
            art.quad(
                ring(i, a),
                ring(i + 1, a),
                ring(i + 1, b),
                ring(i, b),
                colour,
            );
            if i % 3 == 0 {
                art.stem(ring(i, a), ring(i, b), 0.047, 0.047, 4, BRASS);
            }
        }
    }
    art.column(up * 5., 0.42, 0.29, 12, BRASS);
    let hub = Vec3::new(0., 5.57, 0.47);
    art.stem(up * 5.31, hub, 0.13, 0.14, 8, AZURE);
    (art, hub)
}

fn temple() -> (Patch, Vec3) {
    let mut art = Patch::default();
    let up = Vec3::Y;
    let stone = 0xdb_87_48;
    let sand = 0xfd_c8_7b;
    for j in 0..6 {
        let step = j as f32;
        let span = 4.65 - step * 0.23;
        art.block(
            up * (step * 0.225 + 0.07),
            Vec3::new(span, 0.23, span * 0.9),
            if j % 2 == 0 { stone } else { sand },
        );
    }
    for side in [-1., 1.] {
        for back in [-1., 1.] {
            let root = Vec3::new(side * 1.56, 1.29, back * 1.1);
            art.stem(root, root + up * 3.35, 0.37, 0.26, 8, stone);
            for (height, dye) in [
                (0., sand),
                (0.14, JADE),
                (0.28, GOLD),
                (2.84, JADE),
                (2.98, GOLD),
                (3.12, sand),
            ] {
                art.column(root + up * height, 0.14, 0.38, 8, dye);
            }
            art.stem(root + up * 3.24, root + up * 4.04, 0.4, 0.07, 8, BRASS);
        }
        let p = Vec3::new(side * 0.81, 1.29, 0.23);
        art.stem(p, p + up * 2.15, 0.36, 0.29, 8, 0xb7_4a_2d);
        art.bud(p + up * 2.17, Vec3::splat(0.32), JADE);
    }
    // Catenary silk awning with a contrasting triangular hem.
    for i in 0..16 {
        let point = |k: u32| {
            let x = k as f32 / 8. - 1.;
            Vec3::new(1.68 * x, 3.89 + 0.52 * x * x, 0.)
        };
        let a = point(i);
        let b = point(i + 1);
        let side = Vec3::Z * 1.26;
        let dye = if i % 4 < 2 { JADE } else { 0x31_5c_80 };
        art.quad(a - side, a + side, b + side, b - side, dye);
        art.tri(
            a + side,
            b + side,
            (a + b) * 0.5 + side - 0.31 * up,
            if i % 2 == 0 { GOLD } else { sand },
        );
    }
    let hub = Vec3::new(0., 5.72, 0.42);
    art.stem(up * 1.29, up * 5.77, 0.21, 0.095, 8, GOLD);
    art.stem(up * 5.72, hub, 0.15, 0.15, 8, JADE);
    (art, hub)
}

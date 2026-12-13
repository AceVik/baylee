//! The head is modelled about the line between the eyes. A separate mesh
//! compresses to a blink about that line without moving the brows or muzzle.

use bevy::prelude::*;

use super::SIDES;
use super::palette::{Paint, Palette};
use super::sculpt::Sculpt;

pub(super) fn head(p: &Palette) -> Sculpt {
    let mut m = Sculpt::default();
    // A little more width at the temples and a round taper to the chin.
    m.profile(
        p.skin,
        &[
            [-22., 3., 5., 5.],
            [-21., 9., 10., 4.5],
            [-17., 15., 15., 3.],
            [-11., 20., 18., 1.],
            [-5., 22.8, 19.5, 0.],
            [1., 23., 20., 0.],
            [9., 23.2, 20.7, -0.5],
            [16., 21.3, 19.8, -1.],
            [21., 15., 14.9, -1.],
            [24., 7., 8., -1.],
        ],
    );
    if p.feline {
        muzzle(&mut m, p);
    } else {
        smile(&mut m, p);
    }
    for s in SIDES {
        if p.feline {
            ear(&mut m, p, s);
        } else {
            let at = vec3(s * 22., -4., 0.);
            m.bead(p.skin, at, vec3(4., 6.5, 4.));
            m.bead(
                p.skin.tone(0.58),
                at + vec3(s * 1.3, 0., 2.4),
                vec3(2.2, 3.8, 1.8),
            );
            m.bead(p.gold, at + vec3(s * 1.7, -5., 2.), Vec3::splat(1.6));
            m.bead(p.jewel, at + vec3(s * 1.7, -7.3, 2.), vec3(1., 1.9, 1.));
        }
        m.sweep(
            p.hair.tone(0.45),
            0.65,
            &[
                (vec3(s * 3.9, 7.2, 19.7), 0.65),
                (vec3(s * 8., 8.6, 18.5), 1.25),
                (vec3(s * 12.5, 8.5, 16.7), 1.05),
                (vec3(s * 15., 7.8, 15.1), 0.18),
            ],
        );
    }
    m
}

pub(super) fn eyes(p: &Palette) -> Sculpt {
    let mut m = Sculpt::default();
    for s in SIDES {
        let turn = Quat::from_rotation_y(s * 0.34);
        let at = vec3(s * 9.4, 0., 17.95);
        let lens = vec3(1., 1., 0.56);
        let mut layer = |color, offset: Vec3, size| {
            m.oval(color, at + turn * (lens * offset), lens * size, turn);
        };
        layer(p.ink, vec3(0., 0.55, 0.1), vec3(6., 6.15, 2.65));
        layer(
            Paint::from([255, 246, 225]),
            vec3(0., -0.26, 0.85),
            vec3(5.45, 5.48, 2.65),
        );
        let iris = -s * 0.6;
        layer(p.ink, vec3(iris, 0., 2.1), vec3(4.35, 5.19, 1.73));
        layer(p.eye, vec3(iris, -0.16, 2.8), vec3(3.88, 4.67, 1.44));
        let pupil = if p.feline { 1.45 } else { 2.6 };
        layer(
            p.ink.tone(0.23),
            vec3(iris, 0.3, 3.65),
            vec3(pupil, 3.85, 0.99),
        );
        layer(
            Paint::from([255; 3]),
            vec3(iris - 1.28, 2.25, 4.24),
            Vec3::splat(1.05),
        );
        layer(
            p.eye.mix(p.ivory, 0.6),
            vec3(iris + 1.42, -2.54, 4.09),
            Vec3::splat(0.55),
        );
    }
    m
}

fn smile(m: &mut Sculpt, p: &Palette) {
    let warm = p.skin.mix(Paint::from([205, 79, 58]), 0.23);
    m.bead(warm, vec3(0., -6.3, 19.3), vec3(2.6, 2.1, 2.8));
    let lip = p.skin.tone(0.33).mix(p.ink, 0.56);
    m.sweep(
        lip,
        1.,
        &[
            (vec3(-5.4, -11.9, 18.3), 0.3),
            (vec3(-2.6, -13.1, 18.6), 0.65),
            (vec3(0., -13.4, 18.65), 0.67),
            (vec3(3., -13., 18.5), 0.57),
            (vec3(5.5, -11.6, 18.3), 0.25),
        ],
    );
    for s in SIDES {
        let yaw = Quat::from_rotation_y(s * 0.57);
        let cheek = vec3(s * 12.4, -7.4, 15.12);
        m.oval(warm, cheek, vec3(4., 1.65, 0.44), yaw);
        for (x, y) in [(-1.5, 0.34), (0., -0.7), (1.45, 0.5)] {
            m.bead(
                p.skin.tone(0.45),
                cheek + yaw * vec3(x * s, y, 0.62),
                Vec3::splat(0.34),
            );
        }
    }
}

fn muzzle(m: &mut Sculpt, p: &Palette) {
    let cream = p.ivory.mix(p.skin, 0.37);
    m.bead(cream, vec3(0., -15., 15.9), vec3(8.7, 5.5, 4.7));
    for s in SIDES {
        m.bead(cream, vec3(s * 4., -10.7, 18.8), vec3(6.7, 5.1, 5.9));
        for (x, y) in [(5., -10.), (7.4, -11.6), (5.1, -12.7)] {
            m.bead(
                p.skin.tone(0.35),
                vec3(s * x, y, 24.7 - (x - 5.) * 0.46),
                Vec3::splat(0.45),
            );
        }
        for y in [-4., -8.7] {
            m.sweep(
                p.skin.tone(0.48),
                0.6,
                &[
                    (vec3(s * 13.8, y - 2., 14.65), 0.3),
                    (vec3(s * 17.1, y - 0.3, 12.2), 1.43),
                    (vec3(s * 20.8, y + 1.5, 8.), 1.9),
                ],
            );
        }
        m.sweep(
            p.skin,
            0.85,
            &[
                (vec3(s * 14., -11.5, 1.), 4.5),
                (vec3(s * 20., -9., 1.), 6.8),
                (vec3(s * 26., -6., 0.), 0.2),
            ],
        );
    }
    m.profile(
        p.ink,
        &[
            [-9.6, 0.6, 1., 23.55],
            [-6.6, 3.45, 2., 23.3],
            [-5.6, 2.3, 1.2, 23.],
        ],
    );
    m.bead(
        Paint::from([255, 151, 139]),
        vec3(0., -6.4, 24.96),
        vec3(1.94, 0.74, 0.48),
    );
    m.cord(p.ink, 0.44, vec3(0., -9., 23.9), vec3(0., -12., 23.67));
}

fn ear(m: &mut Sculpt, p: &Palette, s: f32) {
    let tilt = Quat::from_rotation_z(-s * 0.25);
    let at = vec3(s * 16., 18., -1.3);
    for (size, offset, color) in [
        (1., 0., p.skin.tone(0.84)),
        (0.7, 3.7, p.ivory.mix(p.skin, 0.33)),
        (0.54, 5.2, Paint::from([210, 111, 101])),
    ] {
        let center = at + vec3(0., 0., offset);
        let rows = [
            (-5., 10., 6.),
            (0., 11.6, 7.6),
            (7., 8.4, 5.45),
            (15., 4., 2.92),
            (19., 1.7, 1.17),
        ];
        let up = tilt * Vec3::Y * size;
        m.rings(
            10,
            rows.len(),
            center - up * 5.,
            center + up * 20.,
            color,
            |i, a| {
                let (height, width, depth) = rows[i];
                center + tilt * vec3(a.sin() * width, height, a.cos() * depth) * size
            },
        );
    }
}

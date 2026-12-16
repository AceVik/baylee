//! Long styles keep their roots inside the scalp. A shared tie anchors both
//! moving halves of the ponytail so the ribbons can drift apart at the tips.

use super::{Gender, Palette, SIDES, Sculpt};
use bevy::prelude::*;
use std::f32::consts::PI;

pub(super) fn anchor(gender: Gender) -> Vec3 {
    if gender == Gender::Feminine {
        vec3(0., 19., -21.)
    } else {
        vec3(0., 3., -25.)
    }
}

pub(super) fn tie(m: &mut Sculpt, p: &Palette) {
    let root = anchor(p.gender);
    m.bead(p.hair.tone(0.78), root + Vec3::Z * 4., vec3(10., 10., 10.));
    m.bead(p.cloth, root, vec3(9.4, 9., 5.3));
    m.bead(p.gold, root - Vec3::Z * 2.4, vec3(9.6, 9.3, 1.8));
    for s in SIDES {
        let tip = if p.gender == Gender::Feminine {
            -16.
        } else {
            -2.
        };
        m.lock(
            p.hair,
            0.82,
            &[
                (vec3(s * 10., 19., 8.), 4.),
                (vec3(s * 17., 15., 12.), 4.7),
                (vec3(s * 21., 6., 11.), 3.8),
                (vec3(s * 22., 1., 10.), 2.1),
                (vec3(s * 19., tip, 13.), 0.22),
            ],
        );
    }
}

pub(super) fn tail(m: &mut Sculpt, p: &Palette, s: f32) {
    let root = anchor(p.gender);
    let high = p.gender == Gender::Feminine;
    for i in 0..4_u8 {
        let f = f32::from(i);
        let lift = if high { 14. - 2. * f } else { 4. - f };
        let length = if high { 66. - 4. * f } else { 39. - 3. * f };
        let spread = 1.5 + 2.8 * f;
        let at = |x, y, z| root + vec3(s * x, y, z);
        m.lock(
            p.hair.tone(0.75 + 0.13 * f),
            0.9,
            &[
                (at(1. + f, 0., 0.), 2.8),
                (at(spread * 0.65, lift * 0.64, -6.), 4.9),
                (at(spread, lift, -15.), 5.6),
                (at(spread * 1.25, lift - 9., -21. + f), 5.9),
                (at(spread, -length * 0.44, -19. + f), 5.4),
                (at(spread * 0.8, -length * 0.81, -18. - f), 3.7),
                (at(spread + 4., -length, -24. - f), 0.23),
            ],
        );
    }
}

pub(super) fn part(m: &mut Sculpt, p: &Palette) {
    let center = p.gender == Gender::Feminine;
    let split = if center { 0. } else { -8. };
    for s in SIDES {
        for i in 0..3_u8 {
            let f = f32::from(i);
            let z = 14. - f * 9.;
            m.lock(
                p.hair.tone(1.09 - f * 0.13),
                0.91,
                &[
                    (vec3(split, 21., z * 0.8), 2.7),
                    (vec3(split + s * 8., 24. + f, z), 5.4),
                    (vec3(s * 16., 19. + f, z + 1.), 6.2),
                    (vec3(s * 21., 12., z), 5.6),
                    (vec3(s * 19., 5., z), 0.25),
                ],
            );
        }
    }
}

pub(super) fn waves(m: &mut Sculpt, p: &Palette, side: f32) {
    let long = p.gender == Gender::Feminine;
    for i in 0..5_u8 {
        let f = f32::from(i);
        let a = 0.2 + 0.42 * f;
        let (s, c) = a.sin_cos();
        let length = if long { 74. - 4.1 * f } else { 42. - 2.6 * f };
        let path: [_; 10] = std::array::from_fn(|j| {
            let t = j as f32 / 9.;
            let (wave, bend) = (t * 3.1 * PI + 0.65 * f).sin_cos();
            let spread = 18. + 10. * (3. * t).min(1.) + 3.4 * wave;
            let back = if long { 17. * t * t } else { 3.5 * t };
            let point = vec3(
                side * (spread * s + 2.7 * bend * c),
                14. - length * t,
                -spread * c + 2.7 * bend * s - back,
            );
            (point, 7.1 - 6.9 * t.powi(4))
        });
        m.lock(p.hair.tone(0.94 + 0.14 * (2.6 * f).sin()), 0.92, &path);
    }
}

pub(super) fn tendril(m: &mut Sculpt, p: &Palette, s: f32) {
    let wreath = p.gender == Gender::Feminine;
    let z = if wreath { 9. } else { -13. };
    let end = if wreath { -26. } else { -15. };
    m.lock(
        p.hair,
        0.92,
        &[
            (vec3(16. * s, 13., z), 4.),
            (vec3(21. * s, 8., z + 1.), 4.4),
            (vec3(23. * s, -4., z + 3.), 3.6),
            (vec3(20. * s, 0.74 * end, z + 5.), 2.),
            (vec3(22. * s, end, z + 8.), 0.22),
        ],
    );
}

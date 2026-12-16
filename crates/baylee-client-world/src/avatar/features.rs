//! Ears, whiskers and facial hair. The original twin braids remain the
//! default for dwarves.

mod grooming;
pub(super) use grooming::{beard, stubble};

use baylee_world_protocol::People;
use bevy::prelude::*;

use super::SIDES;
use super::palette::{Paint, Palette};
use super::sculpt::Sculpt;

pub(super) fn ear(m: &mut Sculpt, p: &Palette, s: f32) {
    if p.feline {
        cat_ear(m, p, s);
        return;
    }
    let elven = p.people == People::Elf;
    let tip = if elven {
        vec3(42. * s, 12.5, -12.)
    } else {
        vec3(24. * s, 2., -2.)
    };
    let root = vec3(s * 21., -5., 0.);
    let at = |t: f32| root.lerp(tip, t);
    let rim = [
        (root - Vec3::Y * 2.8, 1.4),
        (root, 3.2),
        (at(0.32), 4.),
        (at(0.66), if elven { 2.66 } else { 3.53 }),
        (tip, if elven { 0.26 } else { 1.92 }),
    ];
    m.sweep(p.skin, 0.72, &rim);
    let inner = p.skin.tone(0.49).mix(Paint::from([160, 62, 44]), 0.21);
    m.sweep(
        inner,
        0.54,
        &[
            (root + vec3(1.3 * s, 0., 1.9), 0.54),
            (at(0.3) + vec3(1.42 * s, 0., 2.2), 1.76),
            (at(0.64) + vec3(s, 0., 1.82), 1.4),
            (at(0.91) + vec3(s * 0.2, 0., 0.66), 0.17),
        ],
    );
    if elven {
        for t in [0.43, 0.55] {
            m.cord(
                p.gold,
                0.59,
                at(t) - Vec3::Y * 3.8,
                at(t) + vec3(s * 1.41, 2.7, 3.3),
            );
        }
    }
    let stud = root + vec3(s * 1.38, -1.65, 1.78);
    m.bead(p.gold, stud, Vec3::splat(1.24));
    m.cord(p.gold, 0.38, stud, stud - Vec3::Y * 3.);
    m.bead(p.jewel, stud - Vec3::Y * 3.1, vec3(0.91, 1.63, 0.83));
}

fn cat_ear(m: &mut Sculpt, p: &Palette, s: f32) {
    let tilt = Quat::from_rotation_z(-s * 0.32);
    let at = vec3(s * 16., 18., -1.3);
    for (size, offset, color) in [
        (1., 0., p.skin.tone(0.65)),
        (0.77, 3.7, p.ivory.mix(p.skin, 0.33)),
        (0.57, 5.2, Paint::from([147, 74, 69])),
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
    for i in [0., 2., 4.] {
        m.sweep(
            p.ink.mix(p.skin, 0.19),
            0.6,
            &[
                (at + tilt * vec3(i, 12., 0.), 1.65),
                (at + tilt * vec3(i, 17. - i, 0.), 1.26),
                (at + tilt * vec3(1.3 * i + 1., 25. - i * 1.9, 0.), 0.09),
            ],
        );
    }
}

pub(super) fn muzzle(m: &mut Sculpt, p: &Palette) {
    let cream = p.ivory.mix(p.skin, 0.42);
    m.bead(cream, vec3(0., -16.3, 17.5), vec3(7.7, 4.9, 5.7));
    for s in SIDES {
        m.bead(cream, vec3(s * 4., -12.1, 19.8), vec3(6.7, 4.4, 5.9));
        for (i, y) in [-10.9, -12.3, -13.7].into_iter().enumerate() {
            let x = 7. - i as f32 * 0.63;
            m.sweep(
                cream.tone(1.26),
                0.9,
                &[
                    (vec3(s * x, y, 24.), 0.18),
                    (vec3(s * 15., y + 1.4, 26.), 0.12),
                    (vec3(s * 24., y - 0.6 * i as f32, 27.), 0.04),
                ],
            );
        }
        for y in [-5., -9.] {
            m.sweep(
                p.skin.tone(0.36),
                0.71,
                &[
                    (vec3(s * 12.8, y - 2., 15.9), 0.23),
                    (vec3(s * 16., y - 0.3, 13.), 1.22),
                    (vec3(s * 19., y + 1.7, 8.), 1.55),
                ],
            );
            m.sweep(
                p.skin,
                0.81,
                &[
                    (vec3(s * 14., y - 3., 1.), 4.5),
                    (vec3(s * 19., y, 1.), 5.3),
                    (vec3(s * 27., y + 6., 0.), 0.18),
                ],
            );
        }
    }
    m.profile(
        p.skin,
        &[
            [-9.3, 4., 3., 22.],
            [-6.6, 4.55, 3.2, 21.3],
            [-2.7, 3.04, 2.67, 19.9],
            [2., 3., 1.5, 18.9],
        ],
    );
    m.profile(
        p.ink,
        &[
            [-11.6, 0.6, 1., 25.35],
            [-8.7, 3.8, 2., 24.9],
            [-7.6, 3.1, 1.52, 24.86],
        ],
    );
    m.cord(p.ink, 0.35, vec3(0., -10., 25.65), vec3(0., -14.6, 24.12));
}

fn braids(m: &mut Sculpt, p: &Palette) {
    for s in SIDES {
        for i in 0..5_u8 {
            let f = f32::from(i);
            let start = vec3(s * (3. + 4.3 * f), -16.5 + f * 2.6, 18.6 - 0.92 * f * f);
            let base = vec3(s * (2.5 + 2.8 * f), -24. + f * 1.8, 22. - 0.39 * f * f);
            m.sweep(
                p.hair.tone(0.63 + 0.12 * f),
                1.,
                &[
                    (start, 3.8),
                    (base, 5.2),
                    (vec3(s * (4. + 1.9 * f), -33. + 1.6 * f, 25. - f), 4.29),
                    (vec3(s * (6. + f), -40. + 1.9 * f, 25. - 0.6 * f), 0.27),
                ],
            );
        }
        let tie = vec3(s * 5.85, -40.4, 28.5);
        // Twin ropes leave the cheek, alternate over and under, then draw
        // together inside the metal band. Mirror the twist on the other side.
        let cheek = vec3(13.4 * s, -17.8, 17.);
        for strand in SIDES {
            let braid: [_; 15] = std::array::from_fn(|i| {
                let t = i as f32 / 14.;
                let (across, forward) = (t * std::f32::consts::TAU * 2.).sin_cos();
                let centre = cheek.lerp(tie, t) + Vec3::Z * (15. * t * (1. - t));
                let twist = vec3(across * s, -0.34 * across, forward) * strand;
                let radius = 2.67 - 1.05 * t.powi(3);
                (centre + twist * (radius - 0.33), radius)
            });
            m.lock(p.hair.tone(1.04 + 0.13 * strand), 0.95, &braid);
        }
        m.cord(p.gold, 3.87, tie - Vec3::Y * 2., tie + Vec3::Y * 2.);
        m.cord(p.leather, 4., tie - Vec3::Y * 0.67, tie + Vec3::Y * 0.67);
        m.lock(
            p.hair,
            0.86,
            &[
                (tie, 2.68),
                (tie - Vec3::Y * 5., 3.53),
                (tie + vec3(s * 1.94, -10., 1.8), 0.3),
            ],
        );
        m.lock(
            p.hair.tone(1.25),
            0.93,
            &[
                (vec3(0., -11.9, 21.), 1.64),
                (vec3(s * 5., -12.8, 22.), 3.61),
                (vec3(s * 10., -15., 21.), 3.2),
                (vec3(s * 15., -15.5, 19.), 1.89),
                (vec3(s * 19., -12., 18.), 0.26),
            ],
        );
    }
}

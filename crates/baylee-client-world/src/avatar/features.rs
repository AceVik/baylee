//! Ears, whiskers and facial hair. The original twin braids remain the
//! default for dwarves.

mod fox;
mod fur;
mod grooming;
pub(super) use fox::brush;
pub(super) use fur::ear_root;
pub(super) use grooming::{beard, stubble};

use baylee_world_protocol::People;
use bevy::prelude::*;

use super::SIDES;
use super::palette::{Paint, Palette};
use super::sculpt::Sculpt;

pub(super) fn ear(m: &mut Sculpt, p: &Palette, s: f32) {
    if p.people == People::Foxfolk {
        fox::ear(m, p, s);
        return;
    }
    if p.feline {
        fur::ear(m, p, s);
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

pub(super) fn muzzle(m: &mut Sculpt, p: &Palette) {
    if p.people == People::Foxfolk {
        fox::muzzle(m, p);
    } else {
        fur::muzzle(m, p);
    }
}

fn braids(m: &mut Sculpt, p: &Palette) {
    let jaw = p.sculpt.width_scale(-18.);
    let mouth = 1. + 0.19 * p.sculpt.mouth_width;
    let nose = 1. + 0.24 * p.sculpt.nose_width;
    let lift = 0.23 * p.sculpt.lip_fullness;
    for s in SIDES {
        // Fit each root to its own skull row. From the chin down the
        // ropes hang together, keeping the bands round and the knots tight.
        let at = |x, y: f32, z| {
            vec3(
                s * x * p.sculpt.width_scale(y.max(-18.)),
                p.sculpt.chin_y(y),
                z,
            )
        };
        for i in 0..5_u8 {
            let f = f32::from(i);
            let start = at(
                3. + 4.3 * f,
                -16.5 + f * 2.6,
                18.6 - 0.92 * f * f + 0.17 * f * p.sculpt.cheekbones,
            );
            let base = at(2.5 + 2.8 * f, -24. + f * 1.8, 22. - 0.39 * f * f);
            m.sweep(
                p.hair.tone(0.63 + 0.12 * f),
                1.,
                &[
                    (start, 3.8),
                    (base, 5.2),
                    (at(4. + 1.9 * f, -33. + 1.6 * f, 25. - f), 4.29),
                    (at(6. + f, -40. + 1.9 * f, 25. - 0.6 * f), 0.27),
                ],
            );
        }
        let tie = at(5.85, -40.4, 28.5);
        // Twin ropes leave the cheek, alternate over and under, then draw
        // together inside the metal band. Mirror the twist on the other side.
        let cheek = at(13.4, -17.8, 17.);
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
                (
                    vec3(0., -11.9 - 0.54 * p.sculpt.nose_length, 21. + lift),
                    1.64,
                ),
                (vec3(s * 5. * nose, -12.8 + lift, 22. + lift), 3.61),
                (vec3(s * 10. * mouth, -15., 21. + lift), 3.2),
                (at(15., -15.5, 19.), 1.89),
                (vec3(s * 19. * jaw, -12., 18.), 0.26),
            ],
        );
    }
}

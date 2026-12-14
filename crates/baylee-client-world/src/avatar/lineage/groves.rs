//! A solar aureole, branched crown and ribbed horns. All three are
//! anatomical and remain visible when a hat replaces the actor's hair.

use super::{Avatar, Paint, Palette, SIDES, Sculpt, Species, face, flight::feather, hair};
use bevy::prelude::*;
use std::f32::consts::TAU;

pub(super) fn head(p: &Palette, avatar: Avatar, bare: bool) -> (Sculpt, Sculpt) {
    let mut skull = face::head(p);
    if bare {
        hair::dress(&mut skull, p, avatar.appearance.style, None);
    }
    let accent = match avatar.costume.species {
        Species::Angel => {
            aureole(&mut skull, p);
            p.gold.tone(1.48)
        }
        Species::Demon => {
            horns(&mut skull, p);
            p.ink
        }
        _ => {
            branches(&mut skull, p);
            p.skin.tone(0.39)
        }
    };
    for side in SIDES {
        let line = |x, y, z| vec3(x * side, y, z);
        skull.sweep(
            accent,
            0.68,
            &[
                (line(9.2, -2.2, 17.9), 0.35),
                (line(12., -3.4, 17.4), 1.05),
                (line(13.7, -5.8, 15.9), 0.74),
                (line(12.1, -9.1, 15.7), 0.16),
            ],
        );
        if bare {
            skull.bead(accent, line(1.17, 7.1, 20.25), vec3(0.78, 1.72, 0.45));
        }
    }
    (skull, face::eyes(p))
}

fn aureole(m: &mut Sculpt, p: &Palette) {
    let light = Paint::from([255, 227, 147]);
    let rim = Paint::from([228, 163, 63]);
    let near = |angle: f32, radius: f32| {
        vec3(
            angle.sin() * radius,
            10. + angle.cos() * radius,
            -27. - 0.14 * angle.cos() * radius,
        )
    };
    for (radius, size, dye) in [(36., 1.72, rim), (36.2, 0.63, light), (41., 0.59, light)] {
        let path: [_; 49] = std::array::from_fn(|i| {
            let front = if size < 1. { 1.48 } else { 0. };
            (near(i as f32 * TAU / 48., radius) + Vec3::Z * front, size)
        });
        m.sweep(dye, 1., &path);
    }
    for i in 0..16_u8 {
        let angle = f32::from(i) * TAU / 16.;
        let length = if i % 4 == 0 {
            53.
        } else if i % 2 == 0 {
            47.
        } else {
            42.6
        };
        let gem = near(angle, 38.6);
        m.sweep(
            rim,
            0.71,
            &[
                (near(angle, 31.), 0.14),
                (gem, 2.64),
                (near(angle, length), 0.15),
            ],
        );
        m.bead(
            if i % 4 == 0 { p.jewel } else { light },
            gem + Vec3::Z * 1.72,
            Vec3::splat(1.59),
        );
    }
    for side in SIDES {
        for i in 0..4_u8 {
            let t = f32::from(i);
            let root = vec3(side * 20., -1. + 2.9 * t, 3.);
            let tip = vec3(side * (39. - 1.37 * t), 4. + t * 7., -7.);
            feather(m, [p.ivory.tone(1.23), rim], root, tip, 3.21);
        }
    }
}

fn horns(m: &mut Sculpt, p: &Palette) {
    let base = p.skin.mix(p.ink, 0.9);
    for side in SIDES {
        let path = |t: f32| {
            let arc = (std::f32::consts::PI * t).sin();
            vec3(
                side * (14. + 11. * t + 15. * arc),
                12. + 42. * t,
                12. - 13. * arc - t * 6.,
            )
        };
        let width = |t: f32| 8.3 * (1. - t * t) + 0.16;
        let shaft: [_; 15] = std::array::from_fn(|i| {
            let t = i as f32 / 14.;
            (path(t), width(t))
        });
        m.sweep(base, 0.96, &shaft);
        for i in 1..13_u8 {
            let t = f32::from(i) / 14.;
            let tint = if i == 4 || i == 8 {
                p.gold
            } else {
                base.tone(1.77)
            };
            m.sweep(
                tint,
                0.97,
                &[
                    (path(t - 0.018), width(t) + 0.36),
                    (path(t), width(t) + 0.79),
                    (path(t + 0.018), width(t) + 0.01),
                ],
            );
        }
        m.sweep(
            p.skin,
            0.67,
            &[
                (vec3(side * 20., -3., 1.1), 2.9),
                (vec3(side * 25., 0., -1.), 4.8),
                (vec3(side * 36., 6., -12.), 0.13),
            ],
        );
    }
}

fn branches(m: &mut Sculpt, p: &Palette) {
    let bark = Paint::from([104, 57, 34]).mix(p.hair, 0.16);
    let leaf = Paint::from([83, 145, 57]).mix(p.skin, 0.36);
    for side in SIDES {
        let at = |x, y, z| vec3(side * x, y, z);
        let bough = [
            (at(15., 8., 4.), 5.3),
            (at(26., 20., 2.), 4.6),
            (at(29., 32., -7.), 3.8),
            (at(43., 42., -12.), 2.7),
            (at(47., 55. + 4. * side, -18.), 0.28),
        ];
        m.lock(bark, 1., &bough);
        for (root, end, size) in [
            (bough[1].0, at(55., 24., -12.), 1.91),
            (bough[2].0, at(20., 53., -8.), 1.89),
            (bough[3].0, at(62., 49., -14.), 1.34),
            (bough[3].0, at(36., 61., -17.), 1.14),
        ] {
            let fork = root.lerp(end, 0.57) + at(1., -3., 5.);
            m.sweep(
                bark.tone(1.24),
                1.,
                &[(root, size), (fork, size * 0.74), (end, 0.18)],
            );
            for direction in SIDES {
                let tip = fork + at(9. * direction, 12., 3.5);
                feather(
                    m,
                    [leaf.tone(1.19 + direction * 0.26), p.gold],
                    fork,
                    tip,
                    4.28,
                );
                m.bead(
                    Paint::from([227, 79, 45]),
                    fork + at(direction * 1.6, -1.4, 1.4),
                    Vec3::splat(1.88),
                );
            }
        }
        for i in 0..6_u8 {
            let t = f32::from(i);
            let root = at(16. + 1.25 * t, 13. + 2.1 * t, 8. - 3.9 * t);
            let end = at(23. + 2.21 * t, -5. - 3.7 * t, 12. - 5.21 * t);
            feather(m, [leaf.tone(1.41 - t * 0.1), p.gold], root, end, 5.);
        }
    }
}

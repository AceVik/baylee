//! Interlocked chain, fish scales and forged plate use distinct surfaces.
//! Each has a dark return edge and a bright bevel to catch the overhead sun.
use super::{
    Coat, Palette, SIDES, Sculpt,
    coat::{braid, surface},
};
use bevy::prelude::*;
use std::f32::consts::TAU;

pub(super) fn forge(m: &mut Sculpt, p: &Palette, coat: Coat) {
    match coat {
        Coat::Mail => mail(m, p),
        Coat::Scale => scales(m, p),
        Coat::Sentinel | Coat::Cathedral => plate(m, p, coat == Coat::Cathedral),
        _ => unreachable!("only the armour cuts"),
    }
}

fn mail(m: &mut Sculpt, p: &Palette) {
    for row in 0..10_u8 {
        let y = 14. + f32::from(row) * 3.03;
        for col in 0..14_u8 {
            let theta = (f32::from(col) - 6.75) * 0.235 + f32::from(row % 2) * 0.118;
            m.painted_panel(7, |t| {
                let (side, rise) = (t * TAU).sin_cos();
                let light = 1.45 + rise * 0.96 + side * 0.37;
                [0.56, 1.].map(|size| {
                    let at = surface(
                        y + size * 2.15 * rise,
                        theta + size * side * 0.138,
                        1.32 + side * 0.38,
                    );
                    (at, p.steel.tone(light * size))
                })
            });
        }
    }
    for side in SIDES {
        let bottom = vec2(0.055 * side, 12.);
        let top = vec2(0.88 * side, 44.);
        braid(m, p.cloth, bottom, top, 0.147, 2.36);
        braid(m, p.gold, bottom, top, 0.027, 2.78);
    }
}

fn scales(m: &mut Sculpt, p: &Palette) {
    for row in 0..6_u8 {
        let y = 13. + f32::from(row) * 5.19;
        for col in 0..19_u8 {
            let theta = (f32::from(col) + f32::from(row % 2) * 0.5) * TAU / 19.;
            let enamel = p.steel.mix(p.cloth, 0.32 + 0.21 * (theta * 4. + y).cos());
            m.painted_panel(6, |t| {
                let skew = 2. * t - 1.;
                let angle = theta + skew * 0.181;
                let crest = 1. - skew.abs();
                let shade = 0.87 + crest * 0.91 - 0.52 * skew;
                [
                    (
                        surface(y - 1.6 * crest, angle, 2.1 + crest),
                        enamel.tone(shade),
                    ),
                    (surface(y + 7.6, angle, 0.85), enamel.tone(0.52)),
                ]
            });
            m.painted_panel(4, |t| {
                let skew = 2. * t - 1.;
                let angle = theta + skew * 0.181;
                let crest = 1. - skew.abs();
                let dye = if row % 3 == 0 {
                    p.gold
                } else {
                    enamel.tone(2.5)
                };
                let at = surface(y - 1.6 * crest, angle, 2.27 + crest);
                [(at, p.ink), (at + Vec3::Y * 0.76, dye)]
            });
        }
    }
}

fn plate(m: &mut Sculpt, p: &Palette, cathedral: bool) {
    let steel = p.steel.mix(p.cloth, if cathedral { 0.19 } else { 0.32 });
    for index in 0..3_u8 {
        let base = 13. + 4.68 * f32::from(index);
        m.painted_rings(
            32,
            4,
            Vec3::Y * base,
            Vec3::Y * (base + 6.),
            steel,
            |i, a| {
                let y = base + [0., 0.78, 1.45, 6.42][i] - 1.86 * a.cos().max(0.).powi(5);
                let light = 1.25 + 0.76 * (6. * a + 0.48).cos();
                let paint = [p.ink, p.gold, steel.tone(light), steel.tone(0.42)][i];
                (surface(y, a, [1.73, 2.27, 2., 0.64][i]), paint)
            },
        );
    }
    let rows = [
        (24., 1.7),
        (25., 2.6),
        (26., 2.48),
        (32., 2.8),
        (38., 2.2),
        (43., 1.4),
        (46., 0.98),
    ];
    m.painted_rings(
        40,
        rows.len(),
        Vec3::Y * 23.,
        Vec3::Y * 46.,
        steel,
        |i, a| {
            let (height, relief) = rows[i];
            let centre = a.cos().max(0.);
            let ridge = centre.powi(74) * 1.74 + 0.46 * (8. * a).cos();
            let drop = (46. - height) * 0.236 * centre.powi(6);
            let gleam = 1.22 + 0.68 * (5. * a + 0.44).cos() + 0.45 * (9. * a).cos();
            let tone = [0.35, 1., 0.61, 1.28, 1.45, 0.73, 0.54][i];
            let color = if i == 1 {
                p.gold
            } else {
                steel.tone(gleam * tone)
            };
            (surface(height - drop, a, relief + ridge), color)
        },
    );
    let ridge = |y, lift| (surface(y, 0., lift), 0.86);
    m.sweep(
        p.gold,
        0.63,
        &[
            ridge(19.2, 4.36),
            ridge(29., 5.12),
            ridge(36., 4.52),
            ridge(44., 3.66),
        ],
    );
    for side in SIDES {
        let point = |angle, y, depth| surface(y, side * angle, depth);
        for index in 0..if cathedral { 3 } else { 1 } {
            let step = index as f32 * 0.13;
            m.sweep(
                p.gold,
                0.64,
                &[
                    (point(0.068, 25. + 12. * step, 4.91), 0.44),
                    (point(0.42 + step, 30., 3.1), 0.86),
                    (point(0.57 + step, 39., 2.62), 0.8),
                    (point(0.97, 44., 1.71), 0.2),
                ],
            );
        }
        for i in 0..4_u8 {
            m.bead(
                p.gold,
                point(1.09, 28. + f32::from(i) * 4.1, 2.07),
                Vec3::splat(1.02),
            );
        }
    }
    if cathedral {
        let seal = vec3(0., 35., 19.);
        m.bead(p.gold, seal, vec3(4.09, 6.2, 1.88));
        m.bead(p.hem, seal + Vec3::Z, vec3(3.21, 5.2, 1.64));
        m.bead(p.jewel, seal + Vec3::Z * 1.81, vec3(2.41, 4.1, 1.39));
    }
}

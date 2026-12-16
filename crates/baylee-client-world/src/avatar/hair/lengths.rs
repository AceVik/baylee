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
    // A fan of neighbouring ribbons runs from a shallow part towards the
    // temples. Share the edge positions but give the edges different paint.
    let split = if p.gender == Gender::Feminine {
        -0.035
    } else {
        -0.29
    };
    for side in SIDES {
        for i in 0..23_u8 {
            m.painted_panel(10, |t| {
                SIDES.map(|edge| {
                    let f = f32::from(i) + 0.5 + 0.5 * edge * side;
                    let arc = (PI * t).sin();
                    let angle = split * (1. - t) + side * t * 1.32;
                    let (x, radius) = angle.sin_cos();
                    let (y, z) = (0.50 + f * 0.079 + t * 0.19).sin_cos();
                    let lift = 1. - (-12. * t).exp();
                    let ridge = (f * 2.34 + side).sin();
                    let breadth = 26. + arc * (2. + 0.6 * ridge);
                    let point = vec3(
                        x * breadth,
                        y * radius * (26. + 3.8 * lift + 0.62 * ridge) + 1.7 * arc,
                        z * radius * breadth - 1.5 + 2. * arc,
                    );
                    let gleam = lift * (0.72 + 0.22 * ridge + 0.22 * edge + 0.46 * arc);
                    (point, p.hair.tone(0.25 + gleam))
                })
            });
        }
    }
}

pub(super) fn waves(m: &mut Sculpt, p: &Palette, side: f32) {
    let long = p.gender == Gender::Feminine;
    // Keep a continuous outer surface around the nape, then turn the
    // leading edge back underneath itself to frame the cheek from the front.
    let sample = |f: f32, t: f32, offset: f32| {
        let u = (f / 22.).min(1.);
        let fold = (f - 22.).max(0.) * 0.25;
        let length = if long { 68. - 16. * u } else { 40. - 9. * u };
        let phase = (if long { 2.75 } else { 1.92 }) * PI * t + u * 3.8 + side * 0.38;
        let (wave, bend) = phase.sin_cos();
        let spread = 1. - (-10. * t).exp();
        let ridge = (f * 1.92 + t * 1.7).sin();
        let depth = 18. + 8.3 * spread + (2.2 * wave + 0.71 * ridge) * spread;
        let (s, c) = (2.065 * u - 0.035 + 0.065 * bend + 0.19 * (fold * PI).sin()).sin_cos();
        let r = depth - 7.2 * fold + offset;
        let behind = if long { 16. } else { 5. };
        let point = vec3(
            side * r * s,
            17. - length * t + t.powi(4) * (4.3 * ridge + 2.6 * bend),
            -r * c - behind * t * t,
        );
        let highlight = 0.19 * bend + 0.16 * ridge;
        (
            point,
            (0.94 + highlight - 0.31 * fold - 0.29 * t.powi(3)).max(0.39),
        )
    };
    for i in 0..26_u8 {
        m.painted_panel(13, |t| {
            SIDES.map(|edge| {
                let f = f32::from(i) + 0.5 - 0.5 * edge * side;
                let (point, shade) = sample(f, t, 0.);
                (point, p.hair.tone(shade + 0.18 * edge))
            })
        });
    }
    // Individual flyaways lift away from the face and taper at both ends.
    for i in 0..8_u8 {
        let f = f32::from(i);
        m.painted_panel(12, |t| {
            let arc = (PI * t).sin();
            let at = 16. + f * 1.15 + 0.66 * (8. * t + f).sin();
            SIDES.map(|edge| {
                let lane = at - edge * side * (0.04 + 0.27 * arc);
                let (point, shade) = sample(lane, t * (0.78 + 0.03 * f), 1.6 * arc);
                (
                    point,
                    p.hair.mix(p.ivory, 0.042 * arc).tone(shade + 0.28 * edge),
                )
            })
        });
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

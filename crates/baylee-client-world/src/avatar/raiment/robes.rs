//! The clothier's cuts, from undyed gathered linen to a star reader's silk.

use bevy::prelude::*;
use std::f32::consts::TAU;

use super::{
    Coat, Palette, SIDES, Sculpt,
    coat::{braid, surface},
};

pub(super) fn stitch(m: &mut Sculpt, p: &Palette, coat: Coat) {
    match coat {
        Coat::Linen => bodice(m, p),
        Coat::Pilgrim => rope(m, p),
        Coat::Oracle | Coat::Astral => {
            let sun = coat == Coat::Oracle;
            stole(m, p, sun);
            sash(m, p);
            if sun {
                sunburst(m, p);
            } else {
                stars(m, p);
            }
        }
        _ => unreachable!("only the cloth cuts have embroidery"),
    }
}

fn bodice(m: &mut Sculpt, p: &Palette) {
    for sign in SIDES {
        // The waistcoat opens into a V where the last laces cross.
        let seam = |t: f32| 0.107 + t.powi(3) * 0.61;
        for slice in 0..7_u8 {
            m.painted_panel(10, |t| {
                let y = 11. + 33. * t;
                let mut section = [slice, slice + 1].map(|index| {
                    let a = seam(t) + (1.53 - seam(t)) * f32::from(index) / 7.;
                    (surface(y, a * sign, 0.94), p.cloth.tone(1.41 - 0.46 * a))
                });
                if sign > 0. {
                    section.reverse();
                }
                section
            });
        }
        m.sweep(
            p.hem,
            0.87,
            &[
                (surface(11., sign * 0.11, 1.1), 0.88),
                (surface(24., sign * 0.15, 1.2), 0.88),
                (surface(32., sign * 0.27, 1.2), 0.88),
                (surface(39., sign * 0.47, 1.2), 1.2),
                (surface(44., sign * 0.72, 1.1), 1.6),
            ],
        );
        for i in 0..5_u8 {
            let eyelet = |n: u8, side| {
                let y = 14. + f32::from(n) * 3.3;
                surface(y, side * seam((y - 11.) / 33.), 1.86)
            };
            let here = eyelet(i, sign);
            m.bead(p.gold, here, Vec3::splat(0.75));
            m.cord(p.leather, 0.37, here, eyelet(i + 1, -sign));
        }
    }
}

fn rope(m: &mut Sculpt, p: &Palette) {
    for strand in SIDES {
        m.painted_rings(56, 4, Vec3::Y * 7., Vec3::Y * 9., p.ivory, |i, a| {
            let y = 8. + 1.36 * strand - 1.24 * (a + 0.62).cos() + i as f32 * 0.69;
            let twist = (25. * a + i as f32).sin();
            let relief = [0.86, 1.54, 1.54, 0.86][i];
            (surface(y, a, relief), p.ivory.tone(0.72 + 0.27 * twist))
        });
    }
    let knot = vec3(-9., 7., 13.3);
    m.bead(p.ivory, knot, vec3(3.2, 3.1, 2.45));
    for side in SIDES {
        let tip = knot + vec3(2.6 * side, -15. + side * 4., 7.8);
        m.sweep(
            p.ivory,
            1.,
            &[
                (knot, 1.),
                (knot + vec3(2.3 * side, -5., 3.7), 0.91),
                (tip, 1.04),
            ],
        );
        m.bead(p.gold, tip, Vec3::splat(1.21));
        m.sweep(
            p.hem,
            0.77,
            &[(tip, 0.9), (tip + vec3(side, -4., 1.), 1.76)],
        );
    }
}

fn stole(m: &mut Sculpt, p: &Palette, sun: bool) {
    let field = if sun { p.ivory } else { p.cloth };
    for side in SIDES {
        let low = vec2(0.26 * side, 12.);
        let high = vec2(0.82 * side, 45.7);
        braid(m, field, low, high, 0.195, 1.1);
        for border in [-0.193, 0.193] {
            let shift = Vec2::X * border;
            braid(m, p.gold, low + shift, high + shift, 0.027, 1.42);
        }
        for i in 0..5_u8 {
            let centre = low.lerp(high, 0.17 * f32::from(i) + 0.18);
            let at = surface(centre.y, centre.x, 1.44);
            m.oval(
                p.gold,
                at,
                vec3(0.76, 1.64, 0.74),
                Quat::from_rotation_z(-0.4 * side),
            );
        }
    }
}

fn sash(m: &mut Sculpt, p: &Palette) {
    let rows = [
        (4., p.hem),
        (5., p.gold),
        (6., p.cloth),
        (8., p.hem),
        (11., p.cloth),
        (12., p.gold),
        (13., p.hem),
    ];
    m.painted_rings(
        24,
        rows.len(),
        Vec3::Y * 4.,
        Vec3::Y * 13.,
        p.hem,
        |i, a| {
            let (y, tint) = rows[i];
            (
                surface(y + 1.75 * (a + 0.32 * i as f32).sin(), a, 1.6),
                tint,
            )
        },
    );
    let centre = vec3(0., 9.5, 15.1);
    m.bead(p.gold, centre, vec3(4.47, 4.1, 1.45));
    m.bead(p.jewel, centre + Vec3::Z, vec3(2.46, 2.7, 1.23));
}

fn sunburst(m: &mut Sculpt, p: &Palette) {
    for i in 0..12_u8 {
        let ray = Vec2::from_angle(f32::from(i) * TAU / 12.);
        let reach = if i % 2 == 0 { 8.26 } else { 6. };
        m.panel(4, p.gold, |t| {
            let axis = ray * (2.6 + (reach - 2.6) * t);
            let edge = ray.perp() * (0.82 - 0.74 * t);
            [axis - edge, axis + edge].map(|point| surface(33. + point.y, point.x / 21., 1.86))
        });
    }
    let heart = vec3(0., 33., 16.);
    m.bead(p.gold, heart, vec3(3.83, 3.83, 1.7));
    m.bead(p.jewel, heart + Vec3::Z, vec3(2.34, 2.34, 1.34));
}

fn stars(m: &mut Sculpt, p: &Palette) {
    let mut previous = None;
    for (x, y) in [
        (-0.22, 38.),
        (0.15, 39.),
        (-0.11, 30.),
        (0.23, 26.),
        (-0.13, 23.),
        (0., 17.),
    ] {
        let at = surface(y, x, 1.42);
        if let Some(last) = previous {
            m.cord(p.gold, 0.23, last, at);
        }
        for size in [vec3(0.49, 2., 0.58), vec3(1.31, 0.54, 0.57)] {
            m.bead(p.ivory, at, size);
        }
        m.bead(p.jewel, at + Vec3::Z * 0.4, Vec3::splat(0.75));
        previous = Some(at);
    }
}

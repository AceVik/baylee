//! A fitted cap, directional locks and four hairstyles. The ends of the long
//! styles turn out past the collar so they remain readable from the map camera.

use baylee_world_protocol::NpcRole;
use bevy::prelude::*;

use super::SIDES;
use super::palette::Palette;
use super::sculpt::Sculpt;

pub(super) fn dress(m: &mut Sculpt, p: &Palette, style: u8, role: Option<NpcRole>) {
    let hair = p.hair;
    if role == Some(NpcRole::Enemy) {
        return;
    }
    let hat = matches!(
        role,
        Some(NpcRole::Merchant | NpcRole::Warden | NpcRole::Villager)
    );
    let fit = if hat { 0.925 } else { 1.0 };
    let crown = vec3(0., 27.1 * fit, -3.);
    m.rings(24, 6, Vec3::ZERO, crown, hair.tone(0.82), |i, a| {
        let line = 12. * a.cos() - 3. + 2.4 * (a * 3.).cos();
        let (y, width) = [
            (line, 0.96),
            (line + 3.7, 1.),
            (15.8, 0.91),
            (21.5, 0.72),
            (24.5, 0.53),
            (26.5, 0.28),
        ][i];
        vec3(a.sin() * width * 25.6, y, a.cos() * width * 24.7 - 2.) * fit
    });

    if style == 1 {
        bob(m, p);
    } else {
        for s in SIDES {
            m.sweep(
                hair.tone(0.94),
                0.88,
                &[
                    (vec3(s * 14., 18., 5.) * fit, 5.),
                    (vec3(s * 20., 12., 6.) * fit, 6.5 * fit),
                    (vec3(s * 20.8, 4., 7.4), 4.),
                    (vec3(s * 21., -4., 8.), 0.56),
                ],
            );
        }
    }

    if hat && style != 3 {
        return;
    }
    match style {
        1 => fringe(m, p),
        2 => knot(m, p),
        3 => braid(m, p),
        _ => sweep(m, p),
    }
}

fn sweep(m: &mut Sculpt, p: &Palette) {
    let hair = p.hair;
    for (dx, dy, shade) in [(0., 0., 0.84), (-4., -1.7, 1.), (-4.2, 4., 1.16)] {
        let at = |x: f32, y: f32, z| vec3(x + dx, y + dy, z);
        m.sweep(
            hair.tone(shade),
            0.78,
            &[
                (at(9., 17., 5.), 3.),
                (at(4., 20., 11.), 7.5),
                (at(-3., 18., 16.), 6.6),
                (at(-11., 13., 17.), 4.2),
                (at(-15.3, 5., 14.5), 0.33),
            ],
        );
    }
    m.sweep(
        hair,
        0.79,
        &[
            (vec3(3., 20., 9.), 4.),
            (vec3(13., 17., 12.), 6.3),
            (vec3(19., 13., 12.), 4.4),
            (vec3(24., 11., 9.), 0.38),
        ],
    );
    for (z, shade) in [(-15., 0.76), (-6., 0.92), (2., 1.2)] {
        m.sweep(
            hair.tone(shade),
            1.,
            &[
                (vec3(-12., 19., z), 4.7),
                (vec3(-4., 25., z), 5.7),
                (vec3(6., 27., z - 2.), 3.8),
                (vec3(13., 30., z - 7.), 0.18),
            ],
        );
    }
}

fn bob(m: &mut Sculpt, p: &Palette) {
    let hair = p.hair;
    for i in -4_i8..=4 {
        let angle = f32::from(i) * 0.446;
        let (s, c) = angle.sin_cos();
        let side = f32::from(i.abs());
        let shade = if i % 2 == 0 { 0.91 } else { 1.05 };
        m.sweep(
            hair.tone(shade),
            1.,
            &[
                (vec3(14. * s, 18., -14. * c), 5.),
                (vec3(18.5 * s, 10., -18.5 * c), 8.),
                (vec3(21.3 * s, -3., -21.3 * c), 7.5),
                (vec3(21. * s, -16. + side, -22. * c), 6.),
                (vec3(26. * s, -23. + side, -26. * c), 1.38),
            ],
        );
    }
}

fn fringe(m: &mut Sculpt, p: &Palette) {
    for i in -2_i8..=2 {
        let f = f32::from(i);
        let x = f * 7.8;
        let front = 20.6 - 1.8 * f * f;
        m.sweep(
            p.hair.tone(1. - 0.06 * f),
            0.66,
            &[
                (vec3(x * 0.35, 24., 6.), 3.7),
                (vec3(x * 0.85, 18.7, front - 4.6), 6.7),
                (vec3(x, 14., front), 4.7),
                (vec3(x + 3., 9. - f.abs(), front), 0.68),
            ],
        );
    }
    for y in [0., 3.8] {
        m.oval(
            p.gold,
            vec3(18.3, y + 10., 15.6),
            vec3(4., 0.8, 0.8),
            Quat::from_rotation_z(-0.45),
        );
    }
}

fn knot(m: &mut Sculpt, p: &Palette) {
    let center = vec3(0., 24., -15.);
    m.bead(p.cloth, center, vec3(11.9, 6., 11.9));
    m.bead(p.gold, center + Vec3::Y * 2.5, vec3(12.1, 2.3, 12.1));
    for (offset, turn, shade) in [(-5., -0.5, 0.72), (4., 0.62, 1.1), (0., -0.84, 0.96)] {
        m.oval(
            p.hair.tone(shade),
            center + vec3(offset, 10., 0.),
            vec3(9., 11., 10.),
            Quat::from_rotation_z(turn),
        );
    }
    for s in SIDES {
        m.sweep(
            p.hair.tone(1.14),
            0.76,
            &[
                (vec3(s * 2., 20., 12.), 4.7),
                (vec3(s * 10., 17., 14.), 5.1),
                (vec3(s * 15., 13., 13.), 4.),
                (vec3(s * 17., 6., 14.), 0.54),
            ],
        );
    }
}

fn braid(m: &mut Sculpt, p: &Palette) {
    for s in SIDES {
        m.sweep(
            p.hair.tone(1.1),
            0.65,
            &[
                (vec3(0., 23., 6.), 3.9),
                (vec3(s * 4., 17., 16.), 6.),
                (vec3(s * 13., 14., 16.), 4.9),
                (vec3(s * 20., 10., 12.), 0.72),
            ],
        );
        for i in 0..7_u8 {
            let f = f32::from(i);
            let dir = if i % 2 == 0 { s } else { -s };
            let at = vec3((21.5 - f * 0.31) * s + dir, 2.5 - f * 5.5, -12. - 0.47 * f);
            let radius = 5.3 - f * 0.36;
            m.oval(
                p.hair.tone(1. + 0.11 * dir),
                at,
                vec3(radius, radius + 1.94, radius),
                Quat::from_rotation_z(dir * 0.69),
            );
        }
        m.bead(p.gold, vec3(19.45 * s, -34., -15.1), vec3(3., 2.2, 3.));
        m.sweep(
            p.hair,
            0.87,
            &[
                (vec3(19.45 * s, -34., -15.), 1.93),
                (vec3(20. * s, -38., -16.), 3.4),
                (vec3(24. * s, -44., -18.), 0.3),
            ],
        );
    }
}

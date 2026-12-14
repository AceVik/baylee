//! Hide, suede and boiled leather. Keep hardware on the body's surface
//! before waist fitting, including the little raised studs.
use super::{
    Coat, Palette, SIDES, Sculpt,
    coat::{braid, surface},
};
use bevy::prelude::*;

pub(super) fn cut(m: &mut Sculpt, p: &Palette, coat: Coat) {
    match coat {
        Coat::Ranger => ranger(m, p),
        Coat::Brigand => brigand(m, p),
        Coat::Falconer => feathers(m, p),
        Coat::Hide => hide(m, p),
        _ => unreachable!("only the fitted leather cuts"),
    }
}

fn ranger(m: &mut Sculpt, p: &Palette) {
    for sign in SIDES {
        let low = vec2(0.41 * sign, 11.);
        let high = vec2(0.89 * sign, 44.);
        braid(m, p.cloth, low, high, 0.225, 1.12);
        braid(m, p.leather.tone(2.2), low, high, 0.025, 1.42);
    }
    let start = vec2(-0.88, 12.);
    let end = vec2(0.78, 45.);
    braid(m, p.ink, start, end, 0.19, 1.8);
    braid(m, p.leather.tone(1.68), start, end, 0.146, 2.25);
    for i in 0..3_u8 {
        let centre = start.lerp(end, 0.18 + 0.188 * f32::from(i));
        let here = surface(centre.y, centre.x, 3.2);
        let fittings = Quat::from_rotation_y(centre.x) * Quat::from_rotation_z(-0.81);
        m.oval(p.leather, here, vec3(5., 3.42, 2.48), fittings);
        m.oval(
            p.leather.tone(2.3),
            here + fittings * vec3(0., 0.91, 1.36),
            vec3(4.79, 2.14, 1.7),
            fittings,
        );
        m.bead(p.gold, here + fittings * Vec3::Z * 3.06, Vec3::splat(0.85));
    }
}

fn brigand(m: &mut Sculpt, p: &Palette) {
    let leather = p.leather.mix(p.cloth, 0.32);
    for row in 0..5_u8 {
        let height = 13. + f32::from(row) * 5.86;
        m.painted_rings(
            24,
            4,
            Vec3::Y * height,
            Vec3::Y * (height + 5.9),
            leather,
            |i, a| {
                let y = height + [0., 0.64, 1.26, 6.8][i] + 1.6 * a.sin();
                let dye = [p.ink, leather.tone(1.95), leather, leather.tone(0.66)][i];
                (surface(y, a, [1.32, 1.9, 1.71, 0.76][i]), dye)
            },
        );
        for col in 0..7_u8 {
            let angle = (f32::from(col) - 3.) * 0.395 + f32::from(row % 2) * 0.15;
            m.bead(
                p.gold,
                surface(height + 2.33 + 1.6 * angle.sin(), angle, 1.71),
                Vec3::splat(0.89),
            );
        }
    }
    for angle in [-0.46, 0.64] {
        let base = vec2(angle, 12.);
        let top = vec2(angle + 0.11, 45.);
        braid(m, p.leather.tone(0.65), base, top, 0.132, 2.14);
        for y in [22., 36.] {
            let at = surface(y, angle + (y - 12.) / 300., 2.44);
            let along = vec3(angle.cos(), 0., -angle.sin()) * 2.58;
            let up = Vec3::Y * 1.92;
            for side in SIDES {
                let rail = at + up * side;
                let edge = at + along * side;
                m.cord(p.gold, 0.49, rail - along, rail + along);
                m.cord(p.gold, 0.49, edge - up, edge + up);
            }
        }
    }
}

fn feathers(m: &mut Sculpt, p: &Palette) {
    let seam = vec2(-0.04, 13.);
    for sign in SIDES {
        braid(m, p.leather, seam, vec2(sign * 0.29, 42.), 0.12, 0.87);
    }
    for i in 0..5_u8 {
        m.bead(
            p.gold,
            surface(16. + 4.3 * f32::from(i), 0., 1.),
            Vec3::splat(1.01),
        );
    }
    for i in 0..9_u8 {
        let rank = f32::from(i);
        let angle = -1.17 + rank * 0.217;
        let bottom = 16.8 + rank * 2.47;
        let tip = surface(bottom, angle + 0.08, 1.12);
        let mid = surface(bottom + 6., angle, 2.19);
        let root = surface(43.8, angle - 0.19, 1.93);
        let tint = if i % 2 == 0 {
            p.cloth
        } else {
            p.hem.mix(p.cloth, 0.52)
        };
        m.sweep(tint, 0.31, &[(tip, 0.28), (mid, 3.1), (root, 1.27)]);
        m.sweep(
            p.gold,
            0.57,
            &[(tip, 0.18), (mid + Vec3::Z, 0.32), (root + Vec3::Z, 0.57)],
        );
    }
}

fn hide(m: &mut Sculpt, p: &Palette) {
    for row in 0..3_u8 {
        for i in 0..11_u8 {
            let angle = (f32::from(i) - 5.) * 0.257 + 0.115 * f32::from(row % 2);
            let y = 31. + 4.2 * f32::from(row) + 4. * angle.sin().abs();
            let curl = (angle * 8.).cos();
            let fur = p.ivory.mix(p.leather, 0.66 + 0.22 * curl);
            m.sweep(
                fur,
                0.61,
                &[
                    (
                        surface(y - 8. + curl * 2., angle + 0.09, 1.9 + f32::from(row)),
                        0.29,
                    ),
                    (surface(y, angle, 2.8 + f32::from(row)), 3.66),
                    (surface(y + 5., angle - 0.089, 1.), 1.51),
                ],
            );
        }
    }
    for sign in SIDES {
        m.cord(
            p.leather,
            0.64,
            vec3(0., 28., 21.),
            vec3(sign * 11., 42., 18.),
        );
        let tip = vec3(sign * 2., 19., 19.);
        m.sweep(
            p.ivory,
            0.82,
            &[
                (tip, 0.19),
                (tip + vec3(2.65 * sign, 5., 2.), 1.65),
                (tip + vec3(2.2 * sign, 14., 2.2), 2.11),
            ],
        );
        m.bead(p.gold, tip + vec3(2.2 * sign, 14., 2.2), Vec3::splat(2.21));
    }
}

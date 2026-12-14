//! All headdresses share the eye line as their origin. The fitted variants
//! cover the hair volume, with room at the sides for ears and horns.
use super::{Palette, SIDES, Sculpt, glint, jewel};
use bevy::prelude::*;

pub(super) fn cowl(mesh: &mut Sculpt, palette: &Palette) {
    // The opening doubles back inside the hood so its lining can be seen
    // from below. Sweep from the point at the nape towards the face.
    let rows = [
        (-43., 7., 3., 4., palette.hem),
        (-34., 10., 14., 16., palette.cloth.tone(0.7)),
        (-23., 6., 24., 26., palette.cloth),
        (-11., 4., 29., 30., palette.cloth.tone(1.3)),
        (1., 2., 32., 30., palette.cloth.tone(0.6)),
        (10., 1., 31., 29., palette.cloth),
        (13., 1., 31., 29., palette.hem),
        (15., 1., 31., 29., palette.gold),
        (16., 1., 30., 28., palette.cloth.tone(1.7)),
        (17., 1., 26., 25., palette.hem),
        (15., 1., 24., 24., palette.ink),
        (4., 1., 21., 20., palette.ink),
    ];
    mesh.painted_rings(
        32,
        rows.len(),
        vec3(-6., 3., -46.),
        Vec3::ZERO,
        palette.hem,
        |i, a| {
            let (z, y, span, height, color) = rows[i];
            let (x, down) = a.sin_cos();
            let gather = (7. * a + z * 0.13).sin();
            let peak = (-down).max(0.).powi(10);
            let fall = down.max(0.).powi(2);
            let pos = vec3(
                (span + 1.4 * gather) * x + z.min(0.) * 0.12,
                y - down * height + 5. * peak - 10. * fall,
                z + 10. * peak - 6. * fall + gather,
            );
            (
                pos,
                color.tone(0.94 + 0.41 * gather + 0.1 * (15. * a).sin()),
            )
        },
    );
    for side in SIDES {
        let clasp = vec3(27.5 * side, -8., 16.);
        mesh.bead(palette.gold, clasp, vec3(2., 2.4, 1.6));
        mesh.sweep(
            palette.gold,
            0.8,
            &[
                (clasp, 0.52),
                (clasp + vec3(0.9 * side, -6., 0.1), 0.52),
                (clasp + vec3(0.3 * side, -8., 0.4), 1.34),
                (clasp + vec3(-0.2 * side, -11., 0.2), 0.14),
            ],
        );
    }
}

pub(super) fn turban(mesh: &mut Sculpt, palette: &Palette) {
    // Two bands of silk cross on the right, with a tucked end at the nape.
    mesh.oval(
        palette.hem,
        vec3(1., 20., -2.),
        vec3(26., 15., 24.),
        Quat::IDENTITY,
    );
    for (layer, tilt) in [(0., 1.), (1., -1.), (2., 1.)] {
        let y = 12. + layer * 6.4;
        let radius = 28. - (layer - 0.4) * (layer - 0.4) * 1.9;
        let rows = [
            (-4., -1.6, palette.hem),
            (-3., 0.4, palette.gold.tone(0.75)),
            (-2., 0.9, palette.cloth.tone(1.49)),
            (1., 1.4, palette.cloth),
            (2., 1., palette.cloth.tone(0.68)),
            (4., 1., palette.cloth.tone(1.24)),
            (6., -1.8, palette.hem),
        ];
        mesh.painted_rings(
            28,
            rows.len(),
            Vec3::Y * (y - 4.),
            Vec3::Y * (y + 6.),
            palette.cloth,
            |i, a| {
                let (dh, dr, color) = rows[i];
                let (x, z) = a.sin_cos();
                let fold = (4. * a + layer + dh * 0.1).cos();
                let span = radius + dr + 0.53 * fold;
                let drift = tilt * x * (3.4 - layer * 0.6);
                (
                    vec3(
                        x * span + layer,
                        y + dh + drift + fold * 0.74,
                        z * span - 1.,
                    ),
                    color.tone(1. + 0.29 * fold),
                )
            },
        );
    }
    mesh.sweep(
        palette.cloth,
        0.46,
        &[
            (vec3(16., 15., -19.), 6.),
            (vec3(20., 6., -22.), 7.),
            (vec3(21., -13., -19.), 4.),
            (vec3(16., -25., -22.), 5.),
            (vec3(15., -31., -23.), 0.57),
        ],
    );
    jewel(mesh, palette, vec3(-6., 16., 27.), 4.7);
}

pub(super) fn circlet(mesh: &mut Sculpt, palette: &Palette) {
    let rows = [
        (0., 26.4, palette.hem),
        (0.8, 27.1, palette.gold.tone(1.62)),
        (2., 26.7, palette.gold.tone(0.52)),
        (3.4, 27.2, palette.gold),
        (4.1, 26., palette.gold.tone(1.45)),
    ];
    mesh.painted_rings(
        32,
        rows.len(),
        Vec3::Y * 10.,
        Vec3::Y * 14.,
        palette.gold,
        |i, a| {
            let (dy, radius, color) = rows[i];
            let (x, z) = a.sin_cos();
            let y = 10. + dy + 3. * x.abs() - 3.6 * z.max(0.).powi(9);
            (
                vec3(radius * x, y, (radius - 1.4) * z),
                color.tone(glint(a)),
            )
        },
    );
    for side in SIDES {
        for i in 0..4_u8 {
            let a = 0.25 + 0.29 * f32::from(i);
            let (x, z) = a.sin_cos();
            let base = vec3(side * 27. * x, 11. + 2.8 * x, 25.8 * z);
            let tip = base + vec3(side * 7. * z, 10. - 4. * x, -6. * x);
            let mid = base.lerp(tip, 0.5) + Vec3::Z * 0.96;
            mesh.sweep(palette.gold, 0.57, &[(base, 0.72), (mid, 2.4), (tip, 0.24)]);
            mesh.cord(palette.gold.tone(1.74), 0.44, base + Vec3::Z, tip);
        }
    }
    jewel(mesh, palette, vec3(0., 10., 25.9), 4.38);
}

pub(super) fn ranger(mesh: &mut Sculpt, palette: &Palette) {
    // Felt pulled into a long rear point. The left brim folds over a
    // leather band and pins the feather against the crown.
    let rows = [
        (9., 25., 24., -1., palette.hem),
        (10., 35., 34., -2., palette.leather),
        (11.4, 35., 34., -2., palette.gold),
        (12., 34., 33., -2., palette.cloth),
        (13., 26., 25., -1., palette.hem),
        (17., 26., 25., -2., palette.leather.tone(1.43)),
        (18., 25.9, 25., -2., palette.gold),
        (19., 25., 24., -2., palette.cloth),
        (26., 21., 20., -6., palette.cloth.tone(1.28)),
        (30., 15., 20., -12., palette.cloth),
        (32., 8., 17., -21., palette.cloth.tone(0.68)),
        (34., 3., 5., -32., palette.cloth),
    ];
    mesh.painted_rings(
        24,
        rows.len(),
        Vec3::Y * 10.,
        vec3(4., 35., -36.),
        palette.cloth,
        |i, a| {
            let (y, span, depth, offset, color) = rows[i];
            let (x, z) = a.sin_cos();
            let curl = if (1..=3).contains(&i) {
                12. * (-x).max(0.).powi(3)
            } else {
                0.
            };
            let fold = (5. * a + y * 0.18).sin();
            (
                vec3(
                    (span - curl * 0.48) * x + i as f32 * 0.31,
                    y + curl - 1.65 * z + fold,
                    depth * z + offset,
                ),
                color.tone(0.95 + fold * 0.32),
            )
        },
    );
    let base = vec3(-24., 17., 10.);
    let mid = vec3(-30., 31., -3.);
    let end = vec3(-28., 39., -23.);
    mesh.sweep(
        palette.ivory,
        0.38,
        &[
            (base, 0.7),
            (mid, 5.2),
            (mid.lerp(end, 0.37), 4.),
            (end, 0.15),
        ],
    );
    mesh.sweep(
        palette.gold,
        0.83,
        &[(base, 0.75), (mid + 2. * Vec3::Z, 0.56), (end, 0.14)],
    );
    jewel(mesh, palette, vec3(-24., 18., 13.), 3.8);
}

pub(super) fn sallet(mesh: &mut Sculpt, palette: &Palette) {
    // A long flared rear edge protects the nape. The brow rises above
    // the eyes, leaving the face and the entire muzzle open.
    let rows = [
        (0., 28., 26., palette.ink),
        (1., 29., 27., palette.gold),
        (2., 28., 26., palette.steel.tone(0.6)),
        (7., 26., 25., palette.steel),
        (11., 25., 25., palette.steel.tone(1.4)),
        (19., 23., 22., palette.steel),
        (25., 19., 18., palette.steel.tone(1.39)),
        (30., 10., 12., palette.steel),
    ];
    mesh.painted_rings(
        28,
        rows.len(),
        Vec3::Y * 9.,
        vec3(0., 32., -3.),
        palette.steel,
        |i, a| {
            let (y, span, depth, color) = rows[i];
            let (x, z) = a.sin_cos();
            let flare = (1. - y / 16_f32).max(0.);
            let sweep = (-z).max(0.).powi(2) * flare;
            let height = y + (9. * z.max(0.) - 6. * x.abs()) * flare - 11. * sweep;
            let point = vec3(x * span, height, depth * z - 12. * sweep - 1.);
            (point, color.tone(glint(a)))
        },
    );
    mesh.sweep(
        palette.gold,
        0.74,
        &[
            (vec3(0., 9., 26.), 1.),
            (vec3(0., 20., 22.), 1.8),
            (vec3(0., 31., 10.), 2.1),
            (vec3(0., 34., -4.), 2.5),
            (vec3(0., 30., -17.), 1.62),
            (vec3(0., 21., -23.), 0.56),
        ],
    );
    for side in SIDES {
        mesh.oval(
            palette.gold,
            vec3(side * 24., 7., 10.),
            vec3(2.4, 3.8, 3.6),
            Quat::from_rotation_y(side * 0.46),
        );
    }
}

pub(super) fn great_helm(mesh: &mut Sculpt, palette: &Palette, open: bool) {
    let rows = [
        (5., 27., palette.ink),
        (6., 28., palette.gold),
        (7.7, 27.7, palette.gold.tone(1.53)),
        (9., 27., palette.steel.tone(0.57)),
        (22., 25.7, palette.steel),
        (25., 25.7, palette.gold),
        (26., 25., palette.steel),
        (31., 19., palette.steel.tone(1.44)),
        (32., 18., palette.gold),
        (33., 15., palette.steel),
    ];
    mesh.painted_rings(
        20,
        rows.len(),
        Vec3::Y * 6.,
        Vec3::Y * 34.,
        palette.steel,
        |i, a| {
            let (y, span, color) = rows[i];
            let (x, z) = a.sin_cos();
            let edge = (10. * a).cos();
            let flare = if i < 4 { 6. * z.min(0.) } else { 0. };
            (
                vec3(x * span, y + flare, z * (span + 0.7)),
                color.tone(glint(a) + 0.14 * edge),
            )
        },
    );
    for side in SIDES {
        mesh.oval(
            palette.steel,
            vec3(side * 23., -2., -3.),
            vec3(5., 19., 16.),
            Quat::from_rotation_x(0.12),
        );
        mesh.bead(palette.gold, vec3(side * 27., 3., 1.), vec3(2., 4., 4.));
        mesh.sweep(
            palette.gold,
            0.73,
            &[
                (vec3(side * 18., 24., 18.), 1.3),
                (vec3(side * 14., 16., 22.), 1.6),
                (vec3(side * 8., 8., 26.), 0.74),
            ],
        );
    }
    if !open {
        visor(mesh, palette);
    }
    jewel(mesh, palette, vec3(0., 16., 26.5), 4.4);
}

fn visor(mesh: &mut Sculpt, palette: &Palette) {
    let rows = [
        (-24., 18., 22., palette.ink),
        (-23., 19., 23., palette.gold),
        (-21., 21., 24., palette.steel),
        (-12., 25., 27., palette.steel),
        (-6., 27., 27., palette.steel.tone(1.2)),
        (-4., 27.3, 27., palette.gold),
        (-3., 27., 26.8, palette.ink),
    ];
    mesh.painted_rings(
        20,
        rows.len(),
        vec3(0., -23., 0.),
        Vec3::NEG_Y * 4.,
        palette.steel,
        |i, a| {
            let (y, span, depth, color) = rows[i];
            let (x, z) = a.sin_cos();
            (
                vec3(x * span, y, z * depth + 3.4 * z.max(0.).powi(10)),
                color.tone(glint(a)),
            )
        },
    );
    mesh.profile(
        palette.gold,
        &[
            [-23., 0.9, 1.3, 25.],
            [-12., 2.8, 1.7, 30.],
            [-3., 2.7, 1.7, 29.],
            [7., 2.6, 1.5, 27.],
            [16., 1.4, 1.8, 26.],
        ],
    );
    for side in SIDES {
        for x in [6., 11., 16.] {
            let z = if x < 8. {
                29.
            } else if x < 13. {
                25.
            } else {
                21.3
            };
            mesh.oval(
                palette.ink,
                vec3(x * side, -12. + 0.12 * x, z),
                vec3(1.12, 4., 0.72),
                Quat::from_rotation_y(0.53 * side) * Quat::from_rotation_x(0.16),
            );
        }
    }
}

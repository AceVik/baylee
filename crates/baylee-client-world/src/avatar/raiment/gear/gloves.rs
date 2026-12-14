//! Forearm, palm and relaxed fingers all pivot together at the elbow.
use super::{Cuffs, Palette, SIDES, Sculpt, glint, jewel};
use bevy::prelude::*;

pub(super) fn wraps(mesh: &mut Sculpt, palette: &Palette, side: f32) {
    let flax = palette.ivory.mix(palette.cloth, 0.27);
    mesh.profile(
        palette.skin,
        &[
            [-19., 4.7, 5.1, 0.],
            [-12., 5.8, 6., 0.],
            [-2., 6.64, 6.8, 0.],
            [2., 5., 5.4, 0.],
        ],
    );
    // Alternate pull directions and expose a slim shadow at every lap.
    for i in 0..5_u8 {
        let tilt = if i % 2 == 0 { side } else { -side };
        let y = -18. + f32::from(i) * 3.2;
        let width = 5.34 + 0.41 * f32::from(i);
        let rows = [
            (0., 0., palette.hem),
            (0.56, 0.4, flax.tone(0.7)),
            (2.4, 0.51, flax),
            (4.5, 0.24, flax.tone(1.34)),
        ];
        mesh.painted_rings(
            14,
            rows.len(),
            Vec3::Y * y,
            Vec3::Y * (y + 4.5),
            flax,
            |row, a| {
                let (dh, dr, paint) = rows[row];
                let (x, z) = a.sin_cos();
                let point = vec3(
                    (width + dr) * x,
                    y + dh + tilt * (1.39 * x - 0.64 * z),
                    (width + dr + 0.32) * z,
                );
                (point, paint.tone(0.95 + 0.14 * (a * 4. + dh).sin()))
            },
        );
    }
    let knot = vec3(5.77 * side, -11., 4.);
    mesh.bead(palette.cloth, knot, vec3(2., 2., 1.4));
    for dir in SIDES {
        mesh.sweep(
            palette.cloth,
            0.44,
            &[
                (knot, 0.71),
                (knot + vec3(1.24 * side, -2., dir), 1.2),
                (knot + vec3(1.4 * side, -5. + dir, 2.4 * dir), 0.38),
            ],
        );
    }
}

pub(super) fn hide(mesh: &mut Sculpt, palette: &Palette, side: f32, studded: bool) {
    let hide = if studded {
        palette.leather.tone(0.6)
    } else {
        palette.leather.tone(1.64)
    };
    let rows = [
        (-18., 5., palette.ink),
        (-17., 5.9, hide),
        (-16., 6., hide.tone(1.8)),
        (-15., 5.7, hide.tone(0.52)),
        (-9., 6.7, hide),
        (-5., 7.14, hide.tone(1.28)),
        (-4., 7.63, hide.tone(0.46)),
        (-1., 7.86, hide.tone(1.7)),
        (1., 6.9, palette.ink),
    ];
    mesh.painted_rings(16, rows.len(), Vec3::Y * (-18.), Vec3::Y, hide, |i, a| {
        let (y, radius, color) = rows[i];
        let (x, z) = a.sin_cos();
        let seam = (a * 5.).cos();
        let rise = if i > 5 { x * side * 1.1 } else { 0. };
        (
            vec3(radius * x, y + rise, radius * z * 1.06),
            color.tone(1. + 0.19 * seam),
        )
    });
    if studded {
        for i in 0..3_u8 {
            let height = -14. + f32::from(i) * 4.;
            let width = 6.09 + 0.54 * f32::from(i);
            for j in -2_i8..=2 {
                let a = 0.69 * f32::from(j) + f32::from(i % 2) * 0.3;
                let pos = vec3(width * side * a.cos(), height, width * 1.06 * a.sin());
                mesh.bead(
                    if i == 1 {
                        palette.gold
                    } else {
                        palette.steel.tone(2.3)
                    },
                    pos,
                    Vec3::splat(1.09),
                );
            }
        }
    } else {
        // A laced seam follows the taper on the outside of the arm.
        for i in 0..3_u8 {
            let y = -15. + 3.78 * f32::from(i);
            let point = |dh: f32, z: f32| vec3(side * (8.23 + (y + dh) * 0.16), y + dh, z);
            for dir in SIDES {
                mesh.cord(
                    palette.ivory.tone(0.61),
                    0.42,
                    point(0., dir * 1.93),
                    point(3.47, -dir * 1.93),
                );
                mesh.bead(palette.gold, point(0., dir * 1.93), Vec3::splat(0.66));
            }
        }
    }
}

pub(super) fn plate(mesh: &mut Sculpt, palette: &Palette, side: f32, gilded: bool) {
    let face = if gilded { palette.gold } else { palette.steel };
    let edge = if gilded { palette.ivory } else { palette.gold };
    let rows = [
        (-18., 5.5, palette.ink),
        (-17., 6.3, edge),
        (-16.4, 6.5, face.tone(1.46)),
        (-15., 6.1, face.tone(0.58)),
        (-10., 7.14, face),
        (-6., 7.68, face.tone(1.36)),
        (-4., 8.77, palette.hem),
        (-3.3, 9., edge),
        (-0.2, 9.21, face),
        (1., 9.2, edge.tone(1.29)),
    ];
    mesh.painted_rings(18, rows.len(), Vec3::Y * (-18.), Vec3::Y, face, |i, a| {
        let (y, radius, color) = rows[i];
        let (x, z) = a.sin_cos();
        let lip = if i > 5 {
            (side * x).max(0.).powi(3) * 4.
        } else {
            0.
        };
        let ridge = 0.41 * (6. * a).cos();
        let width = radius + ridge;
        (
            vec3(width * x, y + lip, width * 1.06 * z),
            color.tone(glint(a) + ridge * 0.41),
        )
    });
    mesh.sweep(
        palette.hem,
        0.43,
        &[
            (vec3(0., -16.9, 6.6), 0.2),
            (vec3(0., -11., 7.54), 3.7),
            (vec3(0., -6., 8.36), 4.),
            (vec3(0., -3., 9.), 0.48),
        ],
    );
    if gilded {
        for dir in SIDES {
            mesh.sweep(
                edge,
                0.62,
                &[
                    (vec3(0., -16., 7.12), 0.27),
                    (vec3(2.4 * dir, -10., 8.12), 0.97),
                    (vec3(3.7 * dir, -7., 8.3), 0.68),
                    (vec3(4.5 * dir, -3., 8.16), 0.22),
                ],
            );
        }
        jewel(mesh, palette, vec3(0., -9., 9.12), 2.52);
    } else {
        mesh.cord(edge, 0.77, vec3(0., -16., 7.18), vec3(0., -4., 9.94));
    }
}

pub(super) fn hand(mesh: &mut Sculpt, palette: &Palette, side: f32, kind: Cuffs) {
    let armored = matches!(kind, Cuffs::Gauntlets | Cuffs::Gilded);
    let palm = if kind == Cuffs::Wraps {
        palette.ivory.mix(palette.cloth, 0.21)
    } else {
        palette.leather.tone(0.54)
    };
    let plate = if kind == Cuffs::Gilded {
        palette.gold
    } else {
        palette.steel
    };
    let fingers = if armored {
        plate.tone(0.8)
    } else {
        palette.skin
    };
    mesh.profile(
        palm,
        &[
            [-24., 3.52, 4.6, 0.84],
            [-22., 4.12, 5.4, 0.33],
            [-18., 4.5, 4.97, 0.],
            [-15., 4.6, 5.1, 0.],
        ],
    );
    if armored {
        mesh.oval(
            plate,
            vec3(3.34 * side, -20.4, 0.54),
            vec3(2.04, 4.63, 5.36),
            Quat::from_rotation_z(-0.12 * side),
        );
    }
    // Stagger the fingertips along the curled palm. Narrower widths
    // at each joint pick out the articulated plates on metal gloves.
    for i in 0..4_u8 {
        let z = f32::from(i) * 2.36 - 3.;
        let tip = -29.42 + (z - 1.12).powi(2) * 0.143;
        mesh.sweep(
            fingers,
            0.84,
            &[
                (vec3(1.55 * side, -22.3, z), 1.51),
                (vec3(1.21 * side, tip + 2.42, z), 1.41),
                (vec3(-0.86 * side, tip + 0.61, z + 0.16), 1.28),
                (vec3(-2.51 * side, tip + 0.42, z + 0.19), 1.08),
                (vec3(-3.09 * side, tip + 2.02, z + 0.25), 0.67),
            ],
        );
        if armored {
            mesh.bead(
                plate.tone(1.72),
                vec3(3.09 * side, -23.4, z),
                vec3(1.93, 2.18, 1.3),
            );
        }
    }
    mesh.oval(
        fingers,
        vec3(-2.84 * side, -22.3, 4.72),
        vec3(1.94, 4.3, 1.76),
        Quat::from_rotation_z(-0.43 * side) * Quat::from_rotation_x(-0.26),
    );
}

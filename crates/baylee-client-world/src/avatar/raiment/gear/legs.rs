//! The leg bends at -36.6 cm. Keep the pivot inside both pieces and
//! recess the inside thigh to give the other leg room during a stride.
use super::{Palette, SIDES, Sculpt, glint};
use bevy::prelude::*;

pub(super) fn breeches(mesh: &mut Sculpt, palette: &Palette, side: f32) {
    let dye = palette.cloth.mix(palette.ink, 0.42);
    let rows = [
        (-39., 4.7, palette.hem),
        (-36., 7.4, palette.hem),
        (-33., 8., palette.hem),
        (-32., 8.26, palette.gold),
        (-31., 8.2, palette.hem),
        (-30., 10.4, dye.tone(0.42)),
        (-27., 11.92, dye.tone(1.38)),
        (-21., 12.43, dye),
        (-14., 11.7, dye.tone(1.16)),
        (-4., 9., dye),
        (2., 8., palette.hem),
    ];
    mesh.painted_rings(
        24,
        rows.len(),
        Vec3::NEG_Y * 39.,
        Vec3::Y * 2.,
        palette.hem,
        |i, a| {
            let (y, radius, color) = rows[i];
            let (x, z) = a.sin_cos();
            let cloth = if (5..9).contains(&i) { 1. } else { 0. };
            let pleat = cloth * (9. * a + 0.57 * i as f32).sin();
            let width = radius + pleat;
            let outside = 1.64 * side * cloth;
            (
                vec3(
                    outside + x * (width - 1.42 * cloth),
                    y - 0.77 * pleat,
                    z * width,
                ),
                color.tone(1. + 0.49 * pleat),
            )
        },
    );
    let pin = vec3(side * 7.7, -32., 2.);
    mesh.bead(palette.gold, pin, Vec3::splat(1.31));
    for z in SIDES {
        mesh.sweep(
            palette.cloth,
            0.57,
            &[
                (pin, 0.54),
                (pin + vec3(1.5 * side, -2., 1.43 * z), 1.31),
                (pin + vec3(side, -5., 2.8 * z), 0.49),
            ],
        );
    }
}

pub(super) fn chaps(mesh: &mut Sculpt, palette: &Palette, side: f32) {
    // Soft inner trouser, saddle leather across the outside and a
    // turned edge with a cut fringe following the outseam.
    let rows = [
        (-40., 6.7),
        (-34., 8.1),
        (-31., 8.7),
        (-28., 8.),
        (-24., 9.2),
        (-13., 10.3),
        (-4., 9.3),
        (3., 8.),
    ];
    mesh.painted_rings(
        20,
        rows.len(),
        Vec3::NEG_Y * 40.,
        Vec3::Y * 3.,
        palette.hem,
        |i, a| {
            let (y, radius) = rows[i];
            let (x, z) = a.sin_cos();
            let outside = x * side;
            let color = if outside < -0.31 {
                palette.hem
            } else if outside < -0.15 {
                palette.leather.tone(2.84)
            } else {
                palette.leather.tone(1.1 + 0.41 * (a * 3. + 0.67).sin())
            };
            let crease = (a * 4. + y * 0.32).cos();
            (
                vec3(radius * x, y + 0.27 * crease, (radius + 1.) * z),
                color.tone(1. + 0.26 * crease),
            )
        },
    );
    for i in 0..6_u8 {
        let f = f32::from(i);
        let anchor = vec3(side * (10.42 - 0.31 * f), -13. - 3.13 * f, 1.);
        mesh.sweep(
            palette.leather.tone(1.67),
            0.61,
            &[
                (anchor - Vec3::X * side, 1.31),
                (anchor + vec3(1.8 * side, -1., -1.2), 1.17),
                (anchor + vec3(2.52 * side, -5., -4.26), 0.29),
            ],
        );
        if i % 2 == 0 {
            mesh.bead(palette.gold, anchor, Vec3::splat(0.92));
        }
    }
}

pub(super) fn quilt(mesh: &mut Sculpt, palette: &Palette) {
    // The seams meet at every other ring. Offsetting the next row by
    // half a lozenge makes the quilting continuous around the leg.
    let dye = palette.hem.mix(palette.cloth, 0.32);
    mesh.painted_rings(
        24,
        19,
        Vec3::NEG_Y * 40.,
        Vec3::Y * 3.,
        palette.hem,
        |i, a| {
            let level = i as f32 / 18.;
            let y = -39. + level * 41.;
            let (x, z) = a.sin_cos();
            let phase = i as f32 * std::f32::consts::FRAC_PI_2;
            let pad = (a * 6.).cos() * phase.cos();
            let width = 7.1 + 2.92 * (2.45 * level).sin() + 0.65 * pad;
            (
                vec3(x * width, y, z * (width + 1.1)),
                dye.tone(0.83 + 0.64 * pad),
            )
        },
    );
    mesh.profile(
        palette.hem,
        &[[-38., 7.66, 8.6, 0.], [-33., 8.91, 9.97, 0.]],
    );
    mesh.profile(
        palette.gold,
        &[[-34.4, 8.92, 10., 0.], [-33.6, 9.1, 10.17, 0.]],
    );
}

pub(super) fn tassets(mesh: &mut Sculpt, palette: &Palette, side: f32) {
    // Three lames slope towards the outer thigh, leaving the inside
    // unarmoured to avoid bridging the two independently moving legs.
    for f in [0., 1., 2.] {
        let base = -29. + 6.2 * f;
        let rows = [
            (0., 0.98, palette.ink),
            (0.81, 1., palette.gold),
            (1.6, 0.99, palette.steel.tone(0.51)),
            (3.4, 0.94, palette.steel.tone(1.47)),
            (8.7, 0.89, palette.steel),
        ];
        mesh.painted_rings(
            18,
            rows.len(),
            Vec3::Y * base,
            Vec3::Y * (base + 9.),
            palette.steel,
            |i, a| {
                let (y, span, color) = rows[i];
                let (x, z) = a.sin_cos();
                let front = z.max(0.).powi(4);
                let dip = (side * x).max(0.).powi(2) * 4.12 + 2. * front;
                let width = (11.27 + f * 0.73) * span;
                let point = vec3(
                    side * 2.7 + x * (width - 1.88),
                    base + y - dip,
                    z * (width + 1.37),
                );
                (point, color.tone(glint(a)))
            },
        );
        for dir in SIDES {
            let stud = vec3(
                side * (10.6 + f * 0.46),
                base - 0.31,
                dir * (6.62 + f * 0.43),
            );
            mesh.bead(palette.gold, stud, Vec3::splat(1.02));
        }
    }
}

pub(super) fn knee(mesh: &mut Sculpt, palette: &Palette, side: f32) {
    let cap = vec3(0., -36., 6.1);
    let rows = [
        (-6., 2., palette.gold),
        (-5.3, 5., palette.steel.tone(0.63)),
        (-1., 8.14, palette.steel),
        (2., 8.4, palette.steel.tone(1.52)),
        (6., 6.9, palette.gold),
        (7., 4., palette.steel),
    ];
    mesh.painted_rings(
        14,
        rows.len(),
        cap - Vec3::Y * 6.4,
        cap + Vec3::Y * 8.,
        palette.steel,
        |i, a| {
            let (y, span, color) = rows[i];
            let (x, z) = a.sin_cos();
            let mid = z.max(0.).powi(9);
            (
                cap + vec3(x * span, y + mid * 0.71, z * span * 0.61 + mid),
                color.tone(glint(a)),
            )
        },
    );
    mesh.bead(
        palette.gold,
        vec3(7.51 * side, -35.7, 5.1),
        Vec3::splat(1.37),
    );
}

pub(super) fn greave(mesh: &mut Sculpt, palette: &Palette, side: f32) {
    let rows = [
        (-38., 5.8, palette.ink),
        (-33., 6.53, palette.leather),
        (-31., 7.17, palette.gold),
        (-30., 7.3, palette.steel),
        (-26., 7., palette.steel.tone(0.71)),
        (-18., 8.01, palette.steel),
        (-12., 9.36, palette.steel.tone(1.54)),
        (-6., 9.82, palette.steel),
        (-5., 9.97, palette.gold),
        (-4., 9.73, palette.ink),
        (2., 6.7, palette.leather),
    ];
    mesh.painted_rings(
        18,
        rows.len(),
        Vec3::NEG_Y * 38.,
        Vec3::Y * 2.,
        palette.ink,
        |i, a| {
            let (y, radius, color) = rows[i];
            let (x, z) = a.sin_cos();
            let spine = z.max(0.).powi(9);
            let back = if z < -0.4 { palette.leather } else { color };
            let fall = if i > 6 { 2. * z } else { 0. };
            let point = vec3(x * radius, y + fall, (radius + 0.36) * z + 1.81 * spine);
            (point, back.tone(glint(a)))
        },
    );
    mesh.sweep(
        palette.gold,
        0.62,
        &[
            (vec3(0., -31., 9.15), 0.26),
            (vec3(0., -21., 9.84), 0.57),
            (vec3(0., -14., 11.16), 0.94),
            (vec3(0., -4., 12.), 1.2),
        ],
    );
    for (y, radius) in [(-27., 7.1), (-11., 9.42)] {
        mesh.bead(
            palette.gold,
            vec3(side * radius, y, -0.6),
            vec3(1.07, 1.61, 1.36),
        );
    }
}

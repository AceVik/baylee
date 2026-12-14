//! Collars stay with the torso. Shoulder caps and floating lames follow
//! the upper arm so a raised elbow takes the whole stack along with it.
use super::{Palette, SIDES, Sculpt, glint, jewel};
use bevy::prelude::*;

pub(super) fn scarf(mesh: &mut Sculpt, palette: &Palette) {
    let rows = [
        (36., 20., 16., palette.hem),
        (37., 22., 17., palette.gold),
        (38., 22., 17., palette.cloth),
        (40., 24., 18., palette.cloth.tone(1.63)),
        (42., 24., 17., palette.hem),
        (44., 24., 17., palette.cloth.tone(1.18)),
        (45., 23., 16., palette.cloth.tone(1.77)),
        (46., 22., 15., palette.hem),
        (48., 22., 16., palette.cloth),
        (50., 20., 15., palette.cloth.tone(1.42)),
        (51., 17., 14., palette.gold),
        (52., 16., 13., palette.hem),
    ];
    mesh.painted_rings(
        32,
        rows.len(),
        Vec3::Y * 36.,
        Vec3::Y * 52.,
        palette.cloth,
        |i, a| {
            let (y, span, depth, color) = rows[i];
            let (x, z) = a.sin_cos();
            let hang = z.max(0.).powi(3) * (1. - i as f32 * 0.074);
            let crease = (6. * a + i as f32 * 0.35).cos();
            let twist = x * (0.32 * y - 14.);
            (
                vec3(
                    span * x,
                    y - 10. * hang + twist + 0.59 * crease,
                    (depth + 1.7 * hang + crease * 0.52) * z,
                ),
                color.tone(1. + 0.26 * crease),
            )
        },
    );
    // Two tasseled ends run down the left side from the same pin.
    for (x, y, z, dx) in [(-14., 19., 14., -3.), (-7., 12., 16., 3.)] {
        let tail = vec3(x, y, z);
        mesh.sweep(
            palette.cloth.tone(1.37),
            0.38,
            &[
                (vec3(-12., 40., 15.), 3.),
                (vec3(-12. + dx, 31., 17.), 4.6),
                (tail + vec3(0., 2., 0.), 3.8),
                (tail, 4.2),
            ],
        );
        mesh.cord(
            palette.gold,
            0.65,
            tail + vec3(-4., 0.4, 1.34),
            tail + vec3(4., 0.4, 1.34),
        );
        for strand in -2_i8..=2 {
            let root = tail + Vec3::X * (1.37 * f32::from(strand));
            mesh.sweep(
                palette.gold.tone(0.74),
                0.68,
                &[
                    (root, 0.57),
                    (root + vec3(0.1 * dx, -2., 0.24), 0.68),
                    (root + vec3(0.35 * dx, -4., 0.68), 0.15),
                ],
            );
        }
    }
    jewel(mesh, palette, vec3(-12., 37., 16.8), 4.3);
}

pub(super) fn ruff(mesh: &mut Sculpt, palette: &Palette) {
    let cream = palette.ivory.mix(palette.leather, 0.18);
    let rows = [
        (37., 26., 17., palette.leather),
        (40., 29., 18., palette.leather.tone(1.55)),
        (45., 30., 18., cream),
        (49., 24., 17., cream.tone(1.35)),
        (52., 16., 14., cream),
        (51., 12., 11., palette.hem),
    ];
    mesh.painted_rings(
        36,
        rows.len(),
        Vec3::Y * 37.,
        Vec3::Y * 50.,
        palette.leather,
        |i, a| {
            let (y, span, depth, color) = rows[i];
            let (x, z) = a.sin_cos();
            let pile = (15. * a + 0.63 * i as f32).sin();
            (
                vec3(
                    (span + pile) * x,
                    y - 8. * z.max(0.).powi(4) + 1.2 * pile,
                    (depth + pile) * z,
                ),
                color.tone(0.97 + 0.29 * pile),
            )
        },
    );
    for side in SIDES {
        for layer in 0..6_u8 {
            let f = f32::from(layer);
            let at = vec3(side * (4.4 + 3.46 * f), 35.6 + 1.6 * f, 17.4 - 0.25 * f * f);
            let len = 6.7 + 1.74 * (f * 2.67).cos();
            mesh.lock(
                cream.tone(1. - 0.06 * f),
                0.74,
                &[
                    (at + vec3(-side, 4., -1.6), 1.2),
                    (at, 3.8),
                    (at + vec3(1.2 * side, -0.62 * len, 1.), 2.83),
                    (at + vec3(2.4 * side, -len, 1.7), 0.18),
                ],
            );
        }
    }
    jewel(mesh, palette, vec3(0., 31., 18.5), 4.);
}

pub(super) fn tufts(mesh: &mut Sculpt, palette: &Palette, side: f32) {
    mesh.bead(
        palette.leather,
        vec3(side * 1.6, -4., 0.),
        vec3(10., 10., 11.),
    );
    for i in -3_i8..=3 {
        let a = f32::from(i) * 0.45;
        let (z, x) = a.sin_cos();
        let at = vec3(side * x * 10.4, -2., z * 10.);
        let drift = vec3(side * x * 3., -10. + 1.72 * f32::from(i % 2), 4. * z);
        mesh.lock(
            palette.ivory.mix(palette.leather, 0.37),
            0.75,
            &[
                (at + vec3(-side * 4., 6., -z * 4.), 2.5),
                (at, 4.7),
                (at + drift * 0.57, 3.63),
                (at + drift, 0.24),
            ],
        );
    }
}

pub(super) fn leather(mesh: &mut Sculpt, palette: &Palette, side: f32) {
    let rows = [
        (-10., 9.7, palette.ink),
        (-9., 10.4, palette.leather.tone(0.72)),
        (-8., 10.4, palette.leather.tone(1.97)),
        (-6., 10., palette.leather),
        (-2., 10.7, palette.leather.tone(1.45)),
        (2., 8., palette.leather),
        (4., 4., palette.leather.tone(1.15)),
    ];
    mesh.painted_rings(
        18,
        rows.len(),
        Vec3::NEG_Y * 10.,
        Vec3::Y * 5.,
        palette.leather,
        |i, a| {
            let (y, span, color) = rows[i];
            let (x, z) = a.sin_cos();
            let point = vec3(
                x * span,
                y - 4. * (x * side).max(0.).powi(2),
                z * span * 1.12,
            );
            (point, color.tone(0.93 + 0.24 * (3. * a).cos()))
        },
    );
    for i in -4_i8..=4 {
        let a = f32::from(i) * 0.36;
        let edge = |t: f32| {
            vec3(
                10.47 * side * t.cos(),
                -7.7 - 4. * t.cos().powi(2),
                11.69 * t.sin(),
            )
        };
        mesh.cord(
            palette.ivory.tone(0.7),
            0.39,
            edge(a - 0.11),
            edge(a + 0.11),
        );
    }
    mesh.sweep(
        palette.hem,
        0.42,
        &[
            (vec3(side * 1.6, -7.2, 11.), 1.56),
            (vec3(4. * side, 1., 10.), 2.28),
            (vec3(4. * side, 4., 3.), 2.4),
            (vec3(3. * side, 4., -4.), 2.4),
            (vec3(side * 2., -7., -11.), 1.87),
        ],
    );
    mesh.bead(palette.gold, vec3(2.2 * side, -6., 11.5), Vec3::splat(1.29));
}

pub(super) fn lamellar(mesh: &mut Sculpt, palette: &Palette, side: f32) {
    mesh.bead(palette.leather, vec3(0., -4., 0.), vec3(10., 10., 11.));
    // Bound rows of narrow overlapping scales. Each raised facet has
    // two diagonal laces that attach it to the backing.
    for f in [0., 1., 2.] {
        let base = -14. + f * 5.;
        let width = 10.6 + f * 0.45;
        let rows = [
            (0., 1., palette.ink),
            (0.8, 1.02, palette.gold),
            (1.4, 1., palette.steel.tone(0.68)),
            (4., 0.98, palette.steel.tone(1.34)),
            (7., 0.84, palette.steel),
        ];
        mesh.painted_rings(
            24,
            rows.len(),
            Vec3::Y * base,
            Vec3::Y * (base + 7.5),
            palette.leather,
            |i, a| {
                let (y, span, color) = rows[i];
                let (x, z) = a.sin_cos();
                let ridge = (12. * a).cos();
                let r = width * span + 0.48 * ridge;
                (
                    vec3(
                        r * x,
                        base + y + 0.56 * ridge - 1.52 * x * side,
                        r * z * 1.08,
                    ),
                    color.tone(0.92 + 0.45 * ridge + 0.19 * (3. * a).sin()),
                )
            },
        );
        for j in -2_i8..=2 {
            let a = f32::from(j) * std::f32::consts::FRAC_PI_6;
            let point = |angle: f32, y| {
                vec3(
                    side * (width + 0.36) * angle.cos(),
                    base + y - 1.5 * angle.cos(),
                    1.08 * (width + 0.36) * angle.sin(),
                )
            };
            mesh.cord(
                palette.gold,
                0.49,
                point(a - 0.08, 2.4),
                point(a + 0.09, 4.5),
            );
        }
    }
}

pub(super) fn plates(mesh: &mut Sculpt, palette: &Palette, side: f32) {
    for f in [0., 1., 2.] {
        let base = -13. + 5.2 * f;
        let radius = 11.6 + f * 0.9;
        let rows = [
            (0., 0.94, palette.ink),
            (0.6, 1., palette.gold),
            (1.5, 1.01, palette.gold.tone(1.5)),
            (2.1, 0.97, palette.steel.tone(0.48)),
            (5., 0.91, palette.steel.tone(1.5)),
            (8., 0.78, palette.steel),
            (10., 0.45, palette.steel.tone(1.53)),
        ];
        mesh.painted_rings(
            20,
            rows.len(),
            Vec3::Y * base,
            Vec3::Y * (base + 11.),
            palette.steel,
            |i, a| {
                let (y, span, color) = rows[i];
                let (x, z) = a.sin_cos();
                let flute = (5. * a).cos();
                let r = (radius + 0.75 * flute) * span;
                let lip = (x * side).max(0.).powi(2) * 4. + 0.58 * flute;
                (
                    vec3(x * r - side * y * 0.21, base + y - span * lip, 1.1 * r * z),
                    color.tone(glint(a) + 0.17 * flute),
                )
            },
        );
        for z in SIDES {
            mesh.bead(
                palette.gold,
                vec3(side * 0.49 * radius, base + 2., z * 0.9 * radius),
                Vec3::splat(1.03),
            );
        }
    }
}

pub(super) fn sunburst(mesh: &mut Sculpt, palette: &Palette, side: f32) {
    mesh.oval(
        palette.steel.tone(0.62),
        vec3(2. * side, -3., 0.),
        vec3(13.4, 12., 14.1),
        Quat::from_rotation_z(side * 0.44),
    );
    // The rays flare out above the arm rather than pointing into the
    // face. Each has a light spine and two dark enamelled sides.
    let origin = vec3(4. * side, -4., 0.);
    for i in -3_i8..=3 {
        let a = f32::from(i) * 0.43;
        let axis = vec3((1. - 0.48 * a.cos()) * side, a.cos(), a.sin()).normalize();
        let tip = origin + axis * if i % 2 == 0 { 24. } else { 20. };
        let mid = origin.lerp(tip, 0.54);
        mesh.sweep(
            palette.gold,
            0.67,
            &[
                (origin, 2.2),
                (mid, 4.83),
                (origin.lerp(tip, 0.74), 3.7),
                (tip, 0.28),
            ],
        );
        mesh.sweep(
            palette.cloth,
            0.53,
            &[
                (origin, 1.2),
                (mid + vec3(2.7 * side, 0., 0.), 1.93),
                (tip - 1.4 * axis, 0.14),
            ],
        );
    }
    let mark = vec3(side * 5., -4.3, 13.2);
    mesh.bead(palette.gold, mark, vec3(5.8, 5.8, 1.6));
    jewel(mesh, palette, mark + Vec3::Z, 3.86);
}

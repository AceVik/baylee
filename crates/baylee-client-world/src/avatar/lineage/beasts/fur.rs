//! Soft muzzles, cheek ruffs and bristles. Radial locks get darker
//! towards the nape so their pale ends read against the collar.

use super::{Paint, Palette, SIDES, Sculpt, ears, muzzle};
use bevy::prelude::*;

/// Keep the parting between the roots of even the hare's narrow ears.
pub(super) fn forelock(mesh: &mut Sculpt, p: &Palette, style: u8) {
    let dye = p.skin.mix(p.hair, 0.63);
    for (x, shade) in [(-5., 0.67), (5., 0.87), (0., 1.18)] {
        let spread = f32::abs(x);
        let (curl, tip) = match style {
            1 => (vec3(-3. + x, 20., 16.), vec3(-12. + x, 10. + spread, 20.)),
            2 => (vec3(x * 1.4, 28., 6.), vec3(x * 1.8, 33. - spread, -5.)),
            3 => (vec3(6. + x, 22., 14.), vec3(14. + x, 17. - spread, 14.)),
            _ => (
                vec3(x, 21., 15.),
                vec3(x * 1.1 + 1.6, 14. + spread * 0.67, 21.),
            ),
        };
        mesh.lock(
            dye.tone(shade),
            0.95,
            &[
                (vec3(x, 18., 6.), 3.8),
                (vec3(x * 0.9, 23.1 - spread * 0.27, 10.), 5.),
                (curl, 3.36),
                (tip, 0.24),
            ],
        );
    }
    if style == 3 {
        for i in 0..7 {
            let step = i as f32;
            let angle = if i % 2 == 0 { 0.51 } else { -0.51 };
            let at = vec3(16. + step * 0.84, 15. - step * 3.35, 14. - step * 0.75);
            let paint = if i == 5 { p.gold } else { dye };
            mesh.oval(paint, at, vec3(2.4, 3.3, 2.4), Quat::from_rotation_z(angle));
        }
    }
}

pub(super) fn canine(mesh: &mut Sculpt, p: &Palette, fox: bool) {
    let light = p.skin.mix(p.ivory, if fox { 0.9 } else { 0.59 });
    let mantle = p.skin.mix(p.ink, if fox { 0.73 } else { 0.54 });
    if fox {
        ears(
            mesh,
            p,
            p.ink,
            &[
                [11., 10., 2., 5.],
                [14., 16., 3., 9.],
                [18., 23., 3., 10.1],
                [22.5, 30., 2., 7.5],
                [25.8, 37., -0.5, 3.9],
                [27., 42., -2., 0.28],
            ],
        );
    } else {
        ears(
            mesh,
            p,
            mantle,
            &[
                [12., 10., -1., 5.],
                [15., 17., -1., 9.],
                [17., 24., -1., 8.6],
                [18.1, 30., 0., 6.1],
                [19., 35., 1., 3.],
                [19., 37., 2., 0.55],
            ],
        );
    }
    snout(mesh, p, light, mantle, fox);
    ruff(mesh, p, light, mantle, fox);
}

fn snout(mesh: &mut Sculpt, p: &Palette, light: Paint, mantle: Paint, fox: bool) {
    let reach = if fox { 30. } else { 33. };
    let width = if fox { 6.2 } else { 7.7 };
    muzzle(
        mesh,
        p.skin,
        light,
        &[
            [11., -7., 13., 11.],
            [17., -7., 10., 10.],
            [22., -8.7, width + 0.7, 8.7],
            [reach - 3., -9.7, width, 7.],
            [reach, -10., width * 0.93, 5.8],
            [reach + 2.8, -9.9, width * 0.62, 3.8],
        ],
    );
    mesh.bead(light, vec3(0., -15.4, reach - 5.1), vec3(width, 3.7, 8.));
    mesh.bead(
        p.ink,
        vec3(0., -6.9, reach + 1.8),
        vec3(width * 0.72, 3.3, 3.2),
    );
    mesh.cord(
        p.ink,
        0.43,
        vec3(0., -9., reach + 4.),
        vec3(0., -14.1, reach + 3.),
    );
    for side in SIDES {
        let at = |x: f32, y, z| vec3(side * x, y, z);
        let half = width * 0.5;
        mesh.bead(
            light,
            at(half, -11.2, reach - 0.6),
            vec3(half + 0.32, 3.95, 4.),
        );
        mesh.bead(
            p.ink.tone(0.18),
            at(half * 0.79, -7.3, reach + 4.28),
            vec3(1.14, 0.84, 0.6),
        );
        for (x, y) in [(0., -10.6), (0.9, -11.8), (-0.9, -12.4)] {
            mesh.bead(
                mantle,
                at(half + x, y, reach + 3.23 - x * x * 0.5),
                Vec3::splat(0.36),
            );
        }
        mesh.sweep(
            p.ink,
            0.72,
            &[
                (at(0.05, -14., reach + 2.92), 0.38),
                (at(half, -14.5, reach + 1.7), 0.44),
                (at(width - 0.5, -13.6, reach - 1.), 0.52),
                (at(width + 0.1, -12.6, reach - 5.), 0.19),
            ],
        );
    }
}

fn ruff(mesh: &mut Sculpt, p: &Palette, light: Paint, mantle: Paint, fox: bool) {
    for side in SIDES {
        let at = |x: f32, y, z| vec3(side * x, y, z);
        // Two layers of fanned cheek fur frame the muzzle in profile.
        for (i, shade) in [p.skin, mantle, mantle.tone(0.73)].into_iter().enumerate() {
            let drop = i as f32 * 6.;
            let span = if fox { 31. } else { 28. };
            mesh.lock(
                shade,
                1.15,
                &[
                    (at(13., 9. - drop, 4.), 5.),
                    (at(19.2, 5. - drop, 1.), 6.8),
                    (at(23., 1. - drop, -4.), 5.),
                    (at(span - drop * 0.22, -1. - 1.53 * drop, -8.), 0.26),
                ],
            );
            mesh.lock(
                light.tone(1. - 0.19 * i as f32),
                0.96,
                &[
                    (at(7., -7. - 0.6 * drop, 13.), 4.),
                    (at(14.5, -7. - 0.54 * drop, 12.), 5.3),
                    (at(21., -6. - 0.73 * drop, 8.), 3.8),
                    (at(span - 1. - 0.69 * drop, -4. - 1.49 * drop, 5.), 0.26),
                ],
            );
        }
        mesh.sweep(
            mantle,
            0.77,
            &[
                (at(3.2, 1.9, 20.), 0.19),
                (at(8.4, 4., 19.), 1.33),
                (at(14., 5.1, 15.4), 1.18),
                (at(17.2, 3., 12.6), 0.14),
            ],
        );
        mesh.oval(
            light,
            at(10.9, 7.2, 17.),
            vec3(3.2, 1.62, 1.36),
            Quat::from_rotation_y(0.54 * side),
        );
    }
}

pub(super) fn hare(mesh: &mut Sculpt, p: &Palette) {
    let cream = p.skin.mix(p.ivory, 0.82);
    let dark = p.skin.mix(p.ink, 0.86);
    ears(
        mesh,
        p,
        dark,
        &[
            [8., 14., -2., 4.],
            [9., 21., -1., 5.],
            [11., 29., 1., 6.],
            [14., 39., 1., 7.1],
            [16., 45., -0.8, 6.2],
            [17., 50., -3., 4.1],
            [17.6, 52., -4., 2.8],
            [18., 53., -5., 0.66],
        ],
    );
    mesh.bead(cream, vec3(0., -15.4, 16.), vec3(8.6, 6.6, 7.7));
    mesh.bead(p.ink, vec3(0., -14., 21.7), vec3(4., 4.6, 1.8));
    for side in SIDES {
        let at = |x: f32, y, z| vec3(side * x, y, z);
        mesh.bead(cream, at(5.4, -10.5, 20.), vec3(6.6, 5.9, 6.2));
        mesh.bead(
            p.ivory.tone(1.43),
            at(1.19, -15.6, 23.),
            vec3(1.12, 2.46, 1.),
        );
        mesh.lock(
            p.skin,
            0.72,
            &[
                (at(11., -6., 11.), 4.2),
                (at(16., -9., 9.), 5.6),
                (at(20., -11., 6.), 3.4),
                (at(24.5, -11.2, 3.), 0.25),
            ],
        );
        mesh.sweep(
            cream,
            0.81,
            &[
                (at(4., 3.7, 20.), 0.38),
                (at(9., 5.3, 19.2), 1.39),
                (at(13., 5., 16.3), 1.32),
                (at(17.7, 2.9, 12.), 0.3),
            ],
        );
        for tilt in [-1., 0., 1.] {
            let start = at(8., -10.5 + tilt * 1.6, 25.3);
            mesh.sweep(
                cream,
                1.,
                &[
                    (start, 0.26),
                    (at(16.2, -10.1 + tilt * 3.1, 25.6), 0.16),
                    (at(27. - tilt * tilt, -10.5 + tilt * 6., 23.), 0.06),
                ],
            );
            mesh.bead(dark, start, Vec3::splat(0.41));
        }
    }
    mesh.profile(
        Paint::from([151, 75, 76]),
        &[
            [-9.7, 0.52, 0.75, 25.6],
            [-8., 2.9, 2., 24.7],
            [-6.6, 3.5, 2.2, 23.8],
            [-5.7, 2.6, 1.5, 23.3],
        ],
    );
}

pub(super) fn boar(mesh: &mut Sculpt, p: &Palette) {
    ears(
        mesh,
        p,
        p.ink,
        &[
            [15., 7., -1., 4.],
            [20., 13., 1., 7.],
            [25., 19., 2., 8.8],
            [29., 23., 4., 5.],
            [34., 25., 8., 0.51],
        ],
    );
    let mane = p.skin.mix(p.hair, 0.37).tone(0.63);
    for step in 0..6 {
        let depth = step as f32 * 5.;
        let height = 1. - ((depth - 10.) / 21.).powi(2);
        mesh.lock(
            mane,
            0.76,
            &[
                (vec3(0., 16. * height, 11. - depth), 5.8),
                (vec3(0., 22. * height, 10. - depth), 6.6),
                (vec3(0., 28. * height, 6. - depth), 4.),
                (vec3(0., 32. * height, 2. - depth), 0.29),
            ],
        );
    }
    let rose = p.skin.mix(Paint::from([201, 111, 92]), 0.5);
    mesh.bead(p.skin, vec3(0., -15., 16.), vec3(16., 8.9, 12.4));
    muzzle(
        mesh,
        p.skin,
        p.skin.tone(0.57),
        &[
            [13., -9., 14., 11.],
            [18., -9., 12., 10.],
            [24., -9., 10.2, 8.],
            [29., -7.6, 9.2, 6.7],
            [31., -7., 9., 6.3],
        ],
    );
    mesh.oval(
        rose,
        vec3(0., -7., 31.),
        vec3(10.8, 7.3, 4.4),
        Quat::from_rotation_x(-0.15),
    );
    for side in SIDES {
        let at = |x: f32, y, z| vec3(side * x, y, z);
        mesh.bead(p.ink, at(4.4, -7., 34.6), vec3(2.24, 3., 1.));
        mesh.lock(
            mane,
            1.22,
            &[
                (at(4., 2., 19.), 1.),
                (at(9., 4., 18.8), 2.1),
                (at(15., 6., 14.8), 2.9),
                (at(22., 6.4, 11.), 0.32),
            ],
        );
        mesh.sweep(
            p.ivory,
            0.94,
            &[
                (at(9., -16., 21.), 2.7),
                (at(13., -14., 23.), 3.2),
                (at(16.9, -10., 25.), 2.55),
                (at(19.2, -5., 26.), 1.73),
                (at(19.6, 0., 25.), 0.86),
                (at(18.9, 3.8, 24.), 0.13),
            ],
        );
        for drop in [0., 5., 9.] {
            mesh.lock(
                mane,
                1.09,
                &[
                    (at(14., -1. - drop, 2.), 3.6),
                    (at(19., -5. - drop, 5.), 5.6),
                    (at(23., -9. - drop, 4.), 4.),
                    (at(26. - drop * 0.6, -12. - drop * 1.53, 2.), 0.15),
                ],
            );
        }
    }
}

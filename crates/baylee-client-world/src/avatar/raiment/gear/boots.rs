//! Foot pivots sit 10 cm above the ground. Keep the sole inside the
//! planted interval from the heel at -10 cm to the toe at +22 cm.
use super::{Footwear, Palette, SIDES, Sculpt, glint};
use bevy::prelude::*;

pub(super) fn puttees(mesh: &mut Sculpt, palette: &Palette, side: f32) {
    mesh.profile(
        palette.skin,
        &[
            [-38., 5.3, 6., 0.],
            [-31., 5.83, 6.1, 0.],
            [-24., 6.4, 6.8, -0.5],
            [-15., 8.42, 8.6, -1.34],
            [-9., 8.6, 9.12, -1.],
            [-2., 7.47, 8.27, 0.42],
            [2., 6.43, 7.1, 0.],
        ],
    );
    // Two leather thongs wind in opposite directions from the ankle.
    for sign in SIDES {
        let points: Vec<_> = (0..=26_u8)
            .map(|i| {
                let phase = f32::from(i) / 26.;
                let a = sign * std::f32::consts::TAU * 1.52 * phase;
                let radius = 5.81 + 3.1 * phase;
                (
                    vec3(
                        side * radius * a.sin(),
                        -34. + 22. * phase,
                        (radius + 0.38) * a.cos() - 1.23 * phase,
                    ),
                    0.77,
                )
            })
            .collect();
        mesh.sweep(palette.leather, 0.74, &points);
    }
    mesh.profile(
        palette.leather,
        &[[-14., 8.75, 9.21, -1.1], [-10., 8.96, 9.41, -1.1]],
    );
    mesh.bead(
        palette.gold,
        vec3(8.02 * side, -11.9, 3.54),
        Vec3::splat(1.34),
    );
}

pub(super) fn stocking(mesh: &mut Sculpt, palette: &Palette) {
    let dye = palette.hem.mix(palette.cloth, 0.31);
    let rows = [
        (-38., 5.6, dye),
        (-31., 5.94, dye.tone(0.7)),
        (-30., 6.64, dye.tone(1.46)),
        (-27., 6.29, dye),
        (-26., 6.97, dye.tone(1.45)),
        (-24., 6.79, dye),
        (-14., 8.42, dye),
        (-8., 8.76, dye.tone(1.2)),
        (1., 7.23, palette.hem),
    ];
    mesh.painted_rings(14, rows.len(), Vec3::NEG_Y * 38., Vec3::Y, dye, |i, a| {
        let (y, radius, color) = rows[i];
        let (x, z) = a.sin_cos();
        let fold = (a * 3. + i as f32).sin();
        (
            vec3(x * radius, y + 0.61 * fold, (radius + 0.6) * z - 0.8),
            color.tone(0.92 + 0.16 * fold),
        )
    });
    mesh.profile(
        palette.gold,
        &[[-10., 8.93, 9.61, -0.81], [-8.41, 8.91, 9.57, -0.81]],
    );
}

pub(super) fn shaft(mesh: &mut Sculpt, palette: &Palette, side: f32) {
    let hide = palette.leather.tone(1.41);
    let rows = [
        (-38., 6.2, palette.ink),
        (-33., 6.6, hide),
        (-31., 7.67, hide.tone(1.39)),
        (-29., 7.3, hide),
        (-27., 7.1, palette.ink),
        (-25., 7.4, hide),
        (-17., 8.62, hide),
        (-10., 9.26, hide.tone(1.52)),
        (-5., 9.28, palette.hem),
        (0., 8.4, palette.leather),
    ];
    mesh.painted_rings(
        16,
        rows.len(),
        Vec3::NEG_Y * 38.,
        Vec3::ZERO,
        palette.ink,
        |i, a| {
            let (y, radius, color) = rows[i];
            let (x, z) = a.sin_cos();
            let crease = (y * 0.68 + a * 2.).sin();
            (
                vec3(x * radius, y + 0.68 * crease, z * (radius + 0.72) - 0.47),
                color.tone(1. + 0.26 * crease),
            )
        },
    );
    let cuff = [
        (-13., 10.4, palette.ink),
        (-12., 10.86, palette.gold),
        (-11., 10.92, palette.cloth),
        (-4., 10.52, palette.cloth.tone(1.48)),
        (-2., 10.2, palette.hem),
        (-1., 9.1, palette.gold),
    ];
    mesh.painted_rings(
        18,
        cuff.len(),
        Vec3::NEG_Y * 11.,
        Vec3::NEG_Y * 2.,
        palette.hem,
        |i, a| {
            let (y, radius, color) = cuff[i];
            let (x, z) = a.sin_cos();
            let tooth = z.max(0.).powi(8);
            (
                vec3(
                    x * radius,
                    y + 1.6 * side * x - 2. * tooth,
                    z * (radius + 0.84),
                ),
                color.tone(0.95 + 0.27 * (a * 5.).cos()),
            )
        },
    );
    for (y, radius) in [(-18., 8.73), (-28., 7.58)] {
        mesh.profile(
            palette.hem,
            &[
                [y - 1.6, radius, radius + 0.64, -0.3],
                [y + 1.6, radius + 0.4, radius + 1., -0.3],
            ],
        );
        let buckle = vec3(side * radius * 0.73, y, radius * 0.76);
        let along = vec3(-side * 1.83, 0., 2.);
        let up = Vec3::Y * 2.15;
        for dir in SIDES {
            let edge = buckle + dir * along;
            let rail = buckle + dir * up;
            mesh.cord(palette.gold, 0.52, edge - up, edge + up);
            mesh.cord(palette.gold, 0.52, rail - along, rail + along);
        }
        mesh.cord(palette.gold, 0.37, buckle - along, buckle + along * 0.26);
    }
}

pub(super) fn ankle(mesh: &mut Sculpt, palette: &Palette, side: f32) {
    stocking(mesh, palette);
    for f in [0., 1., 2.] {
        let y = -35. + f * 4.85;
        let width = 7.21 + f * 0.61;
        let rows = [
            (0., 1., palette.ink),
            (0.7, 1., palette.gold),
            (1.4, 1., palette.steel.tone(1.5)),
            (6., 0.95, palette.steel),
        ];
        mesh.painted_rings(
            14,
            rows.len(),
            Vec3::Y * y,
            Vec3::Y * (y + 6.),
            palette.steel,
            |i, a| {
                let (dh, radius, color) = rows[i];
                let (x, z) = a.sin_cos();
                (
                    vec3(x * radius * width, y + dh - z, z * radius * (width + 0.7)),
                    color.tone(glint(a)),
                )
            },
        );
        mesh.bead(
            palette.gold,
            vec3(side * width, y + 2.9, 0.),
            Vec3::splat(1.),
        );
    }
}

pub(super) fn shoe(palette: &Palette, kind: Footwear, side: f32) -> Sculpt {
    let mut mesh = Sculpt::default();
    let width = match kind {
        Footwear::Turnshoes => 8.36,
        Footwear::Sandals => 8.85,
        Footwear::Sabatons => 9.71,
        Footwear::Highboots | Footwear::Auto => 9.16,
    };
    let sole_top = if kind == Footwear::Sandals {
        -8.
    } else {
        -6.65
    };
    mesh.profile(
        palette.ink,
        &[
            [-10., width - 0.82, 15.1, 6.],
            [-9.32, width, 16., 6.],
            [sole_top, width, 16., 6.],
        ],
    );
    mesh.profile(
        palette.leather.tone(1.85),
        &[
            [sole_top - 0.82, width + 0.14, 16., 6.],
            [sole_top + 0.27, width + 0.1, 15.92, 6.],
        ],
    );
    if kind == Footwear::Sandals {
        sandal(&mut mesh, palette, side);
        return mesh;
    }
    let vamp = if kind == Footwear::Turnshoes {
        palette.leather.tone(1.91)
    } else {
        palette.leather
    };
    mesh.profile(
        vamp,
        &[
            [-7., width - 0.16, 15.62, 6.],
            [-4.3, width, 15.94, 6.],
            [-1.45, width * 0.96, 15., 5.51],
            [0., width * 0.89, 12., 3.68],
            [2.5, width * 0.8, 9., 1.],
            [5., width * 0.77, 7., 0.],
        ],
    );
    match kind {
        Footwear::Sabatons => sabaton(&mut mesh, palette, side),
        Footwear::Turnshoes => turnshoe(&mut mesh, palette, side),
        Footwear::Highboots => {
            mesh.bead(
                vamp.tone(1.45),
                vec3(0., -3.85, 15.28),
                vec3(8.69, 3.43, 6.71),
            );
            mesh.profile(
                palette.hem,
                &[[0., 8.13, 9.74, 0.6], [3.62, 8.2, 9.52, 0.6]],
            );
            mesh.bead(
                palette.gold,
                vec3(side * 7.37, 1.67, 4.81),
                Vec3::splat(1.31),
            );
        }
        Footwear::Auto | Footwear::Sandals => {}
    }
    mesh
}

fn sandal(mesh: &mut Sculpt, palette: &Palette, side: f32) {
    mesh.profile(
        palette.skin,
        &[
            [-8., 8.3, 13.89, 5.],
            [-4., 8.2, 13.62, 4.86],
            [-1., 7.82, 10., 2.34],
            [1.6, 6.84, 8.24, 0.],
            [4.51, 5.84, 6.16, 0.],
        ],
    );
    for i in 0..5_u8 {
        let n = f32::from(i);
        let toe = vec3(side * (-5.5 + 2.94 * n), -5.62, 18.05 - 0.22 * n * n);
        mesh.bead(
            palette.skin,
            toe,
            vec3(2.07 - 0.16 * n, 2.1 - 0.16 * n, 3.72 - 0.24 * n),
        );
    }
    for (z, y) in [(0., 4.), (12., -1.)] {
        let strap: Vec<_> = (0..=8_u8)
            .map(|i| {
                let a = f32::from(i) * std::f32::consts::PI / 8.;
                (
                    vec3(
                        7.84 * a.cos(),
                        -6. + (y + 6.) * a.sin(),
                        z + side * 2.12 * a.cos(),
                    ),
                    1.46,
                )
            })
            .collect();
        mesh.sweep(palette.leather, 1.05, &strap);
    }
    mesh.sweep(
        palette.leather,
        0.62,
        &[
            (vec3(0., 4., 0.), 1.81),
            (vec3(0., 2.1, 8.), 1.97),
            (vec3(0., -2., 14.), 1.35),
        ],
    );
    mesh.bead(palette.gold, vec3(0., 2.01, 8.4), vec3(2.11, 1.24, 2.16));
}

fn turnshoe(mesh: &mut Sculpt, palette: &Palette, side: f32) {
    let rim = [
        (0., 8.42, 10.43, palette.hem),
        (0.92, 8.58, 10.17, palette.gold),
        (3.3, 8.26, 8.71, palette.cloth),
        (5.4, 7.8, 8.04, palette.hem),
    ];
    mesh.painted_rings(
        16,
        rim.len(),
        Vec3::ZERO,
        Vec3::Y * 5.,
        palette.hem,
        |i, a| {
            let (y, span, depth, color) = rim[i];
            let (x, z) = a.sin_cos();
            let dip = z.max(0.).powi(3);
            (
                vec3(x * span, y - 2.5 * dip, z * depth + 0.61),
                color.tone(1. + 0.21 * (4. * a).cos()),
            )
        },
    );
    for dir in SIDES {
        mesh.oval(
            palette.cloth,
            vec3(dir * 2.56, 0.42, 11.),
            vec3(3.2, 1.52, 2.84),
            Quat::from_rotation_y(dir * side * 0.67),
        );
    }
    mesh.bead(palette.gold, vec3(0., 1.61, 11.4), Vec3::splat(1.75));
}

fn sabaton(mesh: &mut Sculpt, palette: &Palette, side: f32) {
    // Four nested toe plates, each one lifted over the preceding ridge.
    for i in 0..4_u8 {
        let phase = f32::from(i);
        let z = 16.48 - 4.18 * phase;
        let span = 8.24 + 0.96 * (std::f32::consts::PI * phase / 3.).sin();
        let rise = 0.46 + phase * 1.51;
        let rows = [
            (-6.48, 1., palette.ink),
            (-4.83, 1.04, palette.gold),
            (-3.95, 1.02, palette.steel),
            (rise - 0.62, 0.88, palette.steel.tone(1.44)),
            (rise, 0.74, palette.gold),
        ];
        mesh.painted_rings(
            16,
            rows.len(),
            vec3(0., -6.6, z),
            vec3(0., rise + 0.51, z),
            palette.steel,
            |j, a| {
                let (y, radius, color) = rows[j];
                let (x, front) = a.sin_cos();
                let dip = (y + 6.) * 0.18 * front;
                (
                    vec3(
                        span * radius * x,
                        y - dip - 0.61 * x * x,
                        z + front * radius * 5.19,
                    ),
                    color.tone(glint(a)),
                )
            },
        );
        mesh.bead(palette.gold, vec3(side * span, -2., z), Vec3::splat(1.03));
    }
}

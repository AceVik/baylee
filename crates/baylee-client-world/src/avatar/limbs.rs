use baylee_world_protocol::{NpcRole, People};
use bevy::prelude::*;

use super::Equipment;
use super::palette::{Paint, Palette};
use super::sculpt::Sculpt;

pub(super) fn sleeve(p: &Palette, s: f32, role: Option<NpcRole>) -> Sculpt {
    let mut m = Sculpt::default();
    let armor = matches!(role, Some(NpcRole::Warden | NpcRole::Enemy));
    let sleeve = if armor || role.is_none() {
        p.hem
    } else {
        p.ivory
    };
    m.profile(
        sleeve,
        &[
            [-26., 6.1, 6.1, 0.],
            [-23., 6.9, 7.4, 0.],
            [-20.6, 7.8, 8., 0.],
            [-18.8, 6.7, 7.5, 0.],
            [-17., 7.4, 8.3, 0.],
            [-11., 7.5, 8.8, 0.],
            [-6., 7.8, 8.6, 0.],
            [-1., 6.7, 7.3, 0.],
            [2., 4., 5., 0.],
        ],
    );
    m.bead(p.hem, vec3(0., -23., 0.), vec3(7.7, 3.8, 8.7));
    m.profile(p.gold, &[[-23.2, 8., 9., 0.], [-21.8, 8., 9., 0.]]);
    let plate = if armor || p.people == People::Dwarf {
        p.steel
    } else {
        p.hem.mix(p.steel, 0.37)
    };
    // Scalloped lames overlap from the shoulder to the outside of the arm.
    let layers = if armor || p.people == People::Dwarf {
        3_u8
    } else {
        2
    };
    for i in 0..layers {
        let layer = f32::from(i);
        let base = -9. + 4.3 * layer;
        let outer = 11.8 - layer * 0.37;
        let rows = [
            (0., 0.98),
            (1., 1.),
            (1.7, 0.96),
            (5.8, 0.91),
            (9., 0.65),
            (10.4, 0.36),
        ];
        m.painted_rings(
            14,
            rows.len(),
            vec3(0., base, 0.),
            vec3(0., base + 10.7, 0.),
            plate,
            |j, a| {
                let (y, extent) = rows[j];
                let (lateral, front) = a.sin_cos();
                let bevel = (a * 4.).cos() + 0.27 * (a * 6.).sin();
                let scallop = (lateral * s).max(0.).powi(2) * 4. + 0.7 * bevel;
                let width = (outer + 0.68 * bevel) * extent;
                let point = vec3(
                    lateral * width - s * y * 0.17,
                    base + y - scallop * extent,
                    front * width * 1.11,
                );
                let paint = match j {
                    0 => p.ink,
                    1 => p.gold.tone(1.75),
                    2 => plate.tone(0.27),
                    4 => plate.mix(p.ivory, 0.09).tone(1.34 + bevel * 0.68),
                    _ => plate.tone(0.88 + bevel * 0.53),
                };
                (point, paint)
            },
        );
    }
    for z in [-6., 0., 6.] {
        let x = if z == 0. { 10.86 } else { 8.36 };
        m.bead(
            p.gold,
            vec3(s * (x + 0.78), -6.5 + 0.06 * z * z, z),
            Vec3::splat(1.1),
        );
    }
    m
}

pub(super) fn wrist(p: &Palette, s: f32, equipment: Equipment) -> Sculpt {
    let mut m = Sculpt::default();
    m.profile(
        p.leather,
        &[
            [-18., 5., 5.4, 0.],
            [-11., 6.1, 6.3, 0.],
            [-3., 7., 7.3, 0.],
            [2., 5., 5., 0.],
        ],
    );
    for y in [-16., -5.] {
        let w = if y < -10. { 6.3 } else { 7.4 };
        m.profile(
            p.leather.tone(1.7),
            &[[y - 1.6, w, w, 0.], [y + 1.6, w, w, 0.]],
        );
    }
    if equipment.band && s > 0. {
        m.profile(p.gold, &[[-16., 6.8, 6.8, 0.], [-10., 7.5, 7.5, 0.]]);
        m.bead(
            Paint::from([73, 176, 214]),
            vec3(5.5, -13., 3.8),
            Vec3::splat(2.4),
        );
    }
    // A fitted fingerless glove. Fingertips relax towards the palm.
    m.profile(
        p.leather.tone(0.74),
        &[
            [-24., 3.56, 4.6, 0.71],
            [-22., 4.05, 5.3, 0.38],
            [-18., 4.36, 4.8, 0.],
            [-15., 4.55, 4.9, 0.],
        ],
    );
    for i in 0..4_u8 {
        let z = f32::from(i) * 2.31 - 3.;
        let tip = -29.2 + (z - 1.).powi(2) * 0.125;
        m.sweep(
            p.skin.tone(0.91),
            0.86,
            &[
                (vec3(s * 1.5, -22.9, z), 1.58),
                (vec3(s * 1.1, tip + 2.6, z), 1.44),
                (vec3(-s * 0.76, tip + 0.58, z + 0.21), 1.26),
                (vec3(-s * 2.62, tip + 0.36, z + 0.27), 1.05),
                (vec3(-s * 3.02, tip + 1.83, z + 0.29), 0.56),
            ],
        );
    }
    // The three buckles and the raised spine follow the bracer's taper.
    for y in [-16., -10., -4.] {
        m.bead(
            p.gold,
            vec3(s * (7.4 + y * 0.09), y, 1.6),
            vec3(0.92, 0.94, 1.12),
        );
    }
    m.sweep(
        p.steel,
        0.47,
        &[
            (vec3(0., -16., 5.9), 1.6),
            (vec3(0., -12., 6.5), 3.6),
            (vec3(0., -6., 7.2), 3.7),
            (vec3(0., -2., 7.), 0.31),
        ],
    );
    m.oval(
        p.skin.tone(0.94),
        vec3(-s * 2.7, -22.4, 4.6),
        vec3(1.84, 4.3, 1.71),
        Quat::from_rotation_z(-s * 0.4) * Quat::from_rotation_x(-0.17),
    );
    if equipment.band && s > 0. {
        let thumb = vec3(-2.7, -22.4, 4.6);
        m.oval(
            p.gold,
            thumb,
            vec3(2.42, 0.98, 2.4),
            Quat::from_rotation_x(-0.4),
        );
        m.oval(
            Paint::from([86, 191, 224]),
            thumb + Vec3::Z * 2.31,
            vec3(1.04, 1.74, 0.98),
            Quat::from_rotation_z(-0.49),
        );
    }
    m
}

pub(super) fn trousers(p: &Palette) -> Sculpt {
    let mut m = Sculpt::default();
    m.profile(
        p.ink.mix(p.hem, 0.62),
        &[
            [-40., 6.7, 7.1, 0.],
            [-34., 7.4, 8.4, 0.],
            [-31., 7.9, 9., 0.],
            [-29., 7.6, 8.6, 0.],
            [-27., 8.53, 9.2, 0.],
            [-13., 10.5, 11.4, 0.],
            [-5., 9.1, 10.1, 0.],
            [3., 8.1, 8.3, 0.],
        ],
    );
    m
}

pub(super) fn gaiter(p: &Palette, s: f32, wear: Equipment) -> Sculpt {
    let mut m = Sculpt::default();
    let leather = if wear.boots {
        p.leather.tone(1.41)
    } else {
        p.leather
    };
    m.profile(
        leather,
        &[
            [-37., 6.2, 7.2, 0.],
            [-33., 7., 7.6, 0.],
            [-31., 6.3, 6.6, 0.],
            [-29., 6.6, 7.1, 0.],
            [-20., 7.9, 8.3, -1.],
            [-12., 8.8, 9.2, -1.],
            [-6., 8.9, 9.2, 0.],
            [1., 7.3, 8.1, 0.],
        ],
    );
    m.profile(
        if wear.boots {
            Paint::from([132, 41, 40])
        } else {
            leather.tone(1.43)
        },
        &[
            [-13., 9.48, 10., -0.8],
            [-11., 10., 11., -0.3],
            [-5., 10.7, 11.3, 0.],
        ],
    );
    let trim = if wear.boots {
        Paint::from([168, 64, 46])
    } else {
        p.leather.tone(0.57)
    };
    m.profile(trim, &[[-7., 10.75, 11.4, 0.], [-4.8, 10.93, 11.54, 0.]]);
    m.bead(p.gold, vec3(s * 9.15, -10., 5.), Vec3::splat(1.5));
    m.profile(trim, &[[-30., 7.8, 8.3, 0.], [-27., 8.1, 8.5, 0.]]);
    for i in 0..4_u8 {
        let height = -26. + f32::from(i) * 3.5;
        let z = 7.21 + (height + 26.) * 0.063;
        for side in super::SIDES {
            m.cord(
                p.leather.tone(2.1),
                0.4,
                vec3(2.86 * side, height, z),
                vec3(-2.87 * side, height + 3.4, z + 0.29),
            );
        }
    }
    if wear.boots {
        // Brass frame and tongue sit on the outside of each boot.
        for (y, width) in [(-15., 9.1), (-28., 7.3)] {
            let center = vec3(s * width * 0.82, y, width * 0.56);
            let along = vec3(-s * 1.7, 0., 2.9);
            let up = Vec3::Y * 2.17;
            for side in super::SIDES {
                let edge = center + side * along;
                let rail = center + side * up;
                m.cord(p.gold, 0.57, edge - up, edge + up);
                m.cord(p.gold, 0.57, rail - along, rail + along);
            }
            m.cord(p.gold, 0.41, center - along, center + 0.26 * along);
        }
    }
    m
}

pub(super) fn shoe(p: &Palette, wear: Equipment) -> Sculpt {
    let mut m = Sculpt::default();
    let leather = if wear.boots {
        p.leather.tone(1.41)
    } else {
        p.leather
    };
    m.profile(
        p.ink,
        &[
            [-10., 8., 15.2, 6.],
            [-9., 9.4, 16., 6.],
            [-6.5, 9.5, 16., 6.],
        ],
    );
    let vamp = [
        (-7., 9.3, 15.8, 6., 0.48),
        (-4., 9.6, 16.3, 6., 0.95),
        (-1.6, 8.9, 15.8, 5.9, 1.65),
        (-0.5, 8.4, 13., 4.6, 0.66),
        (1.5, 8., 9.5, 1., 1.17),
        (5., 7.2, 8., 0., 0.57),
    ];
    m.painted_rings(
        16,
        vamp.len(),
        vec3(0., -7., 6.),
        Vec3::Y * 5.,
        leather,
        |i, angle| {
            let (height, width, depth, offset, shade) = vamp[i];
            let (lateral, front) = angle.sin_cos();
            let point = vec3(
                width * lateral,
                height + 0.7 * front,
                offset + depth * front,
            );
            (point, leather.tone(shade + 0.21 * (5. * angle).cos()))
        },
    );
    m.profile(
        leather.tone(1.38),
        &[[-8., 9.6, 16.4, 6.], [-6.6, 9.6, 16.32, 6.]],
    );
    if wear.boots {
        m.bead(
            p.leather.tone(1.02),
            vec3(0., -4., 16.8),
            vec3(7.7, 3.36, 5.79),
        );
    }
    m
}

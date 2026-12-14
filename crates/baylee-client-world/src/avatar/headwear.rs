//! Each occupation reads from the silhouette above the brow, even at the
//! default zoom. Their clothing dyes and human or feline traits stay visible.

use baylee_world_protocol::NpcRole;
use bevy::prelude::*;

use super::SIDES;
use super::palette::Palette;
use super::sculpt::Sculpt;

pub(super) fn add(m: &mut Sculpt, p: &Palette, role: NpcRole) {
    match role {
        NpcRole::Guide => {
            circlet(m, p);
            for s in SIDES {
                for i in 0..3_u8 {
                    let f = f32::from(i);
                    let at = vec3(s * (8. + f * 6.), 17. + f * 1.6, 22. - f * f * 2.);
                    m.oval(
                        p.gold,
                        at,
                        vec3(2.8, 5.9, 1.3),
                        Quat::from_rotation_z(-0.74 * s),
                    );
                }
            }
        }
        NpcRole::Warden => {
            m.profile(
                p.ink.mix(p.ivory, 0.22),
                &[
                    [11., 27., 26., -1.],
                    [18., 26.5, 26., -1.],
                    [26., 22., 22., -2.],
                    [30., 16., 16., -2.],
                    [32., 6., 6., -2.],
                ],
            );
            m.sweep(
                p.cloth,
                1.4,
                &[
                    (vec3(0., 25., 11.), 5.),
                    (vec3(0., 34., 6.), 5.),
                    (vec3(0., 37., -11.), 6.),
                    (vec3(0., 33., -24.), 6.),
                    (vec3(0., 25., -35.), 3.),
                    (vec3(0., 20., -39.), 0.5),
                ],
            );
            circlet(m, p);
        }
        NpcRole::Merchant => feathered_cap(m, p),
        NpcRole::Enemy => cowl(m, p),
        NpcRole::Villager => straw_hat(m, p),
    }
}

fn feathered_cap(m: &mut Sculpt, p: &Palette) {
    m.profile(
        p.hem,
        &[
            [8., 26.4, 26., -1.],
            [13., 27.5, 27., -1.],
            [17., 27., 26., -1.],
        ],
    );
    m.oval(
        p.cloth,
        vec3(-6., 20., -3.),
        vec3(32., 14., 30.),
        Quat::from_rotation_z(0.16),
    );
    m.bead(p.gold, vec3(-11., 32.6, -4.), vec3(4., 3., 4.));
    m.sweep(
        p.ivory,
        0.32,
        &[
            (vec3(16., 13., 20.), 0.7),
            (vec3(24., 20., 18.), 4.),
            (vec3(30., 28., 14.), 5.),
            (vec3(33., 36., 9.), 0.4),
        ],
    );
    m.bead(p.gold, vec3(16., 13., 20.), Vec3::splat(2.7));
}

fn cowl(m: &mut Sculpt, p: &Palette) {
    // A bandit's cowl and a folded half-mask keep the eyes legible.
    m.profile(
        p.hem,
        &[
            [-16., 24., 16., -12.],
            [1., 28., 20., -11.],
            [13., 29., 22., -8.],
            [24., 25., 22., -7.],
            [35., 9., 13., -11.],
            [36., 4., 5., -20.],
        ],
    );
    for s in SIDES {
        m.sweep(
            p.cloth,
            0.86,
            &[
                (vec3(s * 25., -18., 2.), 5.),
                (vec3(s * 23., 6., 8.), 6.),
                (vec3(s * 16., 17., 13.), 8.),
                (vec3(s * 8., 21., 14.5), 9.),
                (vec3(0., 23., 14.), 9.),
            ],
        );
    }
    m.profile(
        p.ink,
        &[
            [-24., 9., 12., 6.],
            [-17., 20., 19., 6.],
            [-11., 23., 22., 5.],
            [-6., 22., 22., 5.],
        ],
    );
    m.sweep(
        p.cloth,
        0.95,
        &[
            (vec3(-17., -9., 20.), 0.72),
            (vec3(-10., -11., 25.3), 0.88),
            (vec3(0., -13., 26.8), 0.88),
            (vec3(10., -11., 25.3), 0.88),
            (vec3(17., -9., 20.), 0.72),
        ],
    );
}

fn straw_hat(m: &mut Sculpt, p: &Palette) {
    m.profile(
        p.gold.tone(0.75),
        &[
            [12., 37., 35., -1.],
            [14., 37., 35., -1.],
            [15., 27., 27., -1.],
            [26., 24., 24., -1.],
            [30., 19., 18., -1.],
        ],
    );
    m.profile(p.cloth, &[[15., 27.5, 27.5, -1.], [21., 26.2, 26.2, -1.]]);
}

fn circlet(m: &mut Sculpt, p: &Palette) {
    m.profile(
        p.gold,
        &[
            [10.7, 27.3, 25.9, -0.5],
            [13.2, 27.9, 26.7, -0.5],
            [14.5, 26.9, 26.1, -0.5],
        ],
    );
    m.bead(p.gold, vec3(0., 13., 25.7), vec3(5., 6.2, 2.1));
    m.bead(p.jewel, vec3(0., 13., 27.), vec3(2.5, 3.8, 2.));
}

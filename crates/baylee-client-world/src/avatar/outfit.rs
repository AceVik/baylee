//! Clothes are cut around the same joint locations for the traveller and
//! the town professions. Cloth, trim and fasteners share the skin's draw call.

use baylee_world_protocol::{NpcRole, People};
use bevy::prelude::*;

use super::palette::{Paint, Palette};
use super::sculpt::Sculpt;
use super::{Equipment, SIDES, tailoring};

pub(super) fn tunic(p: &Palette, job: Option<NpcRole>, wear: Equipment) -> Sculpt {
    let mut m = Sculpt::default();
    let linen = matches!(job, Some(NpcRole::Merchant | NpcRole::Villager));
    let coat = if linen { p.ivory } else { p.cloth };
    m.profile(
        p.skin,
        &[[41., 9., 9., 0.], [51., 8., 8., 0.], [60., 9., 9., 1.]],
    );
    tailoring::coat(&mut m, coat);
    for s in SIDES {
        let piping = |x, y, z| (vec3(s * x, y, z), 0.72);
        m.sweep(
            p.gold,
            0.7,
            &[
                piping(3., 12., 11.7),
                piping(4., 24., 12.7),
                piping(8.5, 34., 13.1),
                piping(12., 40., 12.3),
            ],
        );
    }
    if linen {
        bib(&mut m, p);
    } else {
        satchel(&mut m, p);
    }
    m.profile(
        p.leather,
        &[
            [5., 18.9, 13.9, 0.],
            [6., 19.7, 14.6, 0.],
            [12., 18.5, 13.9, 0.],
            [13., 17.4, 13., 0.],
        ],
    );
    m.bead(p.gold, vec3(0., 8., 14.5), vec3(5., 4.7, 1.6));
    m.bead(p.hem, vec3(0., 8., 15.6), vec3(3.35, 3.1, 1.));
    for s in SIDES {
        m.bead(p.gold, vec3(9. * s, 8.5, 12.25), Vec3::splat(1.));
    }
    let scarf = if linen {
        p.cloth
    } else {
        p.hem.mix(p.cloth, 0.18)
    };
    tailoring::scarf(&mut m, p, scarf);
    if wear.charm {
        // The Lantern Charm's oak-leaf cage surrounds an amber core.
        let here = vec3(0., 24., 17.6);
        for s in SIDES {
            m.cord(p.gold, 0.48, vec3(10. * s, 38., 15.5), here + Vec3::Y * 4.);
            m.sweep(
                p.gold,
                0.87,
                &[
                    (here + Vec3::Y * 4.7, 0.72),
                    (here + vec3(2.56 * s, 2.4, 1.6), 0.6),
                    (here + vec3(3.21 * s, -0.5, 1.65), 0.45),
                    (here + vec3(2.37 * s, -2.7, 1.35), 0.52),
                    (here - Vec3::Y * 4.3, 0.65),
                ],
            );
            m.oval(
                p.gold,
                here + vec3(s * 1.76, 2.77, 2.13),
                vec3(1., 2.61, 0.65),
                Quat::from_rotation_z(s * 0.81),
            );
        }
        m.bead(Paint::from([254, 172, 44]), here, vec3(3.26, 3.88, 2.86));
        m.bead(
            Paint::from([255, 242, 165]),
            here + Vec3::Z * 2.46,
            vec3(1.34, 1.72, 0.74),
        );
        m.bead(p.gold, here - Vec3::Y * 4.66, vec3(1.27, 1.88, 1.27));
    }
    m
}

pub(super) fn hem(p: &Palette, job: Option<NpcRole>) -> Sculpt {
    let mut m = Sculpt::default();
    let linen = matches!(job, Some(NpcRole::Merchant | NpcRole::Villager));
    let coat = if linen { p.ivory } else { p.cloth };
    tailoring::skirt(&mut m, p, coat);
    if linen {
        apron(&mut m, p);
    } else {
        for s in SIDES {
            m.cord(
                p.gold,
                0.72,
                vec3(6. * s, -13., 18.6),
                vec3(3. * s, 0., 12.),
            );
        }
    }
    m
}

fn apron(m: &mut Sculpt, p: &Palette) {
    m.sweep(
        p.cloth,
        0.1,
        &[
            (vec3(0., -23., 21.3), 12.8),
            (vec3(0., -14., 19.2), 13.67),
            (vec3(0., 0., 12.), 10.2),
        ],
    );
    m.cord(
        p.gold,
        0.7,
        vec3(-12.4, -20.3, 21.8),
        vec3(12.4, -20.3, 21.8),
    );
}

fn bib(m: &mut Sculpt, p: &Palette) {
    m.sweep(
        p.cloth,
        0.1,
        &[(vec3(0., 11., 12.6), 10.2), (vec3(0., 32., 13.7), 9.2)],
    );
    for s in SIDES {
        m.cord(
            p.cloth,
            1.62,
            vec3(7. * s, 30., 13.2),
            vec3(14.5 * s, 43., 9.2),
        );
    }
}

fn satchel(m: &mut Sculpt, p: &Palette) {
    m.sweep(
        p.leather,
        0.58,
        &[
            (vec3(-17., 4., 6.), 2.8),
            (vec3(-10., 15., 10.8), 3.),
            (vec3(0., 27., 14.), 3.),
            (vec3(13., 37., 11.8), 3.),
            (vec3(19., 44., 6.), 3.),
        ],
    );
    let at = vec3(-18.9, 2., 5.);
    m.bead(p.leather.tone(0.65), at, vec3(7., 10.3, 8.));
    m.bead(
        p.leather.tone(1.21),
        at + vec3(0., 3.7, 0.8),
        vec3(7.7, 6., 8.7),
    );
    m.bead(p.gold, at + vec3(0., 1.2, 9.), Vec3::splat(1.6));
}

/// Cut the cape in a shallow arc. Opening width, folds, trim and the split
/// hem use a common surface so the coloured bands follow the waving cloth.
pub(super) fn mantle(p: &Palette, job: Option<NpcRole>) -> Sculpt {
    let mut m = Sculpt::default();
    let short = matches!(job, Some(NpcRole::Merchant | NpcRole::Villager));
    let length = if short {
        28.
    } else {
        match p.people {
            People::Catfolk => 49.,
            People::Dwarf => 61.,
            People::Human => 71.,
            People::Elf => 84.,
        }
    };
    let width = |t: f32| 25. + 10. * t - 7. * (1. - t).powi(3);
    let point = |t: f32, x: f32, side: f32| {
        let pleat = (x * 15. + t * 0.72).cos();
        let scallop = 1.9 * pleat + 1.37 * (x * 21.).sin() + 2.4 * x;
        let y = -t * (length - x.abs() * 9. - scallop);
        let z = -5. - t * 11. + 10. * x * x - (1.36 + t) * pleat + side;
        vec3(x * width(t), y, z)
    };
    for (from, to, dye) in [
        (0., 0.15, p.cloth),
        (0.15, 0.31, p.cloth),
        (0.31, 0.58, p.cloth),
        (0.58, 0.83, p.cloth),
        (0.83, 0.86, p.gold),
        (0.86, 0.97, p.hem),
        (0.97, 1., p.gold),
    ] {
        for s in SIDES {
            m.painted_panel(36, |f| {
                let x = s * (1. - 2. * f);
                [from, to].map(|t| {
                    let ridge = (x * 15. + t * 0.72).cos();
                    let shadow = 0.98 - 0.42 * (t - 0.33).abs() - 0.12 * x.abs();
                    (point(t, x, s), dye.tone(shadow + ridge * 0.29))
                })
            });
            m.panel(1, dye, |f| {
                let t = from + (to - from) * f;
                [point(t, s, s), point(t, s, -s)]
            });
        }
    }
    for (t, side, color) in [(0., 1., p.cloth), (1., -1., p.gold)] {
        m.panel(36, color, |f| {
            let x = 2. * f - 1.;
            [point(t, x, side), point(t, x, -side)]
        });
    }
    if !short {
        // The embroidered sun follows every fold, even at the long tips.
        let stitch = |offset: Vec2| {
            let t = 0.46 - offset.y / length;
            point(t, offset.x / width(t), -1.42)
        };
        for i in 0..8_u8 {
            let axis = Vec2::from_angle(f32::from(i) * std::f32::consts::FRAC_PI_4);
            let reach = if i % 2 == 0 { 14. } else { 9. };
            m.panel(6, p.gold, |f| {
                let mid = axis * (5. + f * (reach - 5.));
                let edge = axis.perp() * (2.1 - f * 2.);
                [stitch(mid + edge), stitch(mid - edge)]
            });
        }
        m.bead(p.gold, stitch(Vec2::ZERO), vec3(4., 4., 1.5));
        m.bead(p.ivory, stitch(Vec2::ZERO) - Vec3::Z, vec3(2.4, 2.4, 1.3));
    }
    m
}

pub(super) fn tail(p: &Palette) -> Sculpt {
    let mut m = Sculpt::default();
    let path = [
        (vec3(0., 0., 0.), 4.6),
        (vec3(2., -7., -17.), 5.2),
        (vec3(8., -14., -30.), 5.),
        (vec3(18., -15., -41.), 5.3),
        (vec3(28., -12., -46.), 5.6),
        (vec3(36., -6., -48.), 5.8),
        (vec3(41., 3., -49.), 5.2),
        (vec3(42., 10., -50.), 4.5),
        (vec3(41., 15., -50.), 1.),
    ];
    m.sweep(p.skin, 1., &path);
    for &(a, b, paint) in &[
        (2, 3, p.skin.tone(0.6)),
        (4, 5, p.skin.tone(0.6)),
        (6, 8, p.ivory),
    ] {
        let mut stripe = path;
        for (_, r) in &mut stripe {
            *r += 0.41;
        }
        m.sweep(paint, 1., &stripe[a..=b]);
    }
    m
}

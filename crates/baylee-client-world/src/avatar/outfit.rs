//! Clothes are cut around the same joint locations for the traveller and
//! the town professions. Cloth, trim and fasteners share the skin's draw call.

use baylee_world_protocol::{Gender, Item, NpcRole, People};
use bevy::prelude::*;

use super::finish::{Mantle, Setting};
use super::palette::Palette;
use super::sculpt::Sculpt;
use super::{Equipment, SIDES, tailoring};

pub(super) fn neck(m: &mut Sculpt, p: &Palette) {
    m.profile(
        p.skin.tone(0.78),
        &[
            [41., 8., 8., 0.],
            [51., 5.6, 6., 0.],
            [57., 5.8, 5.7, 1.6],
            [60., 5., 5., 2.],
        ],
    );
}

pub(super) fn tunic(
    p: &Palette,
    job: Option<NpcRole>,
    wear: Equipment,
    with_scarf: bool,
) -> Sculpt {
    let mut m = Sculpt::default();
    let linen = matches!(job, Some(NpcRole::Merchant | NpcRole::Villager));
    let coat = if linen { p.ivory } else { p.cloth };
    neck(&mut m, p);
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
    tailoring::belt(&mut m, p);
    let scarf = if linen {
        p.cloth
    } else {
        p.hem.mix(p.cloth, 0.18)
    };
    if with_scarf {
        tailoring::scarf(&mut m, p, scarf);
    }
    if let Some(item) = wear.charm {
        charm(&mut m, p, item);
    }
    m
}

pub(super) fn charm(m: &mut Sculpt, p: &Palette, item: Item) {
    let Setting { metal, gem, glint } = Setting::new(p, item);
    // The Lantern Charm's oak-leaf cage surrounds an amber core.
    let pendant = p.gender == Gender::Feminine;
    let here = vec3(0., if pendant { 21. } else { 24. }, 17.6);
    for s in SIDES {
        m.cord(metal, 0.48, vec3(10. * s, 38., 15.5), here + Vec3::Y * 4.);
        m.sweep(
            metal,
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
            metal,
            here + vec3(s * 1.76, 2.77, 2.13),
            vec3(1., 2.61, 0.65),
            Quat::from_rotation_z(s * 0.81),
        );
    }
    let cut = if pendant {
        vec3(2.56, 4.45, 2.86)
    } else {
        vec3(3.43, 3.39, 2.86)
    };
    m.bead(gem, here, cut);
    m.bead(glint, here + Vec3::Z * 2.46, vec3(1.34, 1.72, 0.74));
    m.bead(metal, here - Vec3::Y * 4.66, vec3(1.27, 1.88, 1.27));
}

pub(super) fn hem(p: &Palette, job: Option<NpcRole>) -> Sculpt {
    let mut m = Sculpt::default();
    let linen = matches!(job, Some(NpcRole::Merchant | NpcRole::Villager));
    let coat = if linen { p.ivory } else { p.cloth };
    tailoring::skirt(&mut m, p, coat);
    if linen {
        apron(&mut m, p);
    } else if p.gender == Gender::Feminine {
        for side in SIDES {
            m.cord(
                p.gold,
                0.61,
                vec3(side * 13.8, -14., 18.7),
                vec3(side * 4., 0., 12.),
            );
        }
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
            (vec3(15., 40., 4.5), 1.8),
        ],
    );
    let at = vec3(-18.9, 2., 5.);
    m.bead(p.leather.tone(0.65), at, vec3(7., 10.3, 8.));
    m.bead(
        p.leather.tone(1.21),
        at + vec3(0., 3.7, 0.8),
        vec3(7.7, 6., 8.7),
    );
    for side in SIDES {
        m.cord(
            p.leather.tone(0.52),
            0.86,
            at + vec3(3.3 * side, 7., 8.1),
            at + vec3(3.3 * side, -5., 7.7),
        );
    }
    m.bead(p.gold, at + vec3(0., 1.2, 9.), Vec3::splat(1.6));
}

/// Cut the cape in a shallow arc. Opening width, folds, trim and the split
/// hem use a common surface so the coloured bands follow the waving cloth.
pub(super) fn mantle(p: &Palette, job: Option<NpcRole>, finish: Option<Mantle>) -> Sculpt {
    let mut m = Sculpt::default();
    let short = matches!(job, Some(NpcRole::Merchant | NpcRole::Villager));
    let (dye, trim, metal) = finish.map_or((p.cloth, p.hem, p.gold), |f| (f.dye, f.fur, f.metal));
    let sheen = finish.map_or(0., |f| f.sheen);
    let length = if short {
        28.
    } else {
        match p.people {
            People::Catfolk | People::Foxfolk => 49.,
            People::Dwarf => 61.,
            People::Human | People::Vampire => 71.,
            People::Elf | People::Riverfolk => 84.,
            People::Stoneborn => 78.,
        }
    };
    let fitted = p.gender == Gender::Feminine;
    let width = |t: f32| {
        if fitted {
            18. + 16. * t * t
        } else {
            26. + 9. * t - 8. * (1. - t).powi(3)
        }
    };
    let point = |t: f32, x: f32, side: f32| {
        let pleat = (x * 15. + t * 0.72).cos();
        let edge = if fitted { (1. - x.abs()) * 8. } else { 2.4 * x };
        let scallop = 1.9 * pleat + 1.37 * (x * 21.).sin() + edge;
        let y = -t * (length - x.abs() * 9. - scallop);
        let z = -5. - t * 11. + 10. * x * x - (1.36 + t) * pleat + side;
        vec3(x * width(t), y, z)
    };
    for (from, to, dye) in [
        (0., 0.15, dye),
        (0.15, 0.31, dye),
        (0.31, 0.58, dye),
        (0.58, 0.83, dye),
        (0.83, 0.86, metal),
        (0.86, 0.97, trim),
        (0.97, 1., metal),
    ] {
        for s in SIDES {
            m.painted_panel(36, |f| {
                let x = s * (1. - 2. * f);
                [from, to].map(|t| {
                    let ridge = (x * 15. + t * 0.72).cos();
                    let shadow = 0.98 - 0.42 * (t - 0.33).abs() - 0.12 * x.abs();
                    // The hanging cloth picks up its lining colour on the
                    // ridges, most strongly near the split hem.
                    let thread = if sheen > 0. && from < 0.83 {
                        dye.mix(trim, sheen * t * t * (0.32 + 0.56 * ridge.max(0.)))
                    } else {
                        dye
                    };
                    (point(t, x, s), thread.tone(shadow + ridge * 0.29))
                })
            });
            m.panel(1, dye, |f| {
                let t = from + (to - from) * f;
                [point(t, s, s), point(t, s, -s)]
            });
        }
    }
    for (t, side, color) in [(0., 1., dye), (1., -1., metal)] {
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
            m.panel(6, metal, |f| {
                let mid = axis * (5. + f * (reach - 5.));
                let edge = axis.perp() * (2.1 - f * 2.);
                [stitch(mid + edge), stitch(mid - edge)]
            });
        }
        m.bead(metal, stitch(Vec2::ZERO), vec3(4., 4., 1.5));
        m.bead(p.ivory, stitch(Vec2::ZERO) - Vec3::Z, vec3(2.4, 2.4, 1.3));
    }
    m
}

pub(super) fn tail(p: &Palette) -> Sculpt {
    if p.people == People::Foxfolk {
        return super::features::brush(p);
    }
    let mut m = Sculpt::default();
    // One uninterrupted centreline carries the stripes around the curl.
    let path = |t: f32| {
        vec3(
            41. * (1.95 * t).sin().powi(2),
            -14. * (4.15 * t).sin() + 8. * t.powi(4),
            -49. * (1.45 * t).sin(),
        )
    };
    m.painted_rings(10, 29, path(0.), path(1.02), p.skin, |i, angle| {
        let t = i as f32 / 28.;
        let tangent = (path(t + 0.001) - path(t - 0.001)).normalize();
        let front = Vec3::X.cross(tangent).normalize();
        let across = tangent.cross(front);
        let radius = (4.4 - 0.9 * t) * (1. - 0.78 * t.powi(21));
        let fur = 1. + 0.067 * (angle * 4. + t * 9.).cos();
        let point = path(t) + (across * angle.sin() + front * angle.cos()) * radius * fur;
        let stripe = (t * 29. + angle.sin()).cos().max(0.);
        let tone = if i >= 25 {
            p.ivory
        } else {
            p.skin.tone(1. - 0.62 * stripe)
        };
        (point, tone.tone(0.8 + 0.21 * angle.cos()))
    });
    m
}

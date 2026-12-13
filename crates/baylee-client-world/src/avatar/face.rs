//! The head uses a common sculpting space centred on the eye line. The rig
//! fits it to the neck of each ancestry. Small features use the same surface
//! as the skull, so their roots stay buried as the cheek and jaw change.

use baylee_world_protocol::People;
use bevy::prelude::*;

use super::SIDES;
use super::palette::{Paint, Palette};
use super::sculpt::Sculpt;

// Height, half-width, depth, forward offset. The flattened cheeks narrow
// into the jaw below the zygomatic arch.
const SKULL: [[f32; 4]; 20] = [
    [-22., 4., 4.3, 12.],
    [-21., 7., 8., 10.1],
    [-19., 11.5, 12., 6.8],
    [-17., 14.2, 14., 4.3],
    [-15., 15.6, 15., 3.8],
    [-13., 16.7, 16., 3.3],
    [-11., 17.4, 17., 2.4],
    [-9., 18.5, 18., 1.3],
    [-7., 19.5, 18.8, 0.6],
    [-5., 20.5, 19.1, 0.6],
    [-3., 21.3, 19.6, 0.4],
    [-1.5, 21.4, 19.6, 0.3],
    [0., 21.35, 19.7, 0.2],
    [1.5, 21.5, 20., 0.1],
    [3., 21.6, 20.3, 0.],
    [6., 21.8, 20.7, -0.5],
    [10., 21.6, 21., -1.],
    [16., 19.9, 19.7, -1.7],
    [21., 15., 14.9, -1.],
    [24., 7., 8., -1.],
];

fn width(people: People, y: f32, radius: f32) -> f32 {
    let taper = ((-y - 4.) / 13.).clamp(0., 1.);
    radius
        * match people {
            People::Elf => 1. - 0.22 * taper,
            People::Dwarf => 1. + 0.22 * taper,
            People::Catfolk => 1. + 0.13 * taper,
            People::Human => 1.,
        }
}

/// A smooth brush stroke with compact support.
fn soft(x: f32, y: f32) -> f32 {
    (1. - x * x - y * y).max(0.).powi(2)
}

fn relief(x: f32, y: f32) -> (f32, f32) {
    let u = x.abs();
    let socket = soft((u - 8.3) / 7.3, y / 4.1);
    let arch = soft((u - 8.) / 10., (y - 3.2) / 3.);
    let cheek = soft((u - 13.) / 9., (y + 4.) / 5.);
    let hollow = soft((u - 13.5) / 8., (y + 10.) / 6.);
    let depth = 1.3 * cheek + 0.94 * arch - 1.32 * socket - 1.1 * hollow;
    let value = 1. + 0.13 * cheek + 0.11 * arch - 0.55 * socket - 0.22 * hollow;
    (depth, value)
}

pub(super) fn head(p: &Palette) -> Sculpt {
    let mut m = Sculpt::default();
    let shade = p.skin.mix(Paint::from([144, 48, 36]), 0.28);
    m.painted_rings(
        40,
        SKULL.len(),
        vec3(0., -22.4, 12.),
        vec3(0., 25., -1.),
        p.skin,
        |i, a| {
            let [y, radius, depth, offset] = SKULL[i];
            let (lateral, front) = a.sin_cos();
            let x = width(p.people, y, radius) * lateral;
            let (carve, tone) = if front > 0. { relief(x, y) } else { (0., 0.86) };
            let flush = soft((x.abs() - 13.) / 8., (y + 5.8) / 5.);
            let jaw = ((y + 23.) / 6.).clamp(0.52, 1.);
            let temple = if p.people == People::Elf { 0.3 } else { 0.17 };
            let shadow = jaw * (1. - temple * lateral.abs().powi(3));
            (
                vec3(x, y, offset + depth * front + carve),
                p.skin.mix(shade, flush).tone(tone * shadow),
            )
        },
    );
    if p.feline {
        super::features::muzzle(&mut m, p);
    } else {
        features(&mut m, p);
    }
    for s in SIDES {
        super::features::ear(&mut m, p, s);
        let thick = if p.people == People::Dwarf { 1.6 } else { 0.89 };
        let lift = if p.people == People::Elf { 1.7 } else { 0. };
        m.sweep(
            p.hair.tone(0.48).mix(p.ink, 0.25),
            0.76,
            &[
                (vec3(s * 3.5, 2.15, 20.16), thick * 0.35),
                (vec3(s * 6., 2.78, 20.39), thick),
                (vec3(s * 10., 3.6 + lift * 0.25, 18.65), thick * 0.95),
                (vec3(s * 13.2, 3.66 + lift * 0.63, 16.28), thick * 0.66),
                (vec3(s * 16.5, 2.64 + lift, 13.37), 0.08),
            ],
        );
    }
    m
}

fn features(m: &mut Sculpt, p: &Palette) {
    let broad = match p.people {
        People::Dwarf => 1.34,
        People::Elf => 0.81,
        People::Human | People::Catfolk => 1.,
    };
    let warm = p.skin.mix(Paint::from([175, 57, 48]), 0.12);
    m.profile(
        warm,
        &[
            [-9.7, 0.6, 1.4, 19.7],
            [-8.7, 2.55 * broad, 2.55, 20.35],
            [-7.65, 3.02 * broad, 3.44, 21.25],
            [-6.4, 2.75 * broad, 3.22, 21.2],
            [-3., 2.2, 2.6, 20.44],
            [0., 2.5, 1.85, 19.8],
            [3.8, 3.2, 1.3, 19.15],
        ],
    );
    for s in SIDES {
        m.bead(
            warm,
            vec3(s * 2.55 * broad, -8.13, 20.17),
            vec3(1.7, 1.38, 1.9),
        );
        m.bead(
            p.ink.mix(p.skin, 0.1),
            vec3(s * 2.2 * broad, -8.86, 21.72),
            vec3(0.86, 0.37, 0.44),
        );
    }
    // Cupid's bow, the dark parting and a lower lip catching reflected light.
    let rose = p.skin.mix(Paint::from([137, 40, 37]), 0.46);
    for (row, paint) in [rose.tone(0.66), p.ink.mix(rose, 0.23), rose]
        .into_iter()
        .enumerate()
    {
        m.painted_panel(16, |f| {
            let t = f * 2. - 1.;
            let crown = (1. - t * t).max(0.026);
            let y = -13.56 + 0.38 * t * t - 0.18 * (t * 6.).cos();
            let arch = 18.34 + 1.86 * crown;
            let lip = |offset, depth| vec3(6. * t, y + crown * offset, arch + crown * depth);
            let shape = [
                lip(1.16 + 0.32 * (t * 7.).sin().abs(), -0.87),
                lip(0.12, 0.36),
                lip(-0.2, 0.32),
                lip(-1.54, -0.88),
            ];
            [
                (shape[row + 1], paint.tone(0.77)),
                (shape[row], paint.tone(1.17)),
            ]
        });
    }
}

/// The lids meet along the eye line. Compress this one joint to blink,
/// leaving brows, sockets and the little metal ear pendants in place.
pub(super) fn eyes(p: &Palette) -> Sculpt {
    let mut m = Sculpt::default();
    for s in SIDES {
        let turn = Quat::from_rotation_y(s * 0.371);
        let at = vec3(s * 8.22, 0., 18.04);
        let ridge = if p.feline { 1.86 } else { 1.36 };
        let tilt = if p.feline || p.people == People::Elf {
            1.
        } else {
            0.4
        };
        let point = |t: f32, layer: f32, y: f32| {
            at + turn * vec3(4.62 * t, y + tilt * t * s, 0.94 - 1.0 * t * t + layer)
        };
        let white = if p.feline {
            p.eye.mix(p.ivory, 0.38)
        } else {
            p.ivory.mix(Paint::from([246, 235, 223]), 0.68)
        };
        m.painted_panel(16, |f| {
            let t = 2. * f - 1.;
            let h = ridge * (1. - t * t).max(0.018);
            [
                (point(t, 0., -h * 0.79), white),
                (point(t, 0., h), white.tone(0.53)),
            ]
        });
        let iris = at + turn * vec3(-0.23 * s, 0., 0.95);
        for (z, w, h, color) in [
            (0., ridge * 1.2, ridge, p.ink),
            (0.17, ridge, ridge * 0.9, p.eye.tone(1.4)),
            (
                0.32,
                if p.feline { 0.39 } else { 0.79 },
                ridge * 0.72,
                p.ink.tone(0.15),
            ),
        ] {
            m.oval(color, iris + turn * Vec3::Z * z, vec3(w, h, 0.24), turn);
        }
        m.bead(
            Paint::from([255; 3]),
            iris + turn * vec3(-0.53, 0.45, 0.61),
            Vec3::splat(0.27),
        );
        for upper in SIDES {
            let lid = if upper > 0. { p.ink } else { p.skin.tone(0.37) };
            m.panel(16, lid, |f| {
                let t = f * 2. - 1.;
                let h = ridge * (1. - t * t) * if upper > 0. { 1. } else { -0.79 };
                let edge: f32 = if upper > 0. { 0.68 } else { -0.37 };
                [
                    point(t, 0.23, h + edge.min(0.)),
                    point(t, 0.23, h + edge.max(0.)),
                ]
            });
        }
    }
    m
}

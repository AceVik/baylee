//! The head uses a common sculpting space centred on the eye line. The rig
//! fits it to the neck of each ancestry. Small features use the same surface
//! as the skull, so their roots stay buried as the cheek and jaw change.

use baylee_world_protocol::{Gender, People};
use bevy::prelude::*;

use super::SIDES;
use super::palette::{Paint, Palette};
use super::sculpt::Sculpt;

mod gaze;
pub(super) use gaze::eyes;

// Height, half-width, depth, forward offset. The flattened cheeks narrow
// into the jaw below the zygomatic arch.
const SKULL: [[f32; 4]; 24] = [
    [-22., 4., 4.3, 12.],
    [-21., 7., 8., 10.1],
    [-19., 11.5, 12., 6.8],
    [-17., 14.2, 14., 4.3],
    [-15., 15.6, 15., 3.8],
    [-13., 16.7, 16., 3.3],
    [-11., 17.4, 17., 2.4],
    [-10., 17.95, 17.5, 1.85],
    [-9.35, 18.3, 17.85, 1.5],
    [-8.75, 18.62, 18.1, 1.21],
    [-8., 19., 18.4, 0.95],
    [-7.25, 19.38, 18.7, 0.69],
    [-6.25, 19.86, 18.98, 0.54],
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

pub(super) fn width(p: &Palette, y: f32, radius: f32) -> f32 {
    let taper = ((-y - 3.) / 15.).clamp(0., 1.);
    let jaw = match p.people {
        People::Elf => -0.13,
        People::Dwarf => 0.17,
        People::Catfolk => 0.13,
        People::Human => 0.,
    };
    let chin = match p.gender {
        Gender::Masculine | Gender::Legacy => 0.094,
        Gender::Feminine => -0.065,
    };
    let line = match p.face {
        1 => -0.13 * taper + 0.045 * soft(0., (y + 4.) / 5.),
        2 => 0.085 * soft(0., (y + 11.) / 11.),
        3 => 0.096 * taper,
        4 => -0.089 * soft(0., (y + 5.) / 16.),
        5 => 0.035 * soft(0., (y + 2.) / 7.) - 0.165 * taper,
        6 => 0.135 * soft(0., (y + 15.) / 7.) - 0.034 * soft(0., (y + 8.) / 4.),
        7 => 0.04 * soft(0., (y + 9.) / 8.) - 0.074 * taper,
        _ => 0.,
    };
    // Broad dwarven jaws and the angular face preset can otherwise flare
    // out beyond the cheekbone, while narrow elven chins collapse to a point.
    let angle = soft(0., (y + 14.) / 6.);
    radius * (1. + (jaw + chin) * taper + line + chin * angle * 0.45).clamp(0.72, 1.31)
}

/// A smooth brush stroke with compact support.
fn soft(x: f32, y: f32) -> f32 {
    (1. - x * x - y * y).max(0.).powi(2)
}

/// Shape the bridge, nose tip, wings and nostril shadows directly in the
/// facial surface. They share the cheek normals even in a three-quarter view.
fn nose(p: &Palette, u: f32, y: f32) -> (f32, f32) {
    if p.feline || u > 8. || !(-11.0..5.).contains(&y) {
        return (0., 0.);
    }
    let (breadth, rise, length) = match p.gender {
        Gender::Feminine => (0.91, 0.34, 0.89),
        Gender::Masculine | Gender::Legacy => (1.06, -0.17, 1.07),
    };
    let width = breadth
        * match p.people {
            People::Dwarf => 1.28,
            People::Elf => 0.89,
            People::Human | People::Catfolk => 1.,
        }
        * match p.face {
            1 | 4 => 0.89,
            3 | 6 => 1.09,
            5 => 0.94,
            _ => 1.,
        };
    let x = u / width;
    let h = y - rise;
    let bridge = soft(x / 3.72, (h + 3.41) / 7.19);
    let tip = soft(x / 3.17, (h + 7.33) / 2.67);
    let wing = soft((x - 2.65) / 2.34, (h + 8.02) / 1.77);
    let base = soft(x / 4.7, (h + 8.95) / 1.25);
    let nostril = soft((x - 1.97) / 1.33, (h + 8.68) / 0.97);
    let depth = (2.91 * bridge + 3.99 * tip + 2.14 * wing - 0.32 * nostril) * length;
    let tone = 0.08 * bridge + 0.13 * tip - 0.32 * base - 0.6 * nostril;
    (depth, tone)
}

fn relief(p: &Palette, x: f32, y: f32) -> (f32, f32) {
    let u = x.abs();
    let socket = soft((u - 8.3) / 7.3, y / 4.8);
    let arch = soft((u - 8.) / 10., (y - 3.2) / 3.);
    let (brow, lift, jaw) = match p.gender {
        Gender::Masculine | Gender::Legacy => (0.93, 0., 0.88),
        Gender::Feminine => (0.49, 0.64, 0.39),
    };
    let cheek = soft((u - 11.85) / 9.7, (y + 5.6 - lift) / 6.7);
    let hollow = soft((u - 13.5) / 8., (y + 11.) / 6.);
    let chin = soft(u / 7., (y + 19.) / 3.8);
    let fold = soft(u / 5., (y + 16.) / 2.5);
    let contrast = match p.face {
        1 => 1.26,
        2 => 0.44,
        3 => 1.11,
        4 => 0.72,
        5 => 1.09,
        6 => 1.45,
        7 => 0.84,
        _ => 1.,
    };
    let depth = (1.22 * cheek - 0.65 * hollow) * contrast + brow * arch - 1.09 * socket
        + jaw * chin
        - 0.36 * fold;
    let value =
        1. + (0.075 * cheek - 0.14 * hollow) * contrast + 0.09 * arch - 0.32 * socket - 0.19 * fold;
    let (nose, shade) = nose(p, u, y);
    (depth + nose, value + shade)
}

/// Place fine details on the same ellipse as the surrounding skin. The
/// features are sampled between skull rows, only when building a costume.
pub(super) fn surface(p: &Palette, x: f32, y: f32) -> Vec3 {
    let i = SKULL
        .partition_point(|row| row[0] < y)
        .clamp(1, SKULL.len() - 1);
    let a = SKULL[i - 1];
    let b = SKULL[i];
    let t = (y - a[0]) / (b[0] - a[0]);
    let mix = |j: usize| a[j] + (b[j] - a[j]) * t;
    let front = (1. - (x / width(p, y, mix(1))).powi(2)).max(0.).sqrt();
    vec3(x, y, mix(3) + mix(2) * front + relief(p, x, y).0)
}

pub(super) fn head(p: &Palette) -> Sculpt {
    let mut m = Sculpt::default();
    let shade = p.skin.flush(if p.face == 7 { 0.55 } else { 0.31 });
    m.painted_rings(
        40,
        SKULL.len(),
        vec3(0., -22.4, 12.),
        vec3(0., 25., -1.),
        p.skin,
        |i, a| {
            let [y, radius, depth, offset] = SKULL[i];
            // Concentrate the same number of columns around the bridge
            // and lips. The rear cranium needs fewer samples than the nose.
            let (lateral, front) = (a - 0.59 * a.sin() - 0.075 * (2. * a).sin()).sin_cos();
            let x = width(p, y, radius) * lateral;
            let (carve, tone) = if front > 0. {
                relief(p, x, y)
            } else {
                (0., 0.86)
            };
            let flush =
                soft((x.abs() - 11.) / 8., (y + 6.5) / 5.8) + 0.62 * soft(x / 4., (y + 7.4) / 2.9);
            let jaw = ((y + 23.) / 6.).clamp(0.52, 1.);
            let temple = if p.people == People::Elf { 0.3 } else { 0.17 };
            let shadow = jaw * (1. - temple * lateral.abs().powi(3));
            let beard = super::features::stubble(p, x, y);
            let paint = p.skin.mix(shade, flush).mix(p.hair.tone(0.34), beard);
            (
                vec3(x, y, offset + depth * front + carve),
                paint.tone(tone * shadow),
            )
        },
    );
    if p.feline {
        super::features::muzzle(&mut m, p);
    } else {
        lips(&mut m, p);
    }
    for s in SIDES {
        super::features::ear(&mut m, p, s);
        brow(&mut m, p, s);
    }
    if p.face == 3 {
        old_scar(&mut m, p);
    } else if p.face == 7 {
        freckles(&mut m, p);
    }
    m
}

fn brow(m: &mut Sculpt, p: &Palette, s: f32) {
    let (weight, arch, base) = match p.gender {
        Gender::Feminine => (0.66, 1.63, 3.36),
        Gender::Masculine | Gender::Legacy => (0.91, 1.14, 2.94),
    };
    let thick = weight * if p.people == People::Dwarf { 1.29 } else { 1. };
    let lift = if p.people == People::Elf { 1.46 } else { 0.42 };
    let brow = p.hair.tone(0.44).mix(p.ink, 0.41);
    let expression = match p.face {
        1 | 6 => 0.83,
        2 | 4 => -0.48,
        3 if s < 0. => 0.72,
        5 => 0.47,
        _ => 0.,
    };
    m.painted_panel(20, |f| {
        let t = f * s + (1. - s) * 0.5;
        let x = s * (3.78 + 12.22 * t);
        let y = base
            + lift * t
            + expression * (t - 0.5)
            + arch * (std::f32::consts::PI * t.powf(1.38)).sin();
        let w = thick * (0.23 + 0.77 * (t * 7.).min(1.)) * (1. - 0.93 * t.powi(2));
        let tint = brow.mix(p.skin, 0.21 * (1. - t * 5.).max(0.));
        [
            (surface(p, x, y - w) + Vec3::Z * 0.25, tint.tone(0.64)),
            (
                surface(p, x, y + w) + Vec3::Z * 0.18,
                tint.tone(1.17 + 0.21 * (t * 56.).sin()),
            ),
        ]
    });
}

fn freckles(mesh: &mut Sculpt, p: &Palette) {
    let pigment = p.skin.flush(0.75).tone(0.44);
    for (x, y, radius) in [
        (-13.6, -6.9, 0.31),
        (-12.3, -5.3, 0.28),
        (-10.9, -6.4, 0.42),
        (-10.1, -7.5, 0.23),
        (-9.6, -4.8, 0.24),
        (-8.1, -5.7, 0.34),
        (-6.2, -6.5, 0.21),
        (-5.9, -4.9, 0.27),
        (-3.9, -5.4, 0.24),
        (3.7, -5.7, 0.25),
        (5.8, -5.4, 0.21),
        (7.2, -6.1, 0.33),
        (9.5, -5.3, 0.29),
        (10.4, -7.3, 0.26),
        (11.4, -6.2, 0.38),
        (11.9, -4.7, 0.23),
        (12.7, -6.9, 0.27),
        (14.2, -5.5, 0.32),
    ] {
        mesh.painted_panel(3, |f| {
            let t = 2. * f - 1.;
            let h = radius * (1. - 0.76 * t * t);
            let tone = pigment.mix(p.skin, 0.28 * t * t);
            SIDES.map(|s| (surface(p, x + t * radius, y + h * s) + Vec3::Z * 0.17, tone))
        });
    }
}

/// Follow the brow and cheek in separate strokes so the eyelid can blink.
fn old_scar(mesh: &mut Sculpt, p: &Palette) {
    let rose = p.skin.mix(Paint::from([135, 49, 39]), 0.74);
    let ridge = rose.mix(p.ivory, 0.45);
    for (offset, ink, width) in [(0., rose, 0.56), (0.5, ridge, 0.23)] {
        let at = |x: f32, y| surface(p, x + offset, y) + Vec3::Z * 0.09;
        mesh.sweep(
            ink,
            0.9,
            &[
                (at(-12.4, 9.3), 0.08),
                (at(-10.8, 5.7), width),
                (at(-10., 3.8), width),
                (at(-9.1, 1.9), 0.13),
            ],
        );
        mesh.sweep(
            ink,
            0.83,
            &[
                (at(-8.3, -1.7), 0.21),
                (at(-7.3, -4.4), width),
                (at(-6.6, -6.5), width),
                (at(-5., -9.1), 0.09),
            ],
        );
    }
}

fn lips(m: &mut Sculpt, p: &Palette) {
    let (fullness, tint) = match p.gender {
        Gender::Masculine | Gender::Legacy => (0.83, 0.52),
        Gender::Feminine => (1.07, 0.83),
    };
    let rose = p
        .skin
        .flush(tint)
        .mix(Paint::from([139, 43, 52]), tint * 0.54);
    let (smile, width) = match p.face {
        1 => (0.25, 5.84),
        2 => (1.03, 6.62),
        3 => (-0.19, 6.55),
        4 => (0.49, 5.95),
        5 => (0.68, 5.78),
        6 => (0.17, 6.88),
        7 => (0.94, 6.41),
        _ => (0.56, 6.31),
    };
    let shadow = p.ink.mix(rose, 0.18);
    let colours = [
        (rose.tone(0.75), rose.tone(0.81)),
        (rose.tone(0.79), rose.tone(0.49)),
        (shadow, shadow),
        (rose.tone(0.78), rose.tone(1.16)),
        (rose.tone(1.12), rose.tone(0.65)),
    ];
    for (row, (upper, lower)) in colours.into_iter().enumerate() {
        m.painted_panel(16, |f| {
            let t = f * 2. - 1.;
            let crown = (1. - t * t).max(0.026);
            let y = -13.24 + smile * t * t - 0.12 * (t * 6.).cos();
            let lip = |offset, depth| {
                surface(p, width * t, y + crown * offset * fullness)
                    + Vec3::Z * (0.14 + crown * depth)
            };
            let shape = [
                lip(1.05 + 0.28 * soft(0., (t.abs() - 0.29) / 0.28), 0.),
                lip(0.64, 0.81),
                lip(0.12, 0.95),
                lip(-0.16, 0.91),
                lip(-0.76, 1.07),
                lip(-1.48, 0.),
            ];
            [(shape[row + 1], lower), (shape[row], upper)]
        });
    }
}

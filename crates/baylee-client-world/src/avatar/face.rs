//! The head uses a common sculpting space centred on the eye line. The rig
//! fits it to the neck of each ancestry. Small features use the same surface
//! as the skull, so their roots stay buried as the cheek and jaw change.

use baylee_world_protocol::{Gender, People};
use bevy::prelude::*;

use super::SIDES;
use super::palette::{Paint, Palette};
use super::sculpt::Sculpt;

mod gaze;
mod morph;
pub(super) use gaze::eyes;
pub(super) use morph::Morph;

// Height, half-width, depth, forward offset. The flattened cheeks narrow
// into the jaw below the zygomatic arch.
const SKULL: [[f32; 4]; 24] = [
    [-21.2, 4.65, 5., 10.4],
    [-20.35, 7.3, 8.6, 8.52],
    [-18.8, 10.33, 11.35, 6.48],
    [-17., 12.74, 13.42, 4.66],
    [-15., 14.76, 14.95, 3.82],
    [-13., 16.18, 16., 3.28],
    [-11., 17.36, 17., 2.4],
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
        Gender::Masculine | Gender::Legacy => 0.052,
        Gender::Feminine => -0.085,
    };
    let line = match p.face {
        1 => -0.075 * taper + 0.025 * soft(0., (y + 4.) / 7.),
        2 => 0.07 * soft(0., (y + 12.) / 13.),
        3 => 0.074 * taper,
        4 => -0.064 * soft(0., (y + 7.) / 18.),
        5 => 0.025 * soft(0., (y + 2.) / 7.) - 0.102 * taper,
        6 => 0.049 * soft(0., (y + 14.) / 11.),
        7 => 0.03 * soft(0., (y + 9.) / 10.) - 0.045 * taper,
        _ => 0.,
    };
    // Broad dwarven jaws and the angular face preset can otherwise flare
    // out beyond the cheekbone, while narrow elven chins collapse to a point.
    radius * (1. + (jaw + chin) * taper + line).clamp(0.76, 1.27) * p.sculpt.width_scale(y)
}

/// A smooth brush stroke with compact support.
fn soft(x: f32, y: f32) -> f32 {
    (1. - x * x - y * y).max(0.).powi(2)
}

/// Shape the bridge, nose tip, wings and nostril shadows directly in the
/// facial surface. They share the cheek normals even in a three-quarter view.
fn nose(p: &Palette, u: f32, y: f32) -> (f32, f32) {
    if p.feline || u > 9.5 || !(-12.0..5.).contains(&y) {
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
    // Keep the root between the eyes. Let the bridge lengthen gradually
    // towards the tip, leaving enough room for the philtrum.
    let stretch = (-y / 7.).clamp(0., 1.);
    let x = u / (width * (1. + 0.24 * p.sculpt.nose_width));
    let h = y - rise + p.sculpt.nose_length * 1.1 * stretch;
    let bridge = soft(x / 4.12, (h + 3.41) / 7.19);
    let tip = soft(x / 3.47, (h + 7.21) / 3.21);
    let wing = soft((x - 2.39) / 2.62, (h + 7.88) / 2.15);
    let base = soft(x / 4.7, (h + 8.95) / 1.25);
    let nostril = soft((x - 1.97) / 1.33, (h + 8.68) / 0.97);
    let depth = (2.3 * bridge + 3.2 * tip + 1.21 * wing - 0.11 * nostril)
        * length
        * (1. + 0.11 * p.sculpt.nose_length);
    let tone = 0.07 * bridge + 0.12 * tip - 0.13 * base - 0.38 * nostril;
    (depth, tone)
}

fn relief(p: &Palette, x: f32, y: f32) -> (f32, f32) {
    let u = x.abs();
    let eye = u - p.sculpt.eye_offset();
    let size = p.sculpt.eye_scale();
    let socket = soft((eye - 8.3) / (7.3 * size), y / (4.8 * size));
    let arch = soft((eye - 8.) / 10., (y - 3.2 - p.sculpt.brow_offset()) / 3.);
    let (brow, lift, jaw) = match p.gender {
        Gender::Masculine | Gender::Legacy => (0.73, 0., 0.45),
        Gender::Feminine => (0.4, 0.48, 0.16),
    };
    let cheek = soft((u - 11.25) / 10.8, (y + 5.96 - lift) / 7.73);
    let hollow = soft((u - 14.5) / 8., (y + 11.5) / 7.);
    let chin = soft(u / 7., (y + 19.) / 3.8);
    let fold = soft(u / 5., (y + 16.) / 2.5);
    let contrast = match p.face {
        1 => 1.26,
        2 => 0.44,
        3 => 1.11,
        4 => 0.72,
        5 => 1.09,
        6 => 1.18,
        7 => 0.84,
        _ => 1.,
    };
    let contrast = contrast + p.sculpt.cheekbones * 0.75;
    let depth = (0.81 * cheek - 0.31 * hollow) * contrast + brow * arch - 0.8 * socket + jaw * chin
        - 0.17 * fold;
    let value =
        1. + (0.05 * cheek - 0.07 * hollow) * contrast + 0.07 * arch - 0.23 * socket - 0.14 * fold;
    let (nose, shade) = nose(p, u, y);
    (depth + nose, value + shade)
}

/// Place fine details on the same ellipse as the surrounding skin. The
/// features are sampled in template coordinates between skull rows. Apply
/// the same vertical stretch to the final attachment as to the skull.
pub(super) fn surface(p: &Palette, x: f32, y: f32) -> Vec3 {
    let i = SKULL
        .partition_point(|row| row[0] < y)
        .clamp(1, SKULL.len() - 1);
    let a = SKULL[i - 1];
    let b = SKULL[i];
    let t = (y - a[0]) / (b[0] - a[0]);
    let mix = |j: usize| a[j] + (b[j] - a[j]) * t;
    let front = (1. - (x / width(p, y, mix(1))).powi(2)).max(0.).sqrt();
    vec3(
        x,
        p.sculpt.chin_y(y),
        mix(3) + mix(2) * front + relief(p, x, y).0,
    )
}

pub(super) fn head(p: &Palette) -> Sculpt {
    let mut m = Sculpt::default();
    let shade = p.skin.flush(if p.face == 7 { 0.55 } else { 0.31 });
    m.painted_rings(
        40,
        SKULL.len(),
        vec3(0., p.sculpt.chin_y(-21.54), 10.4),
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
                vec3(x, p.sculpt.chin_y(y), offset + depth * front + carve),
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
        if p.feline {
            super::features::ear(&mut m, p, s);
        } else {
            let shift = Vec3::X * s * 20.5 * (p.sculpt.width_scale(-5.) - 1.) * 0.01;
            m.shape_layer(|ear| super::features::ear(ear, p, s), |point| point + shift);
        }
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
        Gender::Feminine => (0.55, 1.04, 3.9),
        Gender::Masculine | Gender::Legacy => (0.74, 0.76, 3.55),
    };
    let thick = weight * if p.people == People::Dwarf { 1.29 } else { 1. };
    let lift = if p.people == People::Elf { 0.36 } else { -0.54 };
    let brow = p.hair.tone(0.48).mix(p.ink, 0.34);
    let expression = match p.face {
        1 | 6 => 0.28,
        2 | 4 => -0.24,
        3 if s < 0. => 0.51,
        5 => 0.15,
        _ => 0.,
    };
    m.painted_panel(20, |f| {
        let t = f * s + (1. - s) * 0.5;
        let x = s * (3.93 + 11.42 * t + p.sculpt.eye_offset() * (1. - 0.55 * t));
        let y = base
            + p.sculpt.brow_offset()
            + lift * t
            + expression * (t - 0.5)
            + arch * (std::f32::consts::PI * t.powf(1.38)).sin();
        let w = thick * (0.23 + 0.77 * (t * 7.).min(1.)) * (1. - 0.93 * t.powi(2));
        let tint = brow.mix(p.skin, 0.035 + 0.28 * (1. - t * 4.).max(0.));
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
        let at = |x: f32, y| surface(p, x + offset - p.sculpt.eye_offset(), y) + Vec3::Z * 0.09;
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
        1 => (0.51, 5.84),
        2 => (1.16, 6.62),
        3 => (0.26, 6.55),
        4 => (0.79, 5.95),
        5 => (0.86, 5.78),
        6 => (0.62, 6.27),
        7 => (1.06, 6.41),
        _ => (0.84, 6.31),
    };
    let width = width * (1. + p.sculpt.mouth_width * 0.19);
    let fullness = fullness * (1. + p.sculpt.lip_fullness * 0.30);
    let projection = 1. + p.sculpt.lip_fullness * 0.2;
    let shadow = p.ink.mix(rose, 0.29);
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
            let y = -12.98 + smile * t * t - 0.09 * (t * 6.).cos();
            let lip = |offset, depth| {
                surface(p, width * t, y + crown * offset * fullness)
                    + Vec3::Z * (0.14 + crown * depth * projection)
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

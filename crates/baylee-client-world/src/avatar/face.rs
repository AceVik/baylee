//! The head uses a common sculpting space centred on the eye line. The rig
//! fits it to the neck of each ancestry. Small features use the same surface
//! as the skull, so their roots stay buried as the cheek and jaw change.

#![allow(
    clippy::many_single_char_names,
    reason = "the avatar's geometry and colour math names its terms as its formulas do"
)]

use baylee_world_protocol::{Gender, People};
use bevy::prelude::*;

use super::SIDES;
use super::palette::{Paint, Palette};
use super::sculpt::Sculpt;

mod age;
mod complexion;
mod gaze;
mod morph;
pub(super) use gaze::eyes;
pub(super) use morph::Morph;

// Height, half-width, depth, forward offset. The flattened cheeks narrow
// into the jaw below the zygomatic arch.
const SKULL: [[f32; 4]; 24] = [
    [-20.49, 4.74, 5.2, 10.5],
    [-19.6, 8.09, 8.7, 8.78],
    [-18.32, 10.88, 11.27, 6.85],
    [-16.8, 13.02, 13.35, 5.1],
    [-15., 14.94, 14.95, 3.96],
    [-13., 16.56, 16.1, 3.17],
    [-11., 17.88, 17.08, 2.31],
    [-10., 18.47, 17.5, 1.87],
    [-9.05, 18.97, 17.94, 1.43],
    [-8.27, 19.34, 18.28, 1.12],
    [-7.57, 19.63, 18.56, 0.88],
    [-6.85, 19.89, 18.79, 0.71],
    [-6.05, 20.16, 18.98, 0.59],
    [-5., 20.47, 19.18, 0.5],
    [-3., 20.95, 19.47, 0.38],
    [-1.5, 21.19, 19.61, 0.3],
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
    let taper = ((-y + 3.) / 21.).clamp(0., 1.);
    let jaw = match p.people {
        People::Elf => -0.044,
        People::Dwarf => 0.14,
        People::Catfolk => 0.11,
        People::Foxfolk => 0.035,
        People::Riverfolk => -0.022,
        People::Stoneborn => 0.119,
        People::Vampire => -0.049,
        People::Human => 0.,
    };
    let chin = match p.gender {
        Gender::Masculine | Gender::Legacy => 0.043,
        Gender::Feminine => -0.032,
    };
    let line = match p.face {
        1 => -0.047 * taper + 0.014 * soft(0., (y + 4.) / 8.),
        2 => 0.07 * soft(0., (y + 12.) / 13.),
        3 => 0.074 * taper,
        4 => -0.064 * soft(0., (y + 7.) / 18.),
        5 => 0.017 * soft(0., (y + 2.) / 12.) - 0.065 * taper,
        6 => 0.037 * soft(0., (y + 14.) / 11.),
        7 => 0.03 * soft(0., (y + 9.) / 10.) - 0.045 * taper,
        _ => 0.,
    };
    // Apply the taper once to the whole profile. Stacking the modifiers
    // multiplicatively created a pinch below the cheek in narrow presets.
    let contour = (jaw + chin) * taper + line + p.sculpt.width_scale(y) - 1.;
    let range = if contour < 0. { 0.18 } else { 0.27 };
    let rounded = range * (contour / range).tanh();
    let jowl = (p.age - 0.2) * 0.048 * soft(0., (y + 14.) / 6.);
    radius * (1. + rounded + jowl)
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
        Gender::Feminine => (0.97, 0.32, 0.89),
        Gender::Masculine | Gender::Legacy => (1.06, -0.13, 1.04),
    };
    let width = breadth
        * match p.people {
            People::Dwarf => 1.28,
            People::Elf | People::Vampire => 0.97,
            People::Riverfolk => 0.93,
            People::Stoneborn => 1.18,
            People::Human | People::Catfolk | People::Foxfolk => 1.,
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
    let x = u / (width * (1. + 0.21 * p.sculpt.nose_width + p.age * 0.045));
    let h = y - rise + (p.sculpt.nose_length * 1.02 + p.age * 0.53) * stretch;
    let bridge = soft(x / 4.82, (h + 3.15) / 6.45);
    let tip = soft(x / 3.73, (h + 6.44) / 3.1);
    let wing = soft((x - 2.54) / 2.47, (h + 7.08) / 1.94);
    let base = soft(x / 4.5, (h + 8.16) / 1.27);
    let nostril = soft((x - 2.12) / 1.32, (h + 7.82) / 0.85);
    let depth = (1.65 * bridge + 2.71 * tip + 1.24 * wing - 0.16 * nostril)
        * length
        * (1. + 0.11 * p.sculpt.nose_length);
    let tone = 0.047 * bridge + 0.081 * tip - 0.11 * base - 0.59 * nostril;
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
    let cheek = soft((u - 10.9) / 11.7, (y + 6.38 - lift + p.age) / 9.3);
    let hollow = soft((u - 14.5) / 9., (y + 11.5) / 8.);
    let chin = soft(u / 8., (y + 18.3) / 3.8);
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
    let contrast = contrast + p.sculpt.cheekbones * 0.62;
    let orbital = soft((eye - 9.) / 6.6, (y + 2.85) / 2.18);
    let depth = (0.71 * cheek - 0.19 * hollow) * contrast + brow * arch - 0.64 * socket
        + jaw * chin
        - 0.21 * fold
        + 0.52 * hollow * (0.69 - p.age)
        - 0.25 * orbital * p.age;
    let value = 1. + 0.052 * cheek * contrast + 0.06 * arch
        - 0.25 * socket
        - 0.16 * fold
        - (0.21 * orbital + 0.08 * hollow) * p.age;
    let (nose, shade) = nose(p, u, y);
    let (crease, occlusion) = complexion::folds(p, u, y);
    (depth + nose + crease, value + shade + occlusion)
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
    m.painted_rings(
        40,
        SKULL.len(),
        vec3(0., p.sculpt.chin_y(-20.78), 10.5),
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
            let pigment = if front <= 0. {
                p.skin
            } else {
                p.skin
                    .mix(complexion::pigment(p, x, y), (front * 2.).min(1.))
            };
            let jaw = ((y + 23.) / 6.).clamp(0.52, 1.);
            let temple = 0.14;
            let shadow = jaw * (1. - temple * lateral.abs().powi(3));
            let beard = super::features::stubble(p, x, y);
            let paint = pigment.mix(p.hair.tone(0.34), beard);
            (
                vec3(x, p.sculpt.chin_y(y), offset + depth * front + carve),
                paint.tone(tone * shadow),
            )
        },
    );
    if p.feline {
        m.coat();
        super::features::muzzle(&mut m, p);
    } else {
        m.skin();
        lips(&mut m, p);
        age::creases(&mut m, p);
    }
    for s in SIDES {
        // Mobile ears have their own joints. Human ears follow the sculpt.
        if !p.feline && p.people != People::Riverfolk {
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
    let thick = weight
        * if matches!(p.people, People::Dwarf | People::Stoneborn) {
            1.29
        } else {
            1.
        };
    let lift = if p.people == People::Elf {
        -0.22
    } else {
        -0.58
    };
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
            + (lift - 0.61 * p.age) * t
            + expression * (t - 0.5)
            + arch * (std::f32::consts::PI * t.powf(1.38)).sin();
        let w = thick
            * (0.23 + 0.77 * (t * 7.).min(1.))
            * (1. - 0.93 * t.powi(2))
            * (1. - 0.17 * p.age);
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
    let fullness = fullness * (1. + p.sculpt.lip_fullness * 0.30) * (1. - 0.24 * p.age);
    let projection = 1. + p.sculpt.lip_fullness * 0.2;
    let shadow = p.ink.mix(rose, 0.29);
    if p.people == People::Vampire {
        for side in [-1., 1.] {
            let x = width * side * 0.56;
            let y = -12.56 + (smile - 0.51 * p.age) * 0.56 * 0.56;
            let tooth = |dy, depth| surface(p, x, y + dy) + Vec3::Z * (0.14 + projection * depth);
            m.sweep(
                p.ivory,
                0.82,
                &[
                    (tooth(0.13, 0.69), 0.49),
                    (tooth(-0.49, 0.92), 0.37),
                    (tooth(-1.68, 0.86), 0.045),
                ],
            );
        }
    }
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
            let y = -12.56 + (smile - 0.51 * p.age) * t * t - 0.09 * (t * 6.).cos();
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
            // Feather both edges back into the complexion. Retain the
            // central seam and break up the lower lip's specular strip.
            let edge = (1. - crown).powi(2);
            let colour = |pigment: Paint, layer: usize| {
                let rim = if layer == 0 || layer == 5 { 0.41 } else { 0. };
                let striation = 0.042 * (29. * t + 0.38 * (8. * t).sin()).cos();
                pigment.tone(1. - 0.14 * t * t + striation).mix(
                    p.skin.flush(0.27).tone(0.85),
                    rim + (1. - rim) * 0.51 * edge,
                )
            };
            [
                (shape[row + 1], colour(lower, row + 1)),
                (shape[row], colour(upper, row)),
            ]
        });
    }
}

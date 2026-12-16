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

fn width(p: &Palette, y: f32, radius: f32) -> f32 {
    let taper = ((-y - 4.) / 13.).clamp(0., 1.);
    let jaw = match p.people {
        People::Elf => -0.22,
        People::Dwarf => 0.22,
        People::Catfolk => 0.13,
        People::Human => 0.,
    };
    let chin = match p.gender {
        Gender::Masculine | Gender::Legacy => 0.135,
        Gender::Feminine => -0.085,
    };
    let line = match p.face {
        1 => -0.18 * taper + 0.09 * soft(0., (y + 4.) / 4.),
        2 => 0.11 * soft(0., (y + 10.) / 9.),
        3 => 0.13 * taper,
        _ => 0.,
    };
    // Broad dwarven jaws and the angular face preset can otherwise flare
    // out beyond the cheekbone, while narrow elven chins collapse to a point.
    let angle = soft(0., (y + 14.) / 6.);
    radius * (1. + (jaw + chin) * taper + line + chin * angle * 0.34).clamp(0.66, 1.36)
}

/// A smooth brush stroke with compact support.
fn soft(x: f32, y: f32) -> f32 {
    (1. - x * x - y * y).max(0.).powi(2)
}

fn relief(p: &Palette, x: f32, y: f32) -> (f32, f32) {
    let u = x.abs();
    let socket = soft((u - 8.3) / 7.3, y / 4.1);
    let arch = soft((u - 8.) / 10., (y - 3.2) / 3.);
    let (brow, lift, jaw) = match p.gender {
        Gender::Masculine | Gender::Legacy => (1.18, 0., 0.86),
        Gender::Feminine => (0.62, 1., 0.36),
    };
    let cheek = soft((u - 13.) / 9., (y + 5. - lift) / 5.);
    let hollow = soft((u - 13.5) / 8., (y + 10.) / 6.);
    let chin = soft(u / 7., (y + 19.) / 3.8);
    let fold = soft(u / 5., (y + 16.) / 2.5);
    let contrast = match p.face {
        1 => 1.72,
        2 => 0.36,
        3 => 1.36,
        _ => 1.,
    };
    let depth = (1.12 * cheek - 0.86 * hollow) * contrast + brow * arch - 1.18 * socket
        + jaw * chin
        - 0.36 * fold;
    let value =
        1. + (0.13 * cheek - 0.17 * hollow) * contrast + 0.11 * arch - 0.39 * socket - 0.22 * fold;
    (depth, value)
}

/// Place fine details on the same ellipse as the surrounding skin. The
/// features are sampled between skull rows, only when building a costume.
fn surface(p: &Palette, x: f32, y: f32) -> Vec3 {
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
            let x = width(p, y, radius) * lateral;
            let (carve, tone) = if front > 0. {
                relief(p, x, y)
            } else {
                (0., 0.86)
            };
            let flush = soft((x.abs() - 13.) / 8., (y + 5.8) / 5.);
            let jaw = ((y + 23.) / 6.).clamp(0.52, 1.);
            let temple = if p.people == People::Elf { 0.3 } else { 0.17 };
            let shadow = jaw * (1. - temple * lateral.abs().powi(3));
            let mut paint = p.skin.mix(shade, flush);
            if p.gender != Gender::Feminine && p.people == People::Human {
                let beard = ((-y - 11. + 0.24 * x.abs()) / 6.).clamp(0., 1.);
                paint = paint.mix(p.hair.tone(0.34), 0.39 * beard);
            }
            (
                vec3(x, y, offset + depth * front + carve),
                paint.tone(tone * shadow),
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
        let (weight, arch) = match p.gender {
            Gender::Feminine => (0.72, 0.92),
            Gender::Masculine | Gender::Legacy => (1.28, -0.26),
        };
        let thick = weight * if p.people == People::Dwarf { 1.5 } else { 0.89 };
        let lift = arch + if p.people == People::Elf { 1.7 } else { 0. };
        let brow = p.hair.tone(0.48).mix(p.ink, 0.28);
        m.painted_panel(14, |f| {
            let t = f * s + (1. - s) * 0.5;
            let x = s * (3.4 + 13.1 * t);
            let y = 2.54 + lift * (0.42 + 0.58 * t) + 1.47 * (3.1 * t).sin();
            let w = thick * (0.41 + 0.59 * (t * 6.).min(1.)) * (1. - 0.91 * t.powi(2));
            [
                (surface(p, x, y - w) + Vec3::Z * 0.29, brow.tone(0.64)),
                (surface(p, x, y + w) + Vec3::Z * 0.22, brow.tone(1.21)),
            ]
        });
    }
    if p.face == 3 {
        old_scar(&mut m, p);
    }
    m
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

fn features(m: &mut Sculpt, p: &Palette) {
    let (bridge, tip, fullness) = match p.gender {
        Gender::Masculine | Gender::Legacy => (1.08, -0.24, 0.90),
        Gender::Feminine => (0.88, 0.46, 1.15),
    };
    let broad = match p.people {
        People::Dwarf => 1.34,
        People::Elf => 0.81,
        People::Human | People::Catfolk => 1.,
    } * match p.face {
        1 => 0.84,
        2 => 0.94,
        3 => 1.14,
        _ => 1.,
    } * bridge;
    let warm = p.skin.mix(Paint::from([175, 57, 48]), 0.12);
    m.profile(
        warm,
        &[
            [-9.7, 0.6, 1.4, 19.7],
            [-8.7, 2.55 * broad, 2.55, 20.35],
            [-7.65 + tip, 3.02 * broad, 3.44, 21.25],
            [-6.4 + tip, 2.75 * broad, 3.22, 21.2],
            [-3., 2.2 * bridge, 2.6 * bridge, 20.44],
            [0., 2.5 * bridge, 1.85 * bridge, 19.8],
            [3.8, 3.2, 1.3, 19.15],
        ],
    );
    for s in SIDES {
        m.bead(
            warm,
            vec3(s * 2.55 * broad, -8.13, 20.17),
            vec3(1.7 * bridge, 1.38, 1.9),
        );
        m.bead(
            p.ink.mix(p.skin, 0.1),
            vec3(s * 2.2 * broad, -8.86, 21.72),
            vec3(0.86, 0.37, 0.44),
        );
    }
    // Cupid's bow, the dark parting and a lower lip catching reflected light.
    let tint = if p.gender == Gender::Feminine {
        0.69
    } else {
        0.46
    };
    let rose = p.skin.mix(Paint::from([137, 40, 37]), tint);
    let smile = match p.face {
        2 => 1.12,
        3 => -0.38,
        _ => 0.38,
    };
    for (row, paint) in [rose.tone(0.66), p.ink.mix(rose, 0.23), rose]
        .into_iter()
        .enumerate()
    {
        m.painted_panel(16, |f| {
            let t = f * 2. - 1.;
            let crown = (1. - t * t).max(0.026);
            let y = -13.56 + smile * t * t - 0.18 * (t * 6.).cos();
            let lip = |offset, depth| {
                surface(p, 6. * t, y + crown * offset * fullness) + Vec3::Z * (0.14 + crown * depth)
            };
            let shape = [
                lip(1.08 + 0.32 * (t * 7.).sin().abs(), 0.),
                lip(0.12, 1.12),
                lip(-0.2, 1.05),
                lip(-1.54, 0.),
            ];
            [
                (shape[row + 1], paint.tone(0.77)),
                (shape[row], paint.tone(1.17)),
            ]
        });
    }
}

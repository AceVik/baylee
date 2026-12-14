//! Animal faces use the same eye pivot as the other travellers. Skull,
//! muzzle and pinnae are closed shells, with the markings painted into
//! their vertices. Only the eyelids and eyes join the blink animation.

mod fur;
mod horns;
mod scales;

use baylee_world_protocol::{Headdress, Item, NpcSpecies};
use bevy::prelude::*;

use crate::avatar::{
    Avatar, SIDES,
    palette::{Paint, Palette},
    sculpt::Sculpt,
};

pub(super) fn head(p: &Palette, avatar: Avatar) -> (Sculpt, Sculpt) {
    use NpcSpecies::{Boar, Drake, Fox, Hare, Lizard, Minotaur, Satyr, Stag, Wolf};
    let animal = |jaw, blaze, height, lift, pupil, details: fn(&mut Sculpt, &Palette)| {
        let mut skull = cranium(p, jaw, blaze);
        details(&mut skull, p);
        if uncovered(avatar) {
            let style = avatar.appearance.style;
            if matches!(avatar.costume.species, Lizard | Drake) {
                scales::crown(&mut skull, p, style);
            } else {
                fur::forelock(&mut skull, p, style);
            }
        }
        (skull, eyes(p, height, lift, pupil))
    };
    match avatar.costume.species {
        Wolf => animal(1., 0., 2.45, 0.94, 1.63, |m, p| fur::canine(m, p, false)),
        Fox => animal(0.86, 2.6, 2.48, 1.43, 0.7, |m, p| fur::canine(m, p, true)),
        Hare => animal(1.01, 4.1, 3.64, 0.19, 2.72, fur::hare),
        Stag => animal(0.8, 3.1, 3.01, 0.66, 2.26, horns::stag),
        Minotaur => animal(1.16, 5.2, 2.44, 0.61, 1.85, horns::bull),
        Boar => animal(1.25, 0., 2.16, 0.59, 1.42, fur::boar),
        Lizard => animal(0.92, 0., 3.24, 0.91, 0.58, |m, p| {
            scales::reptile(m, p, false);
        }),
        Drake => animal(1.11, 0., 2.72, 1.21, 0.5, |m, p| {
            scales::reptile(m, p, true);
        }),
        Satyr => horns::satyr(p, avatar),
        _ => unreachable!("other lineages have their own heads"),
    }
}

fn uncovered(avatar: Avatar) -> bool {
    avatar.costume.head == Headdress::Bare
        || (avatar.costume.head == Headdress::Auto
            && !matches!(avatar.worn.head, Some(Item::Hood | Item::Crown)))
}

fn cranium(p: &Palette, jaw: f32, blaze: f32) -> Sculpt {
    let mut skull = Sculpt::default();
    let rows = [
        [-21., 6., 6., 8.],
        [-18., 12., 11., 6.],
        [-13., 16., 15., 3.],
        [-9., 18., 17.8, 2.],
        [-6., 19.8, 19.4, 1.],
        [-4., 21., 19.8, 0.5],
        [-2., 21.3, 19.8, 0.],
        [0., 21.4, 19.8, 0.],
        [2., 21.5, 20., 0.],
        [4., 21.7, 20.6, 0.],
        [7., 21.8, 21., -0.5],
        [12., 21.3, 21., -1.],
        [16., 19.6, 19.7, -1.7],
        [21., 14.8, 14.9, -1.],
        [24., 7., 8., -1.],
    ];
    let jaw = jaw
        * [1., 0.93, 1.07, 1.03]
            .get(usize::from(p.face))
            .copied()
            .unwrap_or(1.);
    skull.painted_rings(
        36,
        rows.len(),
        vec3(0., -22., 9.),
        vec3(0., 25., -1.),
        p.skin,
        |i, a| {
            let [y, radius, depth, offset]: [f32; 4] = rows[i];
            let (side, front) = a.sin_cos();
            let width = radius * (1. + (jaw - 1.) * (-y / 11.).clamp(0., 1.));
            let x = width * side;
            let socket =
                (1. - ((x.abs() - 9.8) / 7.3).powi(2) - (y / 4.6).powi(2)).max(0.) * front.max(0.);
            let stripe = (blaze * (1. - ((y - 10.) / 10.).abs() * 0.65) - x.abs()).clamp(0., 1.);
            let underfur = ((-y - 5. - x.abs() * 0.21) / 8.).clamp(0., 1.);
            let paint = p
                .skin
                .mix(p.ivory, (0.73 * stripe + 0.48 * underfur) * front.max(0.));
            let value = 0.92 + 0.12 * front + 0.12 * (y / 14.).clamp(-1., 1.) - 0.57 * socket;
            (
                vec3(x, y, offset + depth * front - 2.2 * socket),
                paint.tone(value),
            )
        },
    );
    skull
}

fn eyes(p: &Palette, height: f32, lift: f32, pupil: f32) -> Sculpt {
    let mut eyes = Sculpt::default();
    let height = height * if p.face == 2 { 1.09 } else { 1. };
    for side in SIDES {
        let turn = Quat::from_rotation_y(0.46 * side);
        let point = |x, y, z| vec3(9.8 * side, 0., 17.72) + turn * vec3(x, y, z);
        let iris = p.eye.tone(1.48);
        let dark = p.ink.tone(0.24);
        eyes.oval(dark, point(0., 0., -1.), vec3(5., height, 2.64), turn);
        for (edge, layer, shade) in [(0.56, 0., dark), (0., 0.28, iris)] {
            eyes.painted_panel(16, |f| {
                let t = f * 2. - 1.;
                let h = height * (1. - t * t).max(0.018) + edge;
                let location = |offset| {
                    point(
                        t * (5. + edge),
                        lift * side * t + offset,
                        1.8 + layer - 2.1 * t * t,
                    )
                };
                [
                    (location(-h * 0.87), shade.tone(1.17)),
                    (location(h), shade.tone(0.29)),
                ]
            });
        }
        let at = point(-0.49 * side, 0., 2.13);
        eyes.oval(dark, at, vec3(pupil, 0.86 * height, 0.41), turn);
        eyes.bead(
            Paint::from([255; 3]),
            at + turn * vec3(-0.62, height * 0.41, 0.42),
            Vec3::splat(0.54),
        );
    }
    eyes
}

/// Sections run from the bridge to the tip, in forward, height,
/// half-width and half-height order. Countershade the underside of the jaw.
fn muzzle(mesh: &mut Sculpt, upper: Paint, lower: Paint, rows: &[[f32; 4]]) {
    let centre = |[z, y, _, _]: [f32; 4]| vec3(0., y, z);
    mesh.painted_rings(
        20,
        rows.len(),
        centre(rows[0]),
        centre(rows[rows.len() - 1]),
        upper,
        |i, a| {
            let [z, y, width, height] = rows[i];
            let (side, down) = a.sin_cos();
            let paint = upper.mix(lower, (0.57 + 1.74 * down).clamp(0., 1.));
            (
                vec3(width * side, y - height * down, z),
                paint.tone(0.95 - 0.23 * down),
            )
        },
    );
}

/// Paired ears. Fold a rim around a recessed, warm inner shell while
/// transporting its width perpendicular to the ear's sweep in silhouette.
fn ears(mesh: &mut Sculpt, p: &Palette, rim: Paint, rows: &[[f32; 4]]) {
    let rose = p.skin.mix(Paint::from([193, 103, 85]), 0.62);
    for side in SIDES {
        let centre = |[x, y, z, _]: [f32; 4]| vec3(side * x, y, z);
        let last = rows.len() - 1;
        mesh.painted_rings(
            16,
            rows.len(),
            centre(rows[0]),
            centre(rows[last]),
            rim,
            |i, a| {
                let axis = centre(rows[(i + 1).min(last)]) - centre(rows[i.saturating_sub(1)]);
                let across = axis.cross(Vec3::Z).normalize();
                let (lateral, front) = a.sin_cos();
                let hollow = ((front - 0.51) / 0.49).max(0.);
                let radius = rows[i][3];
                let fold = front * 0.46 - 0.4 * hollow.powi(2);
                let section = across * lateral + Vec3::Z * fold;
                let coat = if i + 2 >= rows.len() { rim } else { p.skin };
                let lining = rose.tone(1.12 - 0.78 * hollow);
                (
                    centre(rows[i]) + section * radius,
                    coat.mix(lining, hollow.min(1.)),
                )
            },
        );
    }
}

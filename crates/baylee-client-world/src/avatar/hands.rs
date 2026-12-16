//! A single hand pattern fits bare fingertips, fingerless gloves and plate.
//! The band takes its axis from the first bone of the ring finger. Its setting
//! therefore follows the finger through every pose, including a bent elbow.

use baylee_world_protocol::{Cuffs, Gender, Item};
use bevy::prelude::*;
use std::f32::consts::TAU;

use super::{Palette, Sculpt, finish::Setting, palette::Paint};

struct Glove {
    palm: Paint,
    finger: Paint,
    nail: Paint,
    knuckle: Option<Paint>,
}

impl Glove {
    fn new(p: &Palette, kind: Cuffs) -> Self {
        let palm = match kind {
            Cuffs::Auto => p.leather.tone(0.74),
            Cuffs::Wraps => p.ivory.mix(p.cloth, 0.21),
            _ => p.leather.tone(0.54),
        };
        let knuckle = match kind {
            Cuffs::Gauntlets => Some(p.steel),
            Cuffs::Gilded => Some(p.gold),
            _ => None,
        };
        let finger = knuckle.map_or(p.skin, |plate| plate.tone(0.85));
        let nail = knuckle.map_or_else(|| p.skin.mix(p.ivory, 0.26), |plate| plate.tone(1.34));
        Self {
            palm,
            finger,
            nail,
            knuckle,
        }
    }
}

pub(super) fn add(mesh: &mut Sculpt, p: &Palette, side: f32, kind: Cuffs, band: Option<Item>) {
    let glove = Glove::new(p, kind);
    mesh.profile(
        glove.palm,
        &[
            [-24., 2.76, 4.84, 0.62],
            [-22.8, 3.27, 5.41, 0.49],
            [-20.4, 3.56, 5.21, 0.24],
            [-18.7, 3.84, 4.72, 0.],
            [-15.5, 4.49, 4.93, 0.],
        ],
    );
    if let Some(plate) = glove.knuckle {
        mesh.oval(
            plate,
            vec3(2.94 * side, -20.4, 0.54),
            vec3(1.89, 4.26, 5.36),
            Quat::from_rotation_z(-0.12 * side),
        );
    }
    // Measure across the hand from little finger to index. The longest
    // fingertip is the middle one and the little finger curls in farther.
    for (index, (z, length, curl, radius)) in [
        (-3.15, 5.16, 1.24, 0.95),
        (-0.93, 6.47, 1.06, 1.09),
        (1.55, 6.93, 0.97, 1.17),
        (4.02, 6.33, 0.77, 1.13),
    ]
    .into_iter()
    .enumerate()
    {
        let at = |inward: f32, reach: f32| {
            vec3(
                side * (1.23 - inward * curl),
                -23.2 - length * reach,
                z + (z * 0.064 + 0.13) * reach,
            )
        };
        let root = at(0., 0.);
        let middle = at(0.51, 0.53);
        let tip = at(4.05, 0.88);
        mesh.sweep(
            glove.finger,
            0.97,
            &[
                (root, radius),
                (at(0.38, 0.43), 0.91 * radius),
                (middle, radius),
                (at(1.34, 0.76), 0.93 * radius),
                (at(2.38, 0.93), 0.88 * radius),
                (at(3.43, 0.95), 0.86 * radius),
                (tip, 0.56 * radius),
                (at(4.2, 0.86), 0.24 * radius),
            ],
        );
        if let Some(plate) = glove.knuckle {
            mesh.bead(
                plate.tone(1.63),
                root + Vec3::X * (1.55 * side),
                vec3(1.62, 1.67, 1.1),
            );
        }
        let nail = at(3.37, 0.95) - Vec3::Y * (0.74 * radius);
        mesh.bead(glove.nail, nail, vec3(0.82, 0.19, 0.59) * radius);
        if let Some(item) = band.filter(|_| index == 1 && side > 0.) {
            signet(mesh, Setting::new(p, item), root, middle, radius, p.gender);
        }
    }
    // The thumb starts inside the heel of the palm and crosses slightly
    // towards the index finger, exposing its nail on the outside.
    mesh.sweep(
        glove.finger,
        0.91,
        &[
            (vec3(-1.88 * side, -19.34, 2.42), 1.98),
            (vec3(-2.41 * side, -21.31, 4.48), 1.97),
            (vec3(-3.06 * side, -23.57, 5.61), 1.59),
            (vec3(-3.22 * side, -25.19, 5.84), 1.43),
            (vec3(-2.96 * side, -26.04, 5.65), 0.94),
            (vec3(-2.81 * side, -26.29, 5.57), 0.36),
        ],
    );
    mesh.bead(
        glove.nail,
        vec3(-3.22 * side, -24.97, 7.01),
        vec3(0.92, 0.98, 0.23),
    );
}

fn signet(
    mesh: &mut Sculpt,
    finish: Setting,
    root: Vec3,
    joint: Vec3,
    radius: f32,
    gender: Gender,
) {
    let Setting { metal, gem, glint } = finish;
    let center = root.lerp(joint, 0.63);
    let axis = (joint - root).normalize();
    let outward = Vec3::X.reject_from(axis).normalize();
    let across = axis.cross(outward);
    let ink = metal.tone(0.43);
    let edge = metal.tone(1.83);
    let slender = gender == Gender::Feminine;
    let breadth = if slender { 0.64 } else { 1. };
    let shank = [
        (-0.45, radius - 0.12, ink),
        (-0.52, radius + 0.23, edge),
        (-0.32, radius + 0.42, metal),
        (0.32, radius + 0.42, metal),
        (0.52, radius + 0.23, edge),
        (0.45, radius - 0.12, ink),
        (-0.45, radius - 0.12, ink),
    ];
    for rows in shank.windows(2) {
        mesh.painted_panel(16, |t| {
            let (sin, cos) = (t * TAU).sin_cos();
            let radial = outward * cos + across * sin;
            let vertex = |(offset, width, tint): (f32, f32, Paint)| {
                (
                    center + axis * (offset * breadth) + radial * width,
                    tint.tone(1. - 0.37 * sin),
                )
            };
            [vertex(rows[0]), vertex(rows[1])]
        });
    }
    let setting = center + outward * (radius + 0.46);
    let turn = Quat::from_rotation_arc(Vec3::Y, axis);
    let cut = if slender {
        vec3(1., 1.03, 0.68)
    } else {
        Vec3::ONE
    };
    mesh.oval(metal, setting, vec3(0.47, 1.27, 1.04) * cut, turn);
    let stone = setting + outward * 0.39;
    mesh.oval(gem, stone, vec3(0.45, 0.98, 0.76) * cut, turn);
    mesh.bead(
        glint,
        stone + outward * 0.36 - axis * 0.39,
        Vec3::splat(0.23),
    );
}

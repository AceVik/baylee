//! Horns grow from the skull in pairs. Ridged keratin, branching antler
//! and the satyr's tight spiral each have a separate centre line.

use crate::avatar::{face, hair};
use baylee_world_protocol::{Headdress, Item};
use bevy::prelude::*;

use super::{Avatar, Paint, Palette, SIDES, Sculpt, ears, muzzle};

/// Each knot gives x, y, z and radius. Small ridges along the shaft
/// fade into smooth tips. The reference axis is normal to the curl.
pub(super) fn horns(mesh: &mut Sculpt, root: Paint, tip: Paint, axis: Vec3, knots: &[[f32; 4]]) {
    for side in SIDES {
        let centre = |[x, y, z, _]: [f32; 4]| vec3(x * side, y, z);
        let last = knots.len() - 1;
        mesh.painted_rings(
            12,
            last * 2 + 1,
            centre(knots[0]),
            centre(knots[last]),
            tip,
            |i, a| {
                let at = i / 2;
                let next = (at + 1).min(last);
                let knot = i.is_multiple_of(2);
                let prev = if knot { at.saturating_sub(1) } else { at };
                let tangent = (centre(knots[next]) - centre(knots[prev])).normalize();
                let across = axis.cross(tangent).normalize();
                let out = across * a.sin() + across.cross(tangent) * a.cos();
                let length = i as f32 / (2 * last) as f32;
                let groove = if knot { 0. } else { 1. - length };
                let mid = if knot { 0. } else { 0.5 };
                let radius = knots[at][3].lerp(knots[next][3], mid);
                let position = centre(knots[at]).lerp(centre(knots[next]), mid);
                let paint = root.mix(tip, length * length);
                let value = 0.95 - 0.37 * groove + 0.21 * (a * 3.).cos();
                (
                    position + radius * (1. - 0.14 * groove) * out,
                    paint.tone(value),
                )
            },
        );
    }
}

pub(super) fn bull(mesh: &mut Sculpt, p: &Palette) {
    ears(
        mesh,
        p,
        p.skin.tone(0.52),
        &[
            [16., 5., -2., 4.],
            [22., 4., -1., 5.],
            [29., 1., 0., 6.7],
            [35., -1., 2., 5.],
            [39., -5., 1., 0.62],
        ],
    );
    horns(
        mesh,
        p.ivory,
        p.ink,
        Vec3::Z,
        &[
            [13., 11., -1., 7.],
            [21., 13., -1., 7.6],
            [30., 15., 0., 6.3],
            [38., 19., 2., 5.4],
            [44., 25., 6., 4.2],
            [47., 32., 12., 2.67],
            [48., 37., 18., 1.3],
            [46., 40., 24., 0.17],
        ],
    );
    let mane = p.skin.mix(p.hair, 0.42).tone(0.49);
    for step in -2..=2 {
        let x = step as f32 * 5.;
        let height = 26.2 - x.abs() * 0.35;
        mesh.lock(
            mane,
            0.86,
            &[
                (vec3(x, height - 7., -7.), 5.),
                (vec3(x, height - 2., 2.), 6.2),
                (vec3(x, height - 2., 11.), 4.),
                (vec3(x - 1.5, height - 11., 18.), 0.29),
            ],
        );
    }
    let snout = p.skin.mix(Paint::from([89, 46, 48]), 0.49);
    mesh.bead(mane, vec3(0., -19., 20.), vec3(13.9, 6.2, 9.1));
    muzzle(
        mesh,
        p.skin,
        snout,
        &[
            [12., -8., 13., 12.],
            [18., -8., 10.1, 10.],
            [25., -10., 9., 9.],
            [30., -12., 8., 7.],
        ],
    );
    for side in SIDES {
        let at = |x: f32, y, z| vec3(x * side, y, z);
        mesh.bead(snout, at(5.4, -12.9, 26.), vec3(8.5, 7.4, 7.2));
        mesh.oval(
            p.ink,
            at(6.6, -11.7, 32.6),
            vec3(2.5, 3.5, 1.1),
            Quat::from_rotation_z(-0.49 * side),
        );
        mesh.lock(
            mane,
            1.23,
            &[
                (at(2.8, 2.7, 19.8), 0.55),
                (at(8., 4.8, 19.3), 2.66),
                (at(15.6, 6., 14.6), 3.),
                (at(20., 4., 9.), 0.33),
            ],
        );
        mesh.lock(
            mane,
            1.42,
            &[
                (at(14., 0., 3.), 4.9),
                (at(18., -8., 5.), 5.9),
                (at(18.9, -17., 5.), 4.6),
                (at(14.8, -24., 7.), 0.23),
            ],
        );
    }
    // A septum ring, open at the back where both ends enter the nose.
    let hoop = std::array::from_fn::<_, 17, _>(|i| {
        let angle = (i as f32 - 8.) * 0.34;
        (
            vec3(
                4.7 * angle.sin(),
                -18.4 - 4.7 * angle.cos(),
                33.3 + angle.cos() * 2.1,
            ),
            0.87,
        )
    });
    mesh.sweep(p.gold.tone(1.37), 1., &hoop);
}

pub(super) fn stag(mesh: &mut Sculpt, p: &Palette) {
    let light = p.skin.mix(p.ivory, 0.74);
    ears(
        mesh,
        p,
        p.skin.tone(0.49),
        &[
            [15., 5., 0., 4.],
            [22., 7., 1., 6.1],
            [29., 10., 2., 7.5],
            [36., 14., 1., 5.7],
            [42., 19., -1., 0.42],
        ],
    );
    let bone = Paint::from([119, 71, 41]);
    horns(
        mesh,
        bone,
        p.ivory,
        Vec3::Z,
        &[
            [10., 17., -4., 4.3],
            [15., 23., -4., 3.95],
            [24., 28., -6., 3.36],
            [33., 32., -10., 2.95],
            [39., 39., -12., 2.56],
            [41., 46., -10., 1.91],
            [40., 53., -8., 1.12],
            [37., 58., -5., 0.18],
        ],
    );
    for tine in [
        [
            [15., 23., -4., 2.4],
            [14., 29., 5., 2.],
            [15., 35., 12., 1.3],
            [18., 39., 17., 0.13],
        ],
        [
            [24., 28., -6., 2.5],
            [25., 33., -3., 1.9],
            [24., 41., 2., 1.1],
            [21., 47., 7., 0.13],
        ],
        [
            [33., 32., -10., 2.3],
            [33., 39., -7., 1.7],
            [31., 46., -1., 1.1],
            [28., 50., 3., 0.13],
        ],
        [
            [39., 39., -12., 1.84],
            [45., 43., -14., 1.34],
            [49., 49., -15., 0.77],
            [50., 54., -14., 0.13],
        ],
    ] {
        horns(mesh, bone, p.ivory, Vec3::Z, &tine);
    }
    muzzle(
        mesh,
        p.skin,
        light,
        &[
            [13., -8., 10., 12.],
            [18., -8., 8., 10.],
            [24., -10., 6.7, 9.4],
            [29., -12., 6.8, 8.],
            [33., -13., 6.3, 5.7],
            [35., -13., 5., 3.3],
        ],
    );
    mesh.bead(p.ink, vec3(0., -10., 33.3), vec3(6., 3.7, 3.8));
    mesh.cord(p.ink, 0.39, vec3(0., -11., 35.8), vec3(0., -15., 35.1));
    for side in SIDES {
        let at = |x: f32, y, z| vec3(x * side, y, z);
        mesh.bead(p.ink.tone(0.15), at(3.2, -10., 36.3), vec3(1.2, 0.9, 0.65));
        mesh.sweep(
            light,
            0.8,
            &[
                (at(4., 3., 20.), 0.4),
                (at(9., 5., 19.), 1.72),
                (at(14., 5., 15.9), 1.38),
                (at(18., 2., 11.), 0.41),
            ],
        );
        for (x, y, z) in [
            (16., -4., 13.),
            (13., -6., 15.3),
            (16., -8., 10.4),
            (18., -3., 10.2),
        ] {
            mesh.bead(light, at(x, y, z), Vec3::splat(1.13));
        }
    }
}

pub(super) fn satyr(p: &Palette, avatar: Avatar) -> (Sculpt, Sculpt) {
    let mut skull = face::head(p);
    if matches!(avatar.costume.head, Headdress::Bare | Headdress::Circlet)
        || (avatar.costume.head == Headdress::Auto
            && avatar.worn.head.and_then(Item::model) != Some(Item::Hood))
    {
        hair::dress(&mut skull, p, avatar.appearance.style, None);
    }
    ears(
        &mut skull,
        p,
        p.skin.tone(0.68),
        &[
            [17., 2., 3., 4.],
            [23., 1., 6., 5.5],
            [30., -2., 8., 5.2],
            [36., -3., 9., 3.1],
            [39., -2., 9., 0.31],
        ],
    );
    horns(
        &mut skull,
        Paint::from([132, 81, 46]),
        p.ivory,
        Vec3::X,
        &[
            [10., 16., 8., 6.],
            [14., 23., 10., 6.7],
            [19., 28., 6., 6.],
            [23., 29., -3., 5.5],
            [27., 25., -11., 4.8],
            [29., 18., -14., 4.4],
            [31., 11., -10., 3.7],
            [32., 9., -3., 3.1],
            [32., 12., 3., 2.2],
            [32., 17., 4., 1.48],
            [31., 21., 0., 0.67],
            [30., 20., -4., 0.15],
        ],
    );
    for x in [-3., 0., 3.] {
        skull.lock(
            p.hair,
            0.87,
            &[
                (vec3(x, -18., 16.), 1.9),
                (vec3(x, -21., 18.), 2.9),
                (vec3(x * 0.69, -25., 19.), 1.9),
                (vec3(x * 0.59, -31. + x.abs(), 18.), 0.21),
            ],
        );
    }
    (skull, face::eyes(p))
}

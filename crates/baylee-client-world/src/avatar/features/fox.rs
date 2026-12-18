//! A narrow, dark-tipped muzzle, swept ears and a pale winter ruff.
//! Use the Catfolk ear cup and pad surfaces to preserve tuft placement,
//! whisker roots and the face editor's proportions.

#![allow(
    clippy::many_single_char_names,
    reason = "the avatar's geometry and colour math names its terms as its formulas do"
)]

use super::{Palette, SIDES, Sculpt, fur};
use crate::avatar::face;
use bevy::prelude::*;

pub(super) fn ear(m: &mut Sculpt, p: &Palette, side: f32) {
    // Deform the ear and its guard hairs together, leaving the root fixed.
    m.shape_layer(
        |layer| fur::ear(layer, p, side),
        |mut v| {
            let up = (v.y - 0.18).max(0.);
            let span = v.x - side * 0.16;
            v.x += 0.16 * span + side * up * 0.18;
            v.y += up * 0.09;
            v.z -= up * 0.29;
            v
        },
    );
}

pub(super) fn muzzle(m: &mut Sculpt, p: &Palette) {
    // Narrow the snout progressively from the base. The tip extends
    // further than the whisker ends, which fan out to either side.
    m.shape_layer(
        |layer| fur::pads(layer, p),
        |mut v| {
            let nose = ((v.z - 0.18) * 11.).clamp(0., 1.);
            let centre = (1. - (v.x * 4.1).powi(2)).max(0.);
            v.x *= 1. - 0.28 * nose * centre;
            v.z += 0.073 * nose * centre;
            v.y -= 0.018 * nose * centre;
            v
        },
    );
    for side in SIDES {
        ruff(m, p, side);
    }
}

fn ruff(m: &mut Sculpt, p: &Palette, side: f32) {
    let cream = p.ivory.mix(p.skin, 0.12).tone(1.19);
    for row in 0..4_u8 {
        let t = f32::from(row) / 3.;
        let y = -5.7 - 10.1 * t;
        let width = p.sculpt.width_scale(y);
        let root = face::surface(p, side * (13.7 - 4.9 * t) * width, y);
        let rim = vec3(side * (21.9 - 5.1 * t) * width, y - 2.8, 9.4 + 2.8 * t);
        let end = rim + vec3(side * (8.4 - 3.2 * t), 2.1 - 7.3 * t, -5.1);
        let dye = p.skin.mix(cream, (0.25 + 1.3 * t).min(1.));
        m.lock(
            dye,
            0.86,
            &[
                (root - Vec3::Z, 0.21),
                (root.lerp(rim, 0.37) + Vec3::Z, 3.1),
                (rim, 3.7 - 0.8 * t),
                (end, 0.12),
            ],
        );
        // Stagger the tips into the next row. Their tapered edges
        // soften the transition from the cheek into the long outer fur.
        for hair in 0..4_u8 {
            let f = f32::from(hair) / 4.;
            let start = root.lerp(rim, f) + vec3(0., -0.5 + f, 1.9);
            let stop = rim.lerp(end, f) + vec3(side * 2.41, (t * 13. + f * 7.).sin(), 2.76);
            fur::tuft(m, dye.tone(0.91 + 0.43 * f), start, stop, 1.24, side * 0.87);
        }
    }
}

/// A cream brush with a dark saddle and an irregular boundary between
/// guard hairs. A single sweep uses fewer triangles than the striped tail.
pub(in crate::avatar) fn brush(p: &Palette) -> Sculpt {
    let mut m = Sculpt::default();
    let path = |t: f32| {
        vec3(
            44. * (1. - (1.7 * t).cos()),
            -24. * (3.76 * t).sin(),
            -44. * (1.9 * t).sin(),
        )
    };
    let ivory = p.ivory.tone(1.31);
    m.painted_rings(16, 18, path(-0.02), path(1.02), ivory, |i, a| {
        let t = i as f32 / 17.;
        let tangent = (path(t + 0.01) - path(t - 0.01)).normalize();
        let across = tangent.cross(Vec3::Y).normalize();
        let up = across.cross(tangent);
        let ridge = (a * 7. - 2.3 * t).cos() + 0.37 * (a * 4. + t * 9.).sin();
        let volume = (t * std::f32::consts::PI).sin().max(0.);
        let width = 4.4 - 3.6 * t + volume * (9.5 + 1.31 * ridge);
        let along = t + 0.023 * volume * ridge;
        let radial = across * a.sin() + up * a.cos();
        let point = path(along) + radial * width;
        let blaze = ((t - 0.65) * 8.7 + 0.58 * ridge).clamp(0., 1.);
        let shade = 0.89 + 0.21 * ridge - 0.47 * a.cos().max(0.).powi(5);
        let dye = p
            .skin
            .tone(shade)
            .mix(ivory.tone(0.83 + 0.17 * ridge), blaze);
        (point, dye)
    });
    m
}

#[cfg(test)]
mod tests {
    use crate::{
        ActorMotion,
        avatar::{Avatar, Joint, Pose},
    };
    use baylee_world_protocol::{Appearance, People};
    use bevy::mesh::VertexAttributeValues::Float32x3;
    use bevy::prelude::*;

    #[test]
    fn fox_snout_projects_past_the_whiskers_and_the_brush_tracks_the_stride() {
        let actor = Avatar::player(Appearance {
            people: People::Foxfolk,
            ..default()
        });
        let mut snout = false;
        let mut brush = false;
        for (joint, piece) in actor.parts() {
            if !matches!(joint, Joint::Head | Joint::Tail) {
                continue;
            }
            let mesh = piece.mesh();
            let Some(Float32x3(points)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION) else {
                panic!("missing fox anatomy");
            };
            let Some(Float32x3(normals)) = mesh.attribute(Mesh::ATTRIBUTE_NORMAL) else {
                panic!("missing fox normals");
            };
            assert!(normals.iter().all(|n| Vec3::from(*n).is_normalized()));
            if matches!(joint, Joint::Head) {
                snout = points
                    .iter()
                    .any(|[x, y, z]| x.abs() < 0.035 && *y < -0.07 && *z > 0.31);
            } else {
                brush = true;
                assert!(mesh.indices().unwrap().len() / 3 <= 580);
                let motion = ActorMotion {
                    speed: 4.8,
                    phase: 1.67,
                };
                let tail = |time, reduced| Pose::sample(actor, &motion, time, reduced).at(joint);
                assert_ne!(tail(0., false).rotation, tail(0., true).rotation);
                assert_eq!(tail(0., true), tail(3., true));
                for pose in [tail(0., true), tail(0., false)] {
                    for &position in points {
                        assert!(pose.transform_point(Vec3::from(position)).y > 0.1);
                    }
                }
            }
        }
        assert!(snout && brush);
    }
}

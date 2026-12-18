//! Ancestry details use the same sculpted skin surface as the eyelids and
//! eyebrows. All positions are in the head joint's centimetre coordinates.

#![allow(
    clippy::many_single_char_names,
    reason = "the avatar's geometry and colour math names its terms as its formulas do"
)]

use super::{
    Avatar, Headdress, Item, NpcRole, Palette, People, SIDES, Sculpt, face, palette::Paint,
};
use bevy::prelude::*;

pub(super) fn add(m: &mut Sculpt, p: &Palette, avatar: Avatar) {
    let hat = avatar.costume.head;
    if hat == Headdress::GreatHelm {
        return;
    }
    for side in SIDES {
        match p.people {
            People::Riverfolk => {
                let covered = match hat {
                    Headdress::Auto => match avatar.worn.head {
                        Some(item) => item.model() == Some(Item::Hood),
                        None => avatar.role == Some(NpcRole::Enemy),
                    },
                    Headdress::Cowl | Headdress::Sallet => true,
                    _ => false,
                };
                if !covered {
                    fin(m, p, side);
                }
                scales(m, p, side);
            }
            People::Stoneborn => stone(m, p, side),
            _ => {}
        }
    }
}

/// Four rays with a scalloped, double-sided web between them. The roots
/// follow the jaw slider while the points extend beyond even a full bob.
fn fin(m: &mut Sculpt, p: &Palette, side: f32) {
    let rim = p.skin.mix(p.ivory, 0.39);
    let web = p.skin.mix(p.jewel, 0.38);
    let rays = [
        (-7.5, vec3(29., -12., -3.)),
        (-5., vec3(35., -6., -6.)),
        (-2., vec3(38., 2., -8.)),
        (1.5, vec3(41., 12., -10.)),
    ]
    .map(|(y, tip)| {
        let root = vec3(face::width(p, y, 17.) * side, y, 3.);
        (root, tip * vec3(side, 1., 1.))
    });
    for pair in rays.windows(2) {
        // Reversing the cross-strip order keeps both cheeks front-facing.
        for half in [0., 0.5] {
            for facing in SIDES {
                m.painted_panel(4, |t| {
                    SIDES.map(|edge| {
                        let u = half + 0.25 * (1. + edge * side * facing);
                        let root = pair[0].0.lerp(pair[1].0, u);
                        let tip = pair[0].1.lerp(pair[1].1, u);
                        let scallop = 4. * u * (1. - u);
                        let point = root.lerp(tip, t * (1. - 0.19 * scallop))
                            + Vec3::Z * (facing * 0.16 + scallop * t * (1. - t) * 3.);
                        let tint = web
                            .mix(rim, t * t * 0.63)
                            .tone(0.54 + 0.38 * t + 0.19 * scallop);
                        (point, tint)
                    })
                });
            }
        }
    }
    for (root, tip) in rays {
        m.sweep(
            rim,
            0.9,
            &[(root, 1.16), (root.lerp(tip, 0.66), 0.65), (tip, 0.16)],
        );
    }
}

fn scales(m: &mut Sculpt, p: &Palette, side: f32) {
    let pearl = p.ivory.mix(p.jewel, 0.37);
    let deep = p.skin.mix(p.ink, 0.51);
    // Alternate small and large scales along the cheekbone. Their lit
    // edges face up, with a shaded overlap on the lower half.
    for (x, y, r) in [
        (9.1, -5.7, 0.56),
        (10.7, -5.34, 0.82),
        (12.55, -4.95, 0.94),
        (14.45, -4.34, 0.76),
        (11.65, -6.49, 0.59),
        (13.47, -5.97, 0.72),
    ] {
        m.painted_panel(4, |t| {
            let u = 2. * t - 1.;
            let h = r * (0.74 - 0.67 * u * u);
            let x = side * x + r * u;
            let y = y + 0.18 * side * u;
            let at = |v| face::surface(p, x, v) + Vec3::Z * (0.21 + h * 0.18);
            [
                (at(y - h), deep.mix(p.skin, 0.34)),
                (at(y + h), pearl.mix(p.skin, 0.18 + 0.51 * u * u)),
            ]
        });
    }
    for i in 0..3_u8 {
        let f = f32::from(i);
        m.painted_panel(5, |t| {
            let u = 0.5 + side * (t - 0.5);
            let arch = 4. * u * (1. - u);
            let x = side * (10.9 - f * 0.38 + (4.7 - f * 0.33) * u);
            let y = -8.4 - 1.38 * f + 2.05 * u - 0.34 * arch;
            let h = 0.04 + 0.36 * arch;
            [
                (face::surface(p, x, y - h) + Vec3::Z * 0.2, deep),
                (
                    face::surface(p, x, y + h) + Vec3::Z * 0.31,
                    p.skin.mix(pearl, 0.42),
                ),
            ]
        });
    }
}

fn stone(m: &mut Sculpt, p: &Palette, side: f32) {
    let slate = p.skin.mix(p.ink, 0.45);
    let ore = p.gold.mix(p.skin, 0.31);
    let quartz = p.eye.mix(p.ivory, 0.29);
    // A low shelf over the brow, leaving room below for the blink joint.
    m.painted_panel(10, |t| {
        let f = 0.5 + side * (t - 0.5);
        let arch = 4. * f * (1. - f);
        let x = side * (4.3 + 9.9 * f + p.sculpt.eye_offset() * (1. - 0.55 * f));
        let y = 4.48 + p.sculpt.brow_offset() + 0.92 * arch - 0.31 * p.age;
        [
            (
                face::surface(p, x, y - 0.24 * arch) + Vec3::Z * (0.18 + 0.72 * arch),
                slate,
            ),
            (
                face::surface(p, x, y + 0.16 + 0.74 * arch) + Vec3::Z * 0.14,
                p.skin.tone(1.34),
            ),
        ]
    });
    let vein = |m: &mut Sculpt, a: Vec2, b: Vec2, thickness: f32| {
        let cross = (b - a).normalize().perp() * side * thickness;
        m.painted_panel(2, |t| {
            let center = a.lerp(b, t);
            let at = |v: Vec2| face::surface(p, side * v.x, v.y) + Vec3::Z * 0.23;
            [(at(center - cross), slate), (at(center + cross), ore)]
        });
    };
    let start = vec2(13.15, -5.15);
    let fork = vec2(10.3, -7.2);
    let end = vec2(11.45, -8.33);
    vein(m, start, fork, 0.24);
    vein(m, fork, end, 0.19);
    vein(m, end, vec2(8.82, -10.77), 0.12);
    vein(m, fork, vec2(8.01, -7.64), 0.1);
    vein(m, start, vec2(15.15, -3.63), 0.21);
    vein(m, start, vec2(14.65, -7.41), 0.12);
    facet(m, p, side * start.x, start.y, 1.42, quartz);
    facet(m, p, side * 9.68, -7.34, 0.53, ore);
    facet(
        m,
        p,
        side * 12.62,
        5.51 + p.sculpt.brow_offset(),
        0.93,
        quartz,
    );
}

/// Four sharp bevels around a small raised table, each sampling the
/// underlying cheek at both ends so the setting stays flush on a narrow jaw.
fn facet(m: &mut Sculpt, p: &Palette, x: f32, y: f32, r: f32, paint: Paint) {
    for (lo, hi) in [(-1., 0.), (0., 1.)] {
        for side in SIDES {
            m.painted_panel(1, |t| {
                let u = lo + (hi - lo) * t;
                let at = |v: f32| {
                    let h = 0.07 + (1. - u.abs()) * 1.18;
                    let pos = face::surface(p, x + r * u, y + r * h * v);
                    pos + Vec3::Z * (0.24 + 0.78 * r * (1. - u.abs()) * (1. - v.abs()))
                };
                let shade = 0.71 + 0.32 * side - 0.14 * lo;
                [
                    (at(0.5 * (side - 1.)), paint.tone(shade)),
                    (
                        at(f32::midpoint(side, 1.)),
                        paint.mix(p.ivory, 0.24).tone(shade + 0.31),
                    ),
                ]
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_world_protocol::Appearance;
    use bevy::mesh::VertexAttributeValues::Float32x3;

    #[test]
    fn details_follow_sculpted_cheeks_and_fins_tuck_under_hoods() {
        for people in [People::Riverfolk, People::Stoneborn] {
            for step in [-Appearance::MAX_SCULPT, Appearance::MAX_SCULPT] {
                let appearance = Appearance {
                    people,
                    sculpt: [step; 12],
                    ..default()
                };
                let actor = Avatar::player(appearance);
                let palette = Palette::new(appearance);
                for hood in [false, true] {
                    let mut details = Sculpt::default();
                    add(
                        &mut details,
                        &palette,
                        if hood {
                            actor.equipped(&[Item::Hood])
                        } else {
                            actor
                        },
                    );
                    let mesh = details.mesh();
                    let Some(Float32x3(points)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION) else {
                        panic!()
                    };
                    let Some(Float32x3(normals)) = mesh.attribute(Mesh::ATTRIBUTE_NORMAL) else {
                        panic!()
                    };
                    assert!(normals.iter().all(|&n| Vec3::from(n).is_normalized()));
                    assert!(points.iter().all(|&v| Vec3::from(v).is_finite()));
                    assert_eq!(
                        points.iter().any(|point| point[0].abs() > 0.3),
                        people == People::Riverfolk && !hood
                    );
                }
            }
        }
    }
}

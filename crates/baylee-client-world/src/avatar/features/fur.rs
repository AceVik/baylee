//! Catfolk pelage. The dense undercoat is a continuous surface. A few
//! textured locks establish the silhouette and fine guard hairs follow
//! the flow of the fur between them, including on the mobile ears.

#![allow(
    clippy::many_single_char_names,
    reason = "the avatar's geometry and colour math names its terms as its formulas do"
)]

use super::{Paint, Palette, SIDES, Sculpt};
use crate::avatar::face;
use bevy::prelude::*;

/// Two bent quads per tuft, tapering to a fine edge. Choose the winding
/// from the direction of growth so mirrored strokes both face the camera.
pub(super) fn tuft(m: &mut Sculpt, dye: Paint, root: Vec3, tip: Vec3, breadth: f32, bend: f32) {
    let edge = Vec3::Z.cross(tip - root).normalize();
    m.painted_panel(2, |t| {
        let arc = 4. * t * (1. - t);
        let point = root.lerp(tip, t) + (edge * bend + Vec3::Z * 0.19) * arc;
        let width = edge * breadth * (1. - 0.966 * t);
        let tone = 0.56 + t * 0.64;
        [
            (point - width, dye.tone(tone)),
            (point + width, dye.tone(tone + 0.21)),
        ]
    });
}

/// Shared sculpt-space pivot at the root of each ear, above the temple.
pub(in crate::avatar) fn ear_root(side: f32) -> Vec3 {
    vec3(side * 16., 18., -1.3)
}

pub(super) fn ear(m: &mut Sculpt, p: &Palette, s: f32) {
    let tilt = Quat::from_rotation_z(-s * 0.32);
    // The ear roots sit above the temples where the cranium stays fixed.
    let at = |x, y, z| ear_root(s) + tilt * vec3(x, y, z);
    let cream = p.ivory.mix(p.skin, 0.38);
    let inner = Paint::from([154, 80, 68]).mix(p.skin, 0.21);
    let tip = p.ink.mix(p.skin, 0.21);
    // Fold the shell inwards in front. Rim, inner ear and back share
    // the same contour when seen in profile.
    let rows = [
        (-5., 10., 6.),
        (0., 11.6, 7.6),
        (6., 9.1, 6.2),
        (12., 5.9, 4.3),
        (16., 3.4, 2.66),
        (19., 1.48, 1.31),
    ];
    m.painted_rings(
        16,
        rows.len(),
        at(0., -5., 0.),
        at(0., 20., 0.),
        p.skin,
        |i, a| {
            let (y, width, depth) = rows[i];
            let (x, z) = a.sin_cos();
            let pocket = z.max(0.).powi(8);
            let dye = if i >= 4 {
                p.skin.mix(tip, if i == 5 { 0.96 } else { 0.49 })
            } else if z > 0.6 {
                cream.mix(inner, (pocket * 1.8).min(1.))
            } else {
                p.skin.tone(0.65 + 0.29 * (a * 6.).sin())
            };
            (at(x * width, y, depth * (z - 0.73 * pocket)), dye)
        },
    );
    m.lock(
        tip,
        0.57,
        &[
            (at(0., 15., 0.2), 1.56),
            (at(0.56 * s, 19.2, 0.37), 1.16),
            (at(1.82 * s, 24.7, -0.92), 0.12),
        ],
    );
    for sign in SIDES {
        for i in 0..8_u8 {
            let t = f32::from(i) / 7.;
            let wave = (37. * t + sign * s).sin();
            let y = 1.7 + 11.7 * t;
            let x = sign * (7.4 - 3.78 * t);
            let z = 4.8 - 2.6 * t;
            let root = at(x, y, z);
            let end = at(x * (0.32 + t * 0.41), y + 3.3 + wave, z + 1.1);
            tuft(
                m,
                cream.tone(0.95 + 0.28 * wave),
                root,
                end,
                0.97 - 0.48 * t,
                0.51 * sign,
            );
        }
    }
    for i in 0..5_u8 {
        let t = f32::from(i);
        tuft(
            m,
            tip,
            at(s * (2.9 - t * 0.6), 13. + t, 1.5),
            at(s * (6.2 - t * 1.48), 17.7 + 1.36 * t, 0.2),
            0.45,
            s * 0.43,
        );
    }
}

/// The whisker pads take the place of lips on Catfolk. Attach the
/// whiskers and chin tufts in the same space as the sculpted muzzle.
fn pad(p: &Palette, x: f32, y: f32, z: f32) -> Vec3 {
    let weight = (1. - (y + 14.).abs() * 0.13).max(0.);
    let width = p.sculpt.width_scale(y) * (1. + 0.19 * p.sculpt.mouth_width * weight);
    vec3(
        x * width,
        p.sculpt.chin_y(y),
        z + 0.91 * p.sculpt.lip_fullness * weight,
    )
}

pub(super) fn muzzle(m: &mut Sculpt, p: &Palette) {
    pads(m, p);
    for side in SIDES {
        cheek(m, p, side);
    }
}

pub(super) fn pads(m: &mut Sculpt, p: &Palette) {
    let cream = p.ivory.mix(p.skin, 0.42);
    // Chin and paired whisker pads grow from one shell. Darken the
    // crease on the centre line where the pads meet below the nose.
    let rows = [
        (-21., 3.8, 3.7, 16.),
        (-18.7, 6.8, 5., 17.1),
        (-16., 8.5, 5.3, 17.9),
        (-14.6, 9.7, 6., 18.3),
        (-12., 10.4, 6.9, 18.9),
        (-9.8, 9.1, 6.2, 18.8),
        (-7.8, 6.5, 4.3, 18.8),
    ];
    m.painted_rings(
        24,
        rows.len(),
        pad(p, 0., -21.6, 16.),
        pad(p, 0., -7., 18.),
        cream,
        |i, a| {
            let (height, width, depth, offset) = rows[i];
            let (x, front) = a.sin_cos();
            let cleft = if (3..=5).contains(&i) {
                front.max(0.).powi(72)
            } else {
                0.
            };
            let stripe = if i == 2 { 0.57 } else { 0. };
            let paint = cream.mix(p.skin, 0.57 * x * x + if i == 6 { 0.41 } else { 0. });
            let shade = 0.94 + 0.09 * (a * 9.).sin() - 0.66 * cleft - stripe;
            let pos = pad(
                p,
                width * x,
                height - 0.83 * x.abs(),
                offset + depth * front - 0.89 * cleft,
            );
            (pos, paint.tone(shade))
        },
    );
    for side in SIDES {
        whiskers(m, p, cream, side);
    }
    let width = 1. + 0.24 * p.sculpt.nose_width;
    let drop = 1.1 * p.sculpt.nose_length;
    let tip = 0.55 * p.sculpt.nose_length + 0.56 * p.sculpt.lip_fullness;
    m.profile(
        p.skin,
        &[
            [-9.3 - drop, 4. * width, 3., 22. + tip],
            [-6.6 - drop, 4.55 * width, 3.2, 21.3 + tip],
            [-2.7, 3.04 * width, 2.67, 19.9],
            [2., 3., 1.5, 18.9],
        ],
    );
    m.profile(
        p.ink,
        &[
            [-11.6 - drop, 0.6 * width, 1., 25.35 + tip],
            [-8.7 - drop, 3.8 * width, 2., 24.9 + tip],
            [-7.6 - drop, 3.1 * width, 1.52, 24.86 + tip],
        ],
    );
}

fn whiskers(m: &mut Sculpt, p: &Palette, cream: Paint, s: f32) {
    for i in 0..4_u8 {
        let f = f32::from(i);
        let root = pad(p, s * (6.7 - 0.71 * f), -10.96 - f * 1.19, 23.64 + 0.22 * f);
        let tip = vec3(s * (22.5 + (f * 1.83).sin() * 2.17), -9.1 - 2.53 * f, 27.);
        tuft(m, cream.tone(1.37), root, tip, 0.21, s * (1.12 + f * 0.16));
    }
    for i in 0..9_u8 {
        let t = f32::from(i) / 8.;
        let root = pad(
            p,
            s * (0.31 + 6.76 * t),
            -18.3 + 0.61 * t,
            22.24 - 3.21 * t * t,
        );
        let end = root + vec3(s * (0.52 + t * 2.1), -3.72 + 0.93 * (35. * t).cos(), -1.16);
        tuft(m, cream, root, end, 0.71, 0.21 * s);
    }
}

fn cheek(m: &mut Sculpt, p: &Palette, s: f32) {
    let stripe = p.skin.tone(0.29);
    for i in 0..3_u8 {
        let t = f32::from(i);
        let y = -5.3 - 4.28 * t;
        let x = face::width(p, y, 16.8 - 1.71 * t);
        let root = face::surface(p, x * s, y);
        let outer = vec3(
            s * (22.2 - t * 1.3) * p.sculpt.width_scale(y),
            y - 1.3,
            7.41 + 0.58 * p.sculpt.cheekbones,
        );
        m.lock(
            p.skin.mix(p.ivory, t * 0.16),
            0.7,
            &[
                (root - Vec3::Z * 2., 0.23),
                (root.lerp(outer, 0.49) + Vec3::Z, 3.02),
                (outer, 2.67),
                (outer + vec3(4.5 * s, 3.2 - 3.29 * t, -3.81), 0.14),
            ],
        );
        for j in 0..8_u8 {
            let f = f32::from(j) / 7.;
            let wave = (f * 26. + t * 2.64).sin();
            let from = face::surface(
                p,
                s * (7.34 + 6.2 * f) * p.sculpt.width_scale(y),
                y - 1.9 + 1.71 * f,
            );
            let to = root.lerp(outer, f) + vec3(2.7 * s, 0.92 * wave - t, 1.86);
            let dye = if j <= 2 && i < 2 {
                stripe
            } else {
                p.skin.mix(p.ivory, 0.19 + t * 0.14)
            };
            tuft(m, dye.tone(0.94 + 0.26 * wave), from, to, 0.73, s * 0.53);
        }
    }
    for i in 0..4_u8 {
        let t = f32::from(i);
        let root = face::surface(p, s * (1.56 + t * 1.43), 3.1 + t * 0.71);
        let tip = face::surface(p, s * (2.3 + 2.28 * t), 10.5 - t * 0.2);
        tuft(m, stripe, root + Vec3::Z * 0.34, tip, 0.61, s * 0.66);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_world_protocol::{Appearance, Gender, People};
    use bevy::mesh::VertexAttributeValues::{Float32x2, Float32x3};

    #[test]
    fn tapered_fur_has_lit_surfaces_and_strand_coordinates_on_both_sides() {
        for gender in [Gender::Masculine, Gender::Feminine] {
            for face in 0..Appearance::FACES {
                let p = Palette::new(Appearance {
                    people: People::Catfolk,
                    gender,
                    face,
                    ..default()
                });
                let mut m = Sculpt::default();
                muzzle(&mut m, &p);
                for s in SIDES {
                    ear(&mut m, &p, s);
                }
                let mesh = m.portrait_mesh();
                assert!(mesh.indices().unwrap().len() / 3 <= 1_800);
                let Some(Float32x3(vertices)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION) else {
                    panic!("missing fur positions")
                };
                let Some(Float32x3(normals)) = mesh.attribute(Mesh::ATTRIBUTE_NORMAL) else {
                    panic!("missing fur normals")
                };
                let Some(Float32x2(uv)) = mesh.attribute(Mesh::ATTRIBUTE_UV_0) else {
                    panic!("missing fur texture coordinates")
                };
                for (&point, &normal) in vertices.iter().zip(normals) {
                    assert!(Vec3::from(point).is_finite());
                    assert!(
                        Vec3::from(normal).is_normalized(),
                        "{gender:?}/{face}: {point:?}"
                    );
                }
                for side in SIDES {
                    for height in [-0.06, 0.33] {
                        assert!(
                            vertices.iter().zip(uv).any(|(&[x, y, _], tex)| {
                                x * side > 0.14 && (y - height).abs() < 0.1 && tex[1] > 0.1
                            }),
                            "no textured fur at {side}, {height}"
                        );
                    }
                }
            }
        }
    }
}

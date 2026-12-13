//! Branching trees built directly into the containing garden or grove. Bark
//! runs in fluted strips through bends. Each fork carries its own light and
//! shadow and ends in a loose crown with gaps for light to reach the ground.

use std::f32::consts::TAU;

use bevy::prelude::*;

use super::foliage::{GOLDEN_ANGLE, face, heading, pigment, spray};
use super::{Patch, Scatter};

#[derive(Clone, Copy)]
struct Rib {
    point: Vec3,
    normal: Vec3,
    tint: Vec3,
}

/// Carry the same cross section through each bend, so ridges never jump
/// between sides. The ends are buried in the earth, other limbs or foliage.
fn limb<const N: usize>(patch: &mut Patch, path: &[(Vec3, f32)]) {
    let bark = pigment(0x71_48_37);
    let cleft = pigment(0x33_22_27);
    let moss = pigment(0x63_64_36);
    let spokes: [_; N] = std::array::from_fn(|i| (TAU * i as f32 / N as f32).sin_cos());
    let mut right = (path[1].0 - path[0].0).normalize().any_orthonormal_vector();
    let mut last: Option<[Rib; N]> = None;
    for (i, &(centre, radius)) in path.iter().enumerate() {
        let start = path[i.saturating_sub(1)].0;
        let end = path[(i + 1).min(path.len() - 1)].0;
        let tangent = (end - start).normalize();
        let across = tangent
            .cross(right)
            .normalize_or(tangent.any_orthonormal_vector());
        right = across.cross(tangent);
        let ring = std::array::from_fn(|j| {
            let (s, c) = spokes[j];
            let normal = right * c + across * s;
            let ridge = (j * 7 % 13) as f32 / 13.0;
            let lichen = (normal.y * 0.6 - normal.z * 0.4).max(0.0);
            let tint = cleft.lerp(bark, ridge).lerp(moss, lichen);
            Rib {
                point: centre + normal * radius * (0.87 + ridge * 0.26),
                normal,
                tint: if i == 0 { tint * 0.5 } else { tint },
            }
        });
        if let Some(lower) = last {
            for j in 0..N {
                let k = (j + 1) % N;
                for tri in [[lower[j], lower[k], ring[k]], [ring[k], ring[j], lower[j]]] {
                    face(
                        patch,
                        tri.map(|v| v.point),
                        tri.map(|v| v.normal),
                        tri.map(|v| v.tint),
                    );
                }
            }
        }
        last = Some(ring);
    }
}

fn roots(patch: &mut Patch, base: Vec3, size: f32, rng: &mut Scatter) {
    for i in 0..5 {
        let dir = heading(i as f32 * TAU / 5.0 + rng.range(-0.4, 0.4));
        let end = dir * rng.range(0.51, 0.88) - Vec3::Y * 0.09;
        let kink = Vec3::Y.cross(dir) * rng.range(-0.09, 0.09);
        limb::<5>(
            patch,
            &[
                (base + Vec3::Y * size * 0.39, 0.154 * size),
                (
                    base + (dir * 0.36 + kink + Vec3::Y * 0.064) * size,
                    0.099 * size,
                ),
                (base + end * size, 0.034 * size),
            ],
        );
    }
}

fn crown(patch: &mut Patch, at: Vec3, radius: f32, colors: [Vec3; 3], rng: &mut Scatter) {
    let [shadow, body, light] = colors;
    let phase = rng.range(0.0, TAU);
    for j in 0..12 {
        let v = heading(phase + j as f32 * GOLDEN_ANGLE);
        let rise = j as f32 * 0.108 - 0.54;
        let length = rng.range(0.84, 1.18) * (1.0 - rise * rise * 0.77);
        let span = (v * length + Vec3::Y * rise) * radius;
        let top = (0.44 + rise * 0.71 - v.x * 0.12).clamp(0.0, 1.0);
        let rim = body.lerp(light, top * rng.range(0.39, 1.0));
        spray(
            patch,
            at,
            span,
            radius * rng.range(0.39, 0.56),
            [shadow, shadow.lerp(body, top), rim],
            rng,
        );
    }
}

pub(in crate::scene) fn tree(
    patch: &mut Patch,
    at: Vec3,
    size: f32,
    color: [u32; 3],
    rng: &mut Scatter,
) {
    let phase = rng.range(0.0, TAU);
    let lean = heading(phase);
    let side = Vec3::Y.cross(lean);
    let point = |height, offset| at + size * (Vec3::Y * height + offset);
    let trunk = [
        (point(-0.06, Vec3::ZERO), 0.33),
        (point(0.46, 0.023 * lean), 0.21),
        (point(1.16, -0.07 * lean), 0.17),
        (point(1.79, 0.045 * side), 0.145),
        (point(2.42, 0.19 * lean), 0.103),
        (point(3.05, 0.08 * lean - 0.16 * side), 0.065),
        (point(3.57, -0.12 * lean), 0.023),
    ]
    .map(|(p, r)| (p, r * size));
    roots(patch, at, size, rng);
    limb::<12>(patch, &trunk);
    let [shade, body, tip] = color.map(pigment);
    for i in 0..6 {
        let dir = heading(phase + i as f32 * GOLDEN_ANGLE);
        let lateral = Vec3::Y.cross(dir) * rng.pick(&[-1.0, 1.0]);
        let offset = i as f32 * 0.2;
        let start = trunk[2 + i / 2].0;
        let spread = rng.range(0.83, 1.0) - 0.21 * offset;
        let end = point(2.38 + offset, dir * spread);
        let elbow = start.lerp(end, 0.43) + size * (dir * 0.21 - lateral * 0.11);
        let fork = elbow.lerp(end, 0.52) + size * lateral * 0.146;
        let twig = fork + size * (0.57 * lateral + 0.17 * Vec3::Y);
        limb::<6>(
            patch,
            &[
                (start, 0.119 * size),
                (elbow, 0.091 * size),
                (fork, 0.055 * size),
                (end, 0.027 * size),
            ],
        );
        limb::<4>(
            patch,
            &[
                (fork, 0.053 * size),
                (fork.lerp(twig, 0.62) - Vec3::Y * size * 0.085, 0.035 * size),
                (twig, 0.015 * size),
            ],
        );
        let high = body.lerp(tip, 0.41 + 0.5 * offset);
        crown(patch, twig, 0.51 * size, [shade, body * 0.86, high], rng);
        crown(
            patch,
            end,
            size * rng.range(0.65, 0.8),
            [shade, body, high],
            rng,
        );
    }
    crown(patch, trunk[6].0, 0.81 * size, [shade, body, tip], rng);
}

/// Uneven whorls on a slender leader. Lower boughs sag under their own
/// weight, while new growth near the tip reaches up to the light.
pub(in crate::scene) fn pine(patch: &mut Patch, at: Vec3, size: f32, rng: &mut Scatter) {
    let phase = rng.range(0.0, TAU);
    let lean = heading(phase) * rng.range(0.04, 0.29);
    let centre = |h: f32| at + (Vec3::Y * h + lean * (h * 0.17).powi(2)) * size;
    roots(patch, at, size, rng);
    limb::<9>(
        patch,
        &[
            (centre(-0.065), size * 0.31),
            (centre(0.55), size * 0.196),
            (centre(2.1), size * 0.14),
            (centre(3.69), size * 0.095),
            (centre(5.83), size * 0.023),
        ],
    );

    let shadow = pigment(0x0b_20_25);
    let body = pigment(rng.pick(&[0x1c_48_42, 0x1b_3d_39, 0x24_4a_3e]));
    let light = pigment(rng.pick(&[0x57_82_64u32, 0x60_82_51, 0x47_7c_6c]));
    for i in 0..13 {
        let level = i as f32 / 12.0;
        let reach = 1.46 - level * level * 1.19;
        let angle = phase + i as f32 * GOLDEN_ANGLE;
        let base = centre(1.46 + level * 4.31);
        for j in 0..6 {
            let v = heading(angle + j as f32 * TAU / 6.0 + rng.range(-0.27, 0.27));
            let dy = level.mul_add(0.61, rng.range(-0.51, -0.25));
            let span = (v * reach * rng.range(0.74, 1.08) + Vec3::Y * dy) * size;
            if i < 3 && j % 2 == 0 {
                limb::<4>(
                    patch,
                    &[(base, size * 0.065), (base + span * 0.53, size * 0.023)],
                );
            }
            let tint = body.lerp(light, rng.range(0.16, 0.63) + 0.32 * level);
            spray(
                patch,
                base,
                span,
                (0.48 - 0.34 * level) * size,
                [shadow, body, tint],
                rng,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::mesh::VertexAttributeValues::Float32x3;

    use super::*;

    #[test]
    fn crowns_stay_within_the_groves_height_and_triangle_budgets() {
        let mut rng = Scatter(0x24_3a_6c);
        for _ in 0..12 {
            let mut oak = Patch::default();
            let mut fir = Patch::default();
            tree(
                &mut oak,
                Vec3::ZERO,
                1.0,
                [0x12_30_2d, 0x28_54_41, 0x76_93_4d],
                &mut rng,
            );
            pine(&mut fir, Vec3::ZERO, 1.0, &mut rng);
            for (plant, height, budget) in [(oak, 4.3, 3000), (fir, 6.2, 1500)] {
                let mesh = plant.mesh();
                let Some(Float32x3(vertices)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION) else {
                    panic!("missing tree geometry");
                };
                let Some(Float32x3(normals)) = mesh.attribute(Mesh::ATTRIBUTE_NORMAL) else {
                    panic!("missing canopy normals");
                };
                assert_eq!(normals.len(), vertices.len());
                assert!((1..=budget * 3).contains(&vertices.len()));
                for (&point, &n) in vertices.iter().zip(normals) {
                    let p = Vec3::from(point);
                    assert!(p.is_finite() && p.y <= height, "{p}");
                    assert!(Vec3::from(n).is_normalized(), "vertex {p} has {n:?}");
                }
            }
        }
    }
}

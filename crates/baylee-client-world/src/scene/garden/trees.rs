//! Branching trees built directly into the containing garden or grove. Bark
//! runs in fluted strips through bends. Each fork carries its own light and
//! shadow and ends in a loose crown with gaps for light to reach the ground.

use std::f32::consts::TAU;

use bevy::prelude::*;

use super::foliage::{GOLDEN_ANGLE, heading, pigment, spray};
use super::{Planting, Scatter, atlas::Print};

/// Carry the same cross section through each bend, so ridges never jump
/// between sides. The ends are buried in the earth, other limbs or foliage.
pub(in crate::scene) fn limb<const N: usize>(patch: &mut Planting, path: &[(Vec3, f32)]) {
    let bark = pigment(0x9a_6d_4d);
    let cleft = pigment(0x49_36_35);
    let moss = pigment(0x85_89_57);
    let spokes: [_; N] = std::array::from_fn(|i| (TAU * i as f32 / N as f32).sin_cos());
    let mut right = (path[1].0 - path[0].0).normalize().any_orthonormal_vector();
    let mut last: Option<[u32; N]> = None;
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
            let u = (2. * j as f32 / N as f32 - 1.).abs();
            let v = i as f32 / (path.len() - 1) as f32;
            let ridge = ((j * 7 % 13) as f32 + 1.6 * (v * 5. + s).sin()) / 14.;
            let lichen = (normal.y * 0.6 - normal.z * 0.4).max(0.0);
            let tint = cleft.lerp(bark, ridge).lerp(moss, lichen);
            patch.vertex(
                centre + normal * radius * (0.87 + ridge * 0.26),
                normal,
                if i == 0 { tint * 0.5 } else { tint },
                patch.flex(centre.y),
                Print::Bark.uv(u, v),
            )
        });
        if let Some(lower) = last {
            for j in 0..N {
                let k = (j + 1) % N;
                patch.quad(lower[j], lower[k], ring[k], ring[j]);
            }
        }
        last = Some(ring);
    }
}

fn roots(patch: &mut Planting, base: Vec3, size: f32, rng: &mut Scatter) {
    patch.root_height = base.y;
    let phase = rng.range(0., TAU);
    for i in 0..6 {
        let v = heading(phase + i as f32 * GOLDEN_ANGLE + rng.range(-0.2, 0.2));
        let side = Vec3::Y.cross(v) * rng.range(-0.31, 0.31);
        let reach = v * rng.range(0.48, 0.97);
        let start = base + Vec3::Y * size * rng.range(0.24, 0.52);
        let elbow = base + (v * 0.29 + Vec3::Y * 0.107) * size;
        let fork = base + (reach * 0.67 + side * 0.52 + Vec3::Y * 0.024) * size;
        let toe = base + (reach + side - Vec3::Y * 0.086) * size;
        limb::<5>(
            patch,
            &[
                (start, 0.129 * size),
                (elbow, 0.097 * size),
                (fork, 0.053 * size),
                (toe, 0.012 * size),
            ],
        );
        if i % 2 == 0 {
            let end = toe - side * size * 1.41;
            patch.nearby(|detail| limb::<3>(detail, &[(fork, 0.037 * size), (end, 0.011 * size)]));
        }
    }
}

/// Sprays spread from the last fork, curling outwards. A light gap
/// between two different forks survives even in the distant mesh.
fn crown(
    patch: &mut Planting,
    at: Vec3,
    outward: Vec3,
    radius: f32,
    [shadow, body, light]: [Vec3; 3],
    rng: &mut Scatter,
) {
    let phase = rng.range(0., TAU);
    let print = if body.x > body.y {
        Print::Copper
    } else {
        rng.pick(&[Print::Oak, Print::Birch])
    };
    for j in 0..8 {
        let v = heading(phase + j as f32 * GOLDEN_ANGLE);
        let rise = j as f32 * 0.143 + rng.range(-0.51, -0.37);
        let length = rng.range(0.69, 1.05) * (1. - rise * rise * 0.76);
        let span = (v * length + outward * 0.39 + Vec3::Y * rise) * radius;
        let top = (0.54 + rise * 0.73 - v.x * 0.16).clamp(0.06, 1.);
        let rim = body.lerp(light, top * rng.range(0.57, 1.));
        spray(
            patch,
            print,
            at,
            span,
            radius * rng.range(0.37, 0.54),
            [shadow, shadow.lerp(body, top), rim],
            rng,
        );
    }
}

pub(in crate::scene) fn tree(
    patch: &mut Planting,
    at: Vec3,
    size: f32,
    color: [u32; 3],
    rng: &mut Scatter,
) {
    let phase = rng.range(0., TAU);
    let lean = heading(phase);
    let side = Vec3::Y.cross(lean);
    let curl = rng.range(-0.23, 0.26);
    let reach = rng.range(0.83, 1.17);
    let shift = rng.range(0.11, 0.34);
    let point = |height, offset| at + size * (Vec3::Y * height + offset);
    let trunk = [
        (point(-0.06, Vec3::ZERO), 0.313),
        (point(0.39, lean * 0.022), 0.205),
        (point(1.04, lean * -0.081 + side * curl * 0.28), 0.159),
        (point(1.55, side * curl - lean * 0.019), 0.129),
        (point(2.07, lean * shift + side * curl), 0.108),
        (point(2.46, lean * shift * 0.69), 0.083),
        (point(3.06, lean * 0.10 - side * curl), 0.054),
        (point(rng.range(3.34, 3.61), lean * -shift), 0.018),
    ]
    .map(|(p, r)| (p, r * size));
    roots(patch, at, size, rng);
    limb::<12>(patch, &trunk);
    let [shade, body, tip] = color.map(pigment);
    for i in 0..6 {
        let dir = heading(phase + i as f32 * GOLDEN_ANGLE + rng.range(-0.21, 0.21));
        let side = Vec3::Y.cross(dir) * rng.pick(&[-1., 1.]);
        let level = i as f32 * 0.2;
        let start = trunk[2 + i / 2].0;
        let spread = reach * rng.range(0.85, 1.23) - level * 0.39;
        let end = point(2.19 + level * 1.14 + rng.range(-0.19, 0.14), dir * spread);
        let elbow = start.lerp(end, 0.38) + size * (dir * 0.236 - side * 0.18);
        let fork = elbow.lerp(end, 0.56) + size * side * 0.177;
        let crook = (dir * 0.09 + side * 0.029 - Vec3::Y * 0.072) * size;
        limb::<6>(
            patch,
            &[
                (start, 0.103 * size),
                (elbow, 0.075 * size),
                (fork, 0.044 * size),
                (fork.lerp(end, 0.61) + crook, 0.026 * size),
                (end, 0.013 * size),
            ],
        );
        let high = body.lerp(tip, 0.56 + 0.43 * level);
        let tint = [shade, body, high];
        for (root, angle) in [(fork, side), (elbow, -side)] {
            let rise = rng.range(0.12, 0.46);
            let twig = root + size * (angle * rng.range(0.36, 0.61) + Vec3::Y * rise + dir * 0.18);
            let bend = root.lerp(twig, 0.47) - Vec3::Y * size * 0.083 + dir * size * 0.108;
            limb::<4>(
                patch,
                &[
                    (root, 0.049 * size),
                    (bend, 0.031 * size),
                    (twig, 0.011 * size),
                ],
            );
            crown(patch, twig, angle, rng.range(0.42, 0.62) * size, tint, rng);
        }
        crown(patch, end, dir, size * rng.range(0.57, 0.76), tint, rng);
    }
    for (index, direction) in [(4, side), (5, -lean), (6, -side)] {
        crown(
            patch,
            trunk[index].0,
            direction,
            0.72 * size,
            [shade, body, body.lerp(tip, 0.59)],
            rng,
        );
    }
    crown(
        patch,
        trunk[7].0,
        -lean,
        0.75 * size,
        [shade, body, tip],
        rng,
    );
}

/// Uneven whorls with a small bare section near the foot. Lower boughs
/// sag under their own weight while young needles reach towards the light.
pub(in crate::scene) fn pine(patch: &mut Planting, at: Vec3, size: f32, rng: &mut Scatter) {
    let phase = rng.range(0., TAU);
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
    let shadow = pigment(0x10_27_29);
    let body = pigment(rng.pick(&[0x25_57_49, 0x22_48_42, 0x30_55_41]));
    let light = pigment(rng.pick(&[0x71_95_74, 0x75_98_5f, 0x5a_93_87]));
    let crown_width = rng.range(0.86, 1.11);
    let start = rng.range(1.28, 1.96);
    for i in 0..11 {
        let level = i as f32 * 0.1;
        let reach = (1.44 - level * (0.78 + 0.45 * level)) * crown_width;
        let angle = phase + i as f32 * GOLDEN_ANGLE;
        let tint = body.lerp(light, 0.23 + level * 0.31);
        for j in 0..6 {
            let turn = angle + j as f32 * TAU / 6. + rng.range(-0.31, 0.31);
            let v = heading(turn);
            let h = start + level * (5.71 - start) + rng.range(-0.125, 0.028);
            let base = centre(h);
            let dy = level.mul_add(0.58, rng.range(-0.59, -0.24));
            let span = (v * reach * rng.range(0.69, 1.04) + Vec3::Y * dy) * size;
            if i < 8 && j % 2 == 0 {
                patch.nearby(|detail| {
                    limb::<3>(
                        detail,
                        &[
                            (base, size * 0.043),
                            (base + span * 0.39 + Vec3::Y * size * 0.041, size * 0.029),
                            (base + span * 0.76, size * 0.009),
                        ],
                    );
                });
            }
            let print = if i % 3 == 0 {
                Print::Pine
            } else {
                Print::Needles
            };
            let rim = tint.lerp(light, rng.range(0.09, 0.79));
            spray(
                patch,
                print,
                base,
                span,
                (0.57 - 0.43 * level) * size,
                [shadow, body, rim],
                rng,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::mesh::VertexAttributeValues::{Float32x2, Float32x3, Float32x4};

    use super::*;

    #[test]
    fn planting_on_a_slope_keeps_each_trunk_rooted() {
        let mut plants = Planting::default();
        let mut rng = Scatter(0x653a_7b0e);
        for at in [Vec3::new(0.0, -1.0, -5.0), Vec3::new(0.0, 8.0, 5.0)] {
            pine(&mut plants, at, 1.0, &mut rng);
        }
        let mesh = plants.mesh();
        let Some(Float32x3(vertices)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION) else {
            panic!("missing tree geometry");
        };
        let Some(Float32x4(paint)) = mesh.attribute(Mesh::ATTRIBUTE_COLOR) else {
            panic!("missing wind data");
        };
        let Some(Float32x2(uv)) = mesh.attribute(Mesh::ATTRIBUTE_UV_0) else {
            panic!("missing foliage UVs");
        };
        assert_eq!(paint.len(), vertices.len());
        assert_eq!(uv.len(), vertices.len());
        assert!(uv.iter().flatten().all(|x| (0.0..=1.0).contains(x)));
        let mut roots = [0; 2];
        let mut tips = [0; 2];
        for (p, color) in vertices.iter().zip(paint) {
            let i = usize::from(p[2] > 0.0);
            let y = p[1] - [-1.0, 8.0][i];
            assert!((0.0..=0.25).contains(&color[3]));
            if y < 0.21 {
                assert!(color[3].abs() < f32::EPSILON);
                roots[i] += 1;
            } else if y > 5.5 {
                assert!(color[3] > 0.05);
                tips[i] += 1;
            }
        }
        assert!(roots.into_iter().chain(tips).all(|n| n > 0));
    }

    #[test]
    fn crowns_stay_within_the_groves_height_and_triangle_budgets() {
        let mut rng = Scatter(0x24_3a_6c);
        for _ in 0..12 {
            let mut oak = Planting::default();
            let mut fir = Planting::default();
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
                let indices = mesh.indices().unwrap();
                assert!((1..=budget * 3).contains(&indices.len()));
                assert!(indices.iter().all(|i| i < vertices.len()));
                assert!(vertices.len() < budget * 2);
                for (&point, &n) in vertices.iter().zip(normals) {
                    let p = Vec3::from(point);
                    assert!(p.is_finite() && p.y <= height, "{p}");
                    assert!(Vec3::from(n).is_normalized(), "vertex {p} has {n:?}");
                }
            }
        }
    }
}

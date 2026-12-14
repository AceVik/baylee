//! The merchants' counters and the two canopies at the foot of the bridge.

mod canvas;
mod goods;

use bevy::light::NotShadowCaster;
use bevy::prelude::*;

use super::{BRONZE, Cover, GOLD, INK, Painter, Patch, Scatter, TEAL, geometry::rgb, radial};

const TIMBER: u32 = 0x4d_30_27;
const BRASS: u32 = 0xad_74_37;
const RADIUS: f32 = 1.8;
const HEIGHT: f32 = 3.05;

/// Stacked rings for turned posts and vessels. Each pair of rings has a
/// sharp lip, continuous normals around its circumference and a new glaze.
fn turned(patch: &mut Patch, at: Vec3, n: u32, rings: &[(f32, f32, u32)]) {
    for pair in rings.windows(2) {
        let (y0, r0, color) = pair[0];
        let (y1, r1, _) = pair[1];
        let normal = |v: Vec3| (v * (y1 - y0) + Vec3::Y * (r0 - r1)).normalize();
        let dye = [rgb(color); 3];
        let p = |v: Vec3, r: f32, y: f32| at + v * r + Vec3::Y * y;
        for i in 0..n {
            let a = radial(i, n);
            let b = radial((i + 1) % n, n);
            let (na, nb) = (normal(a), normal(b));
            let (lo, hi) = (p(a, r0, y0), p(b, r1, y1));
            if r0 > 0.0 {
                patch.tri_smooth([lo, p(b, r0, y0), hi], [na, nb, nb], dye);
            }
            if r1 > 0.0 {
                patch.tri_smooth([hi, p(a, r1, y1), lo], [nb, na, na], dye);
            }
        }
    }
}

fn frame(patch: &mut Patch) {
    for x in [-1.46, 1.46] {
        let ridge = Vec3::new(x, 2.67, 0.0);
        for z in [-0.88, 0.88] {
            let foot = Vec3::new(x, 0.0, z);
            turned(
                patch,
                foot,
                10,
                &[
                    (0.0, 0.103, TIMBER),
                    (0.16, 0.103, BRASS),
                    (0.2, 0.106, TIMBER),
                    (0.26, 0.069, TIMBER),
                    (1.45, 0.067, BRASS),
                    (1.49, 0.073, TIMBER),
                    (1.86, 0.071, BRASS),
                    (1.92, 0.098, TIMBER),
                    (2.03, 0.091, BRONZE),
                ],
            );
            let brace = ridge + Vec3::Z * z * 0.5 - Vec3::Y * 0.52;
            patch.stem(foot + Vec3::Y * 2.02, brace, 0.046, 0.049, 8, TIMBER);
            patch.stem(brace, ridge - Vec3::Y * 0.1, 0.049, 0.05, 8, TIMBER);
            patch.stem(foot + Vec3::Y * 1.65, brace, 0.047, 0.06, 8, TIMBER);
        }
        turned(
            patch,
            ridge,
            12,
            &[
                (-0.1, 0.064, BRASS),
                (0.1, 0.085, GOLD),
                (0.126, 0.094, BRASS),
                (0.17, 0.047, BRONZE),
                (0.25, 0.091, GOLD),
                (0.38, 0.0, BRASS),
            ],
        );
    }
    patch.stem(
        Vec3::new(-1.5, 2.57, 0.0),
        Vec3::new(1.5, 2.57, 0.0),
        0.056,
        0.056,
        8,
        TIMBER,
    );
    for z in [-0.88, 0.88] {
        patch.stem(
            Vec3::new(-1.46, 1.99, z),
            Vec3::new(1.46, 1.99, z),
            0.04,
            0.04,
            8,
            TIMBER,
        );
    }
}

fn lamp(stall: &mut Patch, at: Vec3, glass: &mut Patch) {
    // Brass ribs and caps live in the opaque batch. Only the six small
    // panes need their own emissive material and can skip the shadow map.
    for sign in [-1.0, 1.0] {
        stall.column(
            at + Vec3::Y * (sign * 0.134 - 0.018),
            0.036,
            0.124,
            6,
            BRASS,
        );
        stall.stem(
            at + Vec3::Y * sign * 0.15,
            at + Vec3::Y * sign * 0.226,
            0.126,
            0.033,
            6,
            TIMBER,
        );
    }
    stall.column(at + Vec3::Y * 0.22, 0.21, 0.012, 6, BRASS);
    stall.stem(
        at + Vec3::Y * 0.43,
        at + Vec3::new(0.0, 0.43, -0.14),
        0.012,
        0.012,
        6,
        BRASS,
    );
    for i in 0..6 {
        let a = at + radial(i, 6) * 0.103;
        let b = at + radial(i + 1, 6) * 0.103;
        let offset = Vec3::Y * 0.13;
        glass.quad(a - offset, b - offset, b + offset, a + offset, 0xff_e8_b6);
        stall.column(a - offset, 0.26, 0.011, 5, BRONZE);
    }
}

pub(super) fn booth(rng: &mut Scatter) -> Patch {
    let mut counter = Patch::default();
    frame(&mut counter);
    canvas::canopy(&mut counter, false);
    goods::counter(&mut counter, rng, false);
    counter
}

pub(super) fn stalls(draw: &mut Painter, rng: &mut Scatter) {
    for sign in [-1.0, 1.0] {
        let light = draw.materials.add(StandardMaterial {
            emissive: LinearRgba::rgb(3.8, 1.8, 0.42),
            ..super::matte()
        });
        let mut stall = Patch::default();
        let mut glass = Patch::default();
        let pose = Transform::from_xyz(4.0 * sign, 0.0, -7.2);
        let location = Vec3::new(-1.23 * sign, 1.56, 1.02);
        frame(&mut stall);
        canvas::canopy(&mut stall, sign > 0.0);
        goods::counter(&mut stall, rng, sign > 0.0);
        lamp(&mut stall, location, &mut glass);
        crate::camera::lantern(draw.commands, draw.parent, pose.transform_point(location));

        let mesh = draw.meshes.add(stall.mesh());
        draw.building(mesh, pose, RADIUS, HEIGHT);
        let panes = draw.meshes.add(glass.mesh());
        let id = draw.prop(panes, light, pose);
        draw.commands.entity(id).insert((
            NotShadowCaster,
            Cover {
                radius: RADIUS,
                height: HEIGHT,
                transparent: false,
            },
        ));
    }
}

/// Strings sag in arcs between pairs of anchors. Keep the centre clear so
/// flags don't cross the hero or the names behind them in the default view.
pub(super) fn bunting(p: &mut Patch, start: Vec3, end: Vec3) {
    let n = 12;
    let at = |i: u32| {
        let t = i as f32 / n as f32;
        start.lerp(end, t) - Vec3::Y * (t * (1.0 - t) * 2.4)
    };
    for i in 0..n {
        let left = at(i);
        let right = at(i + 1);
        p.stem(left, right, 0.012, 0.012, 3, 0x6d_48_2f);
        let foot = left.midpoint(right) - Vec3::Y * 0.39 + 0.08 * radial(i, 5);
        let hue = [TEAL, 0x86_2d_3c, 0x99_53_2c, 0x37_4a_63][i as usize % 4];
        let a = left.lerp(right, 0.14);
        let b = left.lerp(right, 0.86);
        let pleat = (right - left).cross(Vec3::Y).normalize() * 0.052;
        let mid = a.midpoint(b) + pleat;
        for edge in [a, b] {
            let hem = edge.lerp(foot, 0.62);
            let fold = mid.lerp(foot, 0.6);
            p.quad(edge, mid, fold, hem, hue);
            p.tri(hem, fold, foot, BRASS);
        }
        p.bud(foot, Vec3::splat(0.022), GOLD);
    }
}

#[cfg(test)]
mod tests {
    use bevy::mesh::VertexAttributeValues::Float32x3;

    use super::*;

    #[test]
    fn both_counters_and_canopies_have_valid_normals_and_fit_the_market() {
        for east in [false, true] {
            let mut patch = Patch::default();
            frame(&mut patch);
            canvas::canopy(&mut patch, east);
            goods::counter(&mut patch, &mut Scatter(0x24_3a_6c), east);
            let mesh = patch.mesh();
            let Some(Float32x3(vertices)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION) else {
                panic!("missing stall geometry");
            };
            let Some(Float32x3(normals)) = mesh.attribute(Mesh::ATTRIBUTE_NORMAL) else {
                panic!("missing stall normals");
            };
            assert_eq!(normals.len(), vertices.len());
            for (&point, &n) in vertices.iter().zip(normals) {
                let p = Vec3::from(point);
                assert!(
                    p.is_finite() && p.x.abs() < RADIUS && p.z.abs() < 1.2 && p.y < HEIGHT + 0.001,
                    "{p}"
                );
                assert!(Vec3::from(n).is_normalized(), "vertex {p} has {n:?}");
            }
        }
    }
}

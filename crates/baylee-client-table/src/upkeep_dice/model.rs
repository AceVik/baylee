//! The regularised Meshy cage. Flat faces have distinct UVs but meet the same
//! twelve cylindrical fillets and six spherical tip patches at tangent edges.
use super::BEVEL;
use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};
use std::f32::consts::SQRT_2;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub(super) enum Face {
    Scry,
    Beast,
    Warrior,
    Eye,
    Life,
    Cage,
    Bolt,
    Grave,
}

use Face::{Beast, Bolt, Cage, Eye, Grave, Life, Scry, Warrior};
use Vec3 as V;

impl Face {
    pub(super) const ALL: [Self; 8] = [Scry, Beast, Warrior, Eye, Life, Cage, Bolt, Grave];

    pub(super) fn glyph(self) -> char {
        char::from_u32(0xe900 + self as u32).expect("eight private use glyphs")
    }

    // Tip, then counter-clockwise from outside. Both physical dice have the
    // same handedness. Only the first two are printed on inverted triangles.
    fn corners(self) -> [V; 3] {
        let [x, y, z] = [V::X, V::Y, V::Z];
        match self {
            Scry => [x, z, -y],
            Beast => [x, y, z],
            Warrior => [y, x, -z],
            Eye => [y, -z, -x],
            Life => [y, -x, z],
            Cage => [-y, z, -x],
            Bolt => [-y, -x, -z],
            Grave => [-y, -z, x],
        }
    }

    // Normalised by the sharp edge length. In the photo the tip is either
    // (0.5, 0) or (0.5, sqrt(3)/2). Preserve even the off-centre Scry fan.
    fn print(self) -> (f32, f32, f32) {
        match self {
            Scry => (0.425, 0.273, 0.455),
            Beast => (0.497, 0.248, 0.545),
            Warrior => (0.476, 0.512, 0.565),
            Eye => (0.524, 0.539, 0.450),
            Life => (0.500, 0.572, 0.345),
            Cage => (0.505, 0.573, 0.370),
            Bolt => (0.458, 0.493, 0.535),
            Grave => (0.491, 0.518, 0.470),
        }
    }

    // Frame of the print. Local negative Z points towards the reader's far edge.
    fn frame(self) -> Mat3 {
        let [a, b, c] = self.corners();
        let normal = (a + b + c).normalize();
        let sign = if matches!(self, Scry | Beast) {
            -1.
        } else {
            1.
        };
        let up = (a - (b + c) * 0.5).normalize() * sign;
        Mat3::from_cols(up.cross(normal), normal, -up)
    }

    pub(super) fn seated(self) -> Quat {
        Quat::from_mat3(&self.frame().transpose()).normalize()
    }

    fn uv(self, p: V) -> Vec2 {
        let local = self.frame().transpose() * p;
        let (x, y, size) = self.print();
        let h = 3.0_f32.sqrt() / 6.;
        let mid = if matches!(self, Scry | Beast) {
            h
        } else {
            2. * h
        };
        // The theoretical sharp octahedron that contains the rounded one.
        let edge = (CORE + BEVEL * 3.0_f32.sqrt()) * SQRT_2;
        let uv = (local.xz() / edge + Vec2::new(0.5 - x, mid - y)) / size;
        // Eight units per cell so the triangle can extend beyond the glyph.
        uv + Vec2::new(f32::from(self as u8) * 8. + 4., 0.5)
    }
}

const CORE: f32 = 1. - BEVEL;
const STEPS: usize = 10;
const BARE: Vec2 = Vec2::new(4., -2.);

#[derive(Default)]
struct Skin {
    positions: Vec<Vec3>,
    normals: Vec<Vec3>,
    uv: Vec<Vec2>,
    triangles: Vec<u32>,
}

impl Skin {
    fn point(&mut self, core: V, normal: V, face: Option<Face>) -> u32 {
        let p = core * CORE + normal * BEVEL;
        let i = self.positions.len() as u32;
        self.positions.push(p);
        self.normals.push(normal);
        self.uv.push(face.map_or(BARE, |f| f.uv(p)));
        i
    }

    fn triangle(&mut self, mut indices: [u32; 3]) {
        let [a, b, c] = indices.map(|i| self.positions[i as usize]);
        if (b - a).cross(c - a).dot(a) < 0. {
            indices.swap(1, 2);
        }
        self.triangles.extend(indices);
    }

    fn patch(&mut self, cols: usize, sample: impl Fn(f32, f32) -> (V, V)) {
        let stride = (cols + 1) as u32;
        for i in 0..=STEPS {
            for j in 0..=cols {
                let (p, n) = sample(i as f32 * (2. / STEPS as f32) - 1., j as f32 / cols as f32);
                let a = self.point(p, n.normalize(), None);
                if i > 0 && j > 0 {
                    self.triangle([a - stride - 1, a - stride, a]);
                    self.triangle([a - stride - 1, a, a - 1]);
                }
            }
        }
    }
}

fn build() -> Skin {
    let mut skin = Skin::default();
    for face in Face::ALL {
        let normal = face.frame().y_axis;
        let corners = face.corners().map(|p| skin.point(p, normal, Some(face)));
        skin.triangle(corners);
    }
    for [x, y, z] in [[V::X, V::Y, V::Z], [V::Y, V::Z, V::X], [V::Z, V::X, V::Y]] {
        for a in [x, -x] {
            skin.patch(STEPS, |s, t| (a, a + y * s + z * (2. * t - 1.)));
            for b in [y, -y] {
                skin.patch(1, |s, t| (a.lerp(b, t), a + b + z * s));
            }
        }
    }
    skin
}

pub(super) fn die() -> Mesh {
    let skin = build();
    // The first three vertices of every plane are unique. Barycentric
    // coordinates let the clear coat turn gently just before the fillet.
    let mut edges = vec![Vec2::NEG_ONE; skin.positions.len()];
    for face in edges[..Face::ALL.len() * 3].as_chunks_mut::<3>().0 {
        *face = [Vec2::X, Vec2::Y, Vec2::ZERO];
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, skin.positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, skin.normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, skin.uv)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_1, edges)
    .with_inserted_indices(Indices::U32(skin.triangles))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn photographs_fix_both_the_neighbors_and_the_reading_direction() {
        let neighbors = [
            [Grave, Beast, Cage],
            [Scry, Warrior, Life],
            [Beast, Eye, Grave],
            [Warrior, Life, Bolt],
            [Eye, Beast, Cage],
            [Scry, Bolt, Life],
            [Cage, Grave, Eye],
            [Bolt, Scry, Warrior],
        ];
        for (face, [left, right, across]) in Face::ALL.into_iter().zip(neighbors) {
            let frame = face.frame();
            let [tip, b, c] = face.corners();
            let (l, r) = if frame.x_axis.dot(b) < 0. {
                (b, c)
            } else {
                (c, b)
            };
            for (other, shared) in [(left, [tip, l]), (right, [tip, r]), (across, [b, c])] {
                assert!(
                    shared.iter().all(|v| other.corners().contains(v)),
                    "{face:?} {other:?}"
                );
            }
            assert!((face.seated() * frame.y_axis).abs_diff_eq(V::Y, 1e-5));
            assert!((face.seated() * frame.x_axis).abs_diff_eq(V::X, 1e-5));
            assert_eq!(frame.z_axis.dot(tip) > 0., matches!(face, Scry | Beast));
            for p in [tip, b, c] {
                assert_eq!((face.uv(p).x / 8.).floor() as u8, face as u8);
            }
        }
    }

    #[test]
    fn shell_is_closed_wound_outward_and_resting_on_the_felt() {
        use std::collections::BTreeMap;
        let m = build();
        let mut edges = BTreeMap::new();
        for tri in m.triangles.as_chunks::<3>().0 {
            let [a, b, c] = tri.map(|i| m.positions[i as usize]);
            assert!((b - a).cross(c - a).dot(a) > 0.);
            let [first, second, third] =
                [a, b, c].map(|p| (p * 10000.).round().as_ivec3().to_array());
            for (i, j) in [(first, second), (second, third), (third, first)] {
                *edges.entry((i.min(j), i.max(j))).or_insert(0) += 1;
            }
        }
        assert!(edges.values().all(|&count| count == 2));
        for face in Face::ALL {
            let pose = super::super::motion::sample(0, 0, face.seated(), 2.);
            let min = m
                .positions
                .iter()
                .map(|&p| (pose.rotation * p).y + pose.position.y)
                .fold(f32::INFINITY, f32::min);
            assert!(min.abs() < 1e-5);
        }
    }
}

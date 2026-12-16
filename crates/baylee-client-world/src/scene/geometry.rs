//! Opaque scenery is grouped into local meshes with painted vertex colours.
//! One draw per patch keeps all the individual petals out of the ECS.

use std::f32::consts::TAU;

use bevy::asset::RenderAssetUsages;
use bevy::mesh::PrimitiveTopology;
use bevy::prelude::*;

pub(super) fn rgb(colour: u32) -> [f32; 4] {
    let [_, r, g, b] = colour.to_be_bytes();
    LinearRgba::from(Color::srgb_u8(r, g, b)).to_f32_array()
}

#[derive(Default)]
pub(super) struct Patch {
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    colors: Vec<[f32; 4]>,
}

impl Patch {
    /// Our bundled Blender export. Positions, normals and linear colour are
    /// already split at every sharp edge. Never accept meshes over the wire.
    pub fn from_blender(bytes: &[u8]) -> Option<Self> {
        let mut patch = Self::default();
        if bytes.is_empty() || !bytes.len().is_multiple_of(3 * 9 * 4) {
            return None;
        }
        let mut triples = bytes.as_chunks::<12>().0.iter().map(|p| {
            std::array::from_fn::<_, 3, _>(|i| {
                let j = 4 * i;
                f32::from_le_bytes([p[j], p[j + 1], p[j + 2], p[j + 3]])
            })
        });
        while let (Some(position), Some(normal), Some([r, g, b])) =
            (triples.next(), triples.next(), triples.next())
        {
            patch.positions.push(position);
            patch.normals.push(normal);
            patch.colors.push([r, g, b, 1.0]);
        }
        Some(patch)
    }

    pub fn mesh(self) -> Mesh {
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colors)
    }

    /// Project the shared paving material along the dominant face of each
    /// wall. Adjacent buildings and the wilds use the same world grain.
    pub fn dressed(self, pose: Transform) -> Mesh {
        let uv: Vec<_> = self
            .positions
            .iter()
            .zip(&self.normals)
            .map(|(&point, &normal)| {
                let p = pose.transform_point(Vec3::from(point));
                let n = (pose.rotation * Vec3::from(normal)).abs();
                let face = if n.y > n.x.max(n.z) {
                    p.xz()
                } else if n.x > n.z {
                    p.zy()
                } else {
                    p.xy()
                };
                (face * Vec2::new(0.237, 0.368)).to_array()
            })
            .collect();
        self.mesh()
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv)
    }

    pub fn paved(self, at: Vec3) -> Mesh {
        let uv: Vec<_> = self
            .positions
            .iter()
            .map(|&[x, _, z]| {
                let p = Vec2::new(x + at.x, z + at.z);
                let wave = (p * 0.79).sin() * 1.6;
                (p * Vec2::new(0.267, 0.255) + (p.yx() * 1.23 + wave).sin() * 0.004).to_array()
            })
            .collect();
        self.mesh()
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv)
    }

    pub fn tri(&mut self, a: Vec3, b: Vec3, c: Vec3, paint: u32) {
        self.tri_coloured(a, b, c, [rgb(paint); 3]);
    }

    pub fn tri_coloured(&mut self, a: Vec3, b: Vec3, c: Vec3, paint: [[f32; 4]; 3]) {
        let normal = (b - a).cross(c - a).normalize_or_zero();
        if normal == Vec3::ZERO {
            return;
        }
        self.tri_smooth([a, b, c], [normal; 3], paint);
    }

    pub fn tri_smooth(&mut self, positions: [Vec3; 3], normals: [Vec3; 3], paint: [[f32; 4]; 3]) {
        self.positions.extend(positions.map(|v| v.to_array()));
        self.normals.extend(normals.map(|v| v.to_array()));
        self.colors.extend(paint);
    }

    pub fn quad(&mut self, a: Vec3, b: Vec3, c: Vec3, d: Vec3, paint: u32) {
        self.tri(a, b, c, paint);
        self.tri(c, d, a, paint);
    }

    pub fn floor(&mut self, p: Vec3, size: Vec2, paint: u32) {
        let x = Vec3::X * (size.x * 0.5);
        let z = Vec3::Z * (size.y * 0.5);
        self.quad(p - x - z, p - x + z, p + x + z, p + x - z, paint);
    }

    pub fn block(&mut self, centre: Vec3, size: Vec3, paint: u32) {
        let hx = Vec3::X * (size.x * 0.5);
        let hy = Vec3::Y * (size.y * 0.5);
        let hz = Vec3::Z * (size.z * 0.5);
        for (normal, side, up) in [(hx, hy, hz), (hy, hz, hx), (hz, hx, hy)] {
            for sign in [1.0, -1.0] {
                let c = centre + normal * sign;
                let b = side * sign;
                self.quad(c - b - up, c + b - up, c + b + up, c - b + up, paint);
            }
        }
    }

    pub fn column(&mut self, p: Vec3, h: f32, radius: f32, n: u32, paint: u32) {
        self.stem(p, p + Vec3::Y * h, radius, radius, n, paint);
    }

    /// A tapered polygonal beam between arbitrary endpoints.
    pub fn stem(&mut self, a: Vec3, b: Vec3, r0: f32, r1: f32, sides: u32, paint: u32) {
        let normal = (b - a).normalize();
        let tangent = normal.any_orthonormal_vector();
        let bitangent = normal.cross(tangent);
        let spoke = |i: u32| {
            let (s, c) = (TAU * i as f32 / sides as f32).sin_cos();
            tangent * c + bitangent * s
        };
        for i in 0..sides {
            let x = spoke(i);
            let y = spoke((i + 1) % sides);
            self.quad(a + r0 * x, a + r0 * y, b + r1 * y, b + r1 * x, paint);
            self.tri(a, a + r0 * y, a + r0 * x, paint);
            self.tri(b, b + r1 * x, b + r1 * y, paint);
        }
    }

    pub fn band(&mut self, p: Vec3, inner: f32, outer: f32, n: u32, paint: u32) {
        for i in 0..n {
            let a = radial(i, n);
            let b = radial((i + 1) % n, n);
            self.quad(
                p + a * inner,
                p + a * outer,
                p + b * outer,
                p + b * inner,
                paint,
            );
        }
    }

    /// Offset hexagonal latitudes with triangular facets. Fifty or more
    /// blossoms often share a single patch, so the poles share no extra ring.
    pub fn bud(&mut self, p: Vec3, r: Vec3, paint: u32) {
        let apex = p + Vec3::Y * r.y;
        let base = p - Vec3::Y * r.y;
        let top = |i: u32| p + r * (radial(i * 2, 12) * 0.88 + Vec3::Y * 0.45);
        let bottom = |i: u32| p + r * (radial(i * 2 + 1, 12) * 0.92 - Vec3::Y * 0.36);
        for i in 0..6 {
            let next = (i + 1) % 6;
            self.tri(apex, top(i), top(next), paint);
            self.tri(base, bottom(next), bottom(i), paint);
            self.tri(top(i), bottom(i), top(next), paint);
            self.tri(bottom(i), bottom(next), top(next), paint);
        }
    }
}

pub(super) fn radial(index: u32, total: u32) -> Vec3 {
    let (sin, cos) = (TAU * index as f32 / total as f32).sin_cos();
    Vec3::new(sin, 0.0, cos)
}

/// A fixed distribution for decorative detail. No gameplay uses these values.
pub(super) struct Scatter(pub u32);

impl Scatter {
    pub fn unit(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (self.0 >> 8) as f32 / 16_777_216.0
    }

    pub fn range(&mut self, a: f32, b: f32) -> f32 {
        self.unit().mul_add(b - a, a)
    }

    pub fn pick<T: Copy>(&mut self, choices: &[T]) -> T {
        choices[(self.unit() * choices.len() as f32) as usize]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn faces_point_out_of_each_closed_solid() {
        let mut patch = Patch::default();
        patch.block(Vec3::ZERO, Vec3::ONE, 0xff_ff_ff);
        patch.stem(-Vec3::Y, Vec3::Y, 1.0, 0.7, 7, 0xff_ff_ff);
        patch.bud(Vec3::ZERO, Vec3::new(1.0, 1.2, 1.5), 0xff_ff_ff);
        for (p, n) in patch.positions.iter().zip(patch.normals) {
            assert!(Vec3::from_array(*p).dot(Vec3::from_array(n)) > 0.0);
        }
    }

    #[test]
    fn paving_and_inlay_are_visible_from_above() {
        let mut patch = Patch::default();
        patch.floor(Vec3::ZERO, Vec2::ONE, 0xff_ff_ff);
        patch.band(Vec3::ZERO, 0.0, 3.0, 32, 0xff_ff_ff);
        assert!(patch.normals.iter().all(|n| n[1] > 0.99));
    }
}

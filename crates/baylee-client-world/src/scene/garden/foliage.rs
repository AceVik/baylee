//! Indexed strips carry the painted leaf masks. Vertex alpha is displacement
//! in metres until the vertex pass restores it to one. Rings, stems and their
//! attached leaves agree at each joint, including the completely fixed roots.

use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};

use super::{Scatter, atlas::Print, rgb};

pub(super) const GOLDEN_ANGLE: f32 = 2.399_963_1;

pub(super) fn heading(angle: f32) -> Vec3 {
    let (x, z) = angle.sin_cos();
    Vec3::new(x, 0.0, z)
}

pub(super) fn pigment(hex: u32) -> Vec3 {
    Vec4::from_array(rgb(hex)).truncate()
}

#[derive(Default)]
pub(in crate::scene) struct Planting {
    pub(super) root_height: f32,
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    colors: Vec<[f32; 4]>,
    uv: Vec<[f32; 2]>,
    indices: Vec<u32>,
    distant: Vec<u32>,
}

impl Planting {
    /// Omit small companion plants at distance, keeping the main tuft,
    /// bush or trunk and its shadow as the silhouette of the clump.
    pub(in crate::scene) fn nearby(&mut self, add: impl FnOnce(&mut Self)) {
        let count = self.distant.len();
        add(self);
        self.distant.truncate(count);
    }

    /// Common envelope along the bole, independent of terrain elevation.
    pub(super) fn flex(&self, height: f32) -> f32 {
        (height - self.root_height - 0.5).clamp(0.0, 9.0) * 0.014
    }

    pub(super) fn mesh(self) -> Mesh {
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colors)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, self.uv)
        .with_inserted_indices(Indices::U32(self.indices))
    }

    /// Keep the trunk, roots and the leading leaf of every spray. Retain
    /// the original endpoints so the same wind shader bends both meshes.
    /// Compact only the referenced vertices before uploading the proxy.
    pub(super) fn proxy(&self, origin: Vec3) -> Option<(Mesh, Rect)> {
        if self.indices.len() < 1_500
            || self.distant.is_empty()
            || self.distant.len() == self.indices.len()
        {
            return None;
        }
        let mut min = Vec2::splat(f32::MAX);
        let mut max = Vec2::splat(f32::MIN);
        let mut remap = vec![u32::MAX; self.positions.len()];
        let mut proxy = Self::default();
        proxy.indices.reserve(self.distant.len());
        for &index in &self.distant {
            let i = index as usize;
            if remap[i] == u32::MAX {
                let p = self.positions[i];
                let horizontal = Vec2::new(p[0], p[2]) + origin.xz();
                min = min.min(horizontal);
                max = max.max(horizontal);
                remap[i] = proxy.positions.len() as u32;
                proxy.positions.push(p);
                proxy.normals.push(self.normals[i]);
                proxy.colors.push(self.colors[i]);
                proxy.uv.push(self.uv[i]);
            }
            proxy.indices.push(remap[i]);
        }
        Some((proxy.mesh(), Rect { min, max }))
    }

    pub(super) fn vertex(&mut self, p: Vec3, n: Vec3, tint: Vec3, bend: f32, uv: [f32; 2]) -> u32 {
        let index = self.positions.len() as u32;
        self.positions.push(p.to_array());
        self.normals.push(n.to_array());
        self.colors.push(tint.extend(bend).to_array());
        self.uv.push(uv);
        index
    }

    pub(super) fn quad(&mut self, a: u32, b: u32, c: u32, d: u32) {
        self.indices.extend([a, b, c, c, d, a]);
        self.distant.extend([a, b, c, c, d, a]);
    }

    pub(super) fn triangle(&mut self, a: u32, b: u32, c: u32) {
        self.indices.extend([a, b, c]);
        self.distant.extend([a, b, c]);
    }

    pub(in crate::scene) fn stem(
        &mut self,
        start: Vec3,
        end: Vec3,
        radius: f32,
        tint: Vec3,
        bends: [f32; 2],
    ) {
        let axis = (end - start).normalize();
        let right = axis.any_orthonormal_vector();
        let across = axis.cross(right);
        let uv = Print::Solid.uv(0.5, 0.5);
        let start_index = self.positions.len() as u32;
        for i in 0..3 {
            let v = super::radial(i, 3);
            let dir = right * v.z + across * v.x;
            let a = self.vertex(start + dir * radius, dir, tint * 0.51, bends[0], uv);
            self.vertex(end + dir * (radius * 0.73), dir, tint, bends[1], uv);
            let b = start_index + (i + 1) % 3 * 2;
            self.quad(a, b, b + 1, a + 1);
        }
    }

    /// The vein rises at the middle station, then dips at the tip. Interpolate
    /// bend so that a tuft planted on a moving twig inherits its motion.
    pub(in crate::scene) fn leaf(
        &mut self,
        print: Print,
        root: Vec3,
        span: Vec3,
        width: f32,
        colors: [Vec3; 3],
        bends: [f32; 2],
    ) {
        let across = Vec3::Y.cross(span).normalize_or(Vec3::X);
        let above = span.cross(across).normalize_or(Vec3::Y);
        let along = span.normalize();
        let left = self.positions.len() as u32;
        for (i, tint) in colors.into_iter().enumerate() {
            let t = i as f32 * 0.5;
            let bend = bends[0].lerp(bends[1], t);
            let p = root + span * t + above * if i == 1 { width * 0.28 } else { 0.0 };
            for side in [-1., 1.] {
                let v = p + across * (width * side);
                let n = (above + along * (0.46 * t - 0.23) + across * side * 0.39).normalize();
                self.vertex(v, n, tint, bend, print.uv(0.5 + 0.5 * side, t));
            }
        }
        for a in [left, left + 2] {
            self.indices.extend([a, a + 2, a + 3, a + 3, a + 1, a]);
        }
        self.distant
            .extend([left, left + 4, left + 5, left + 5, left + 1, left]);
    }
}

/// Each bough has three curved sprays. The two shorter ones break the
/// silhouette and leave ragged gaps of light between adjacent branches.
pub(in crate::scene) fn spray(
    plants: &mut Planting,
    print: Print,
    base: Vec3,
    span: Vec3,
    width: f32,
    [shadow, body, light]: [Vec3; 3],
    rng: &mut Scatter,
) {
    let across = Vec3::Y.cross(span).normalize_or(Vec3::X);
    let above = span.cross(across).normalize_or(Vec3::Y);
    let flex = plants.flex(base.y);
    let flutter = 0.041 + 0.058 * span.length();
    let twig = matches!(print, Print::Oak | Print::Birch | Print::Copper);
    let base_tint = if twig {
        shadow.lerp(body, 0.62)
    } else {
        shadow
    };
    let width = width * if twig { 0.82 } else { 1. };
    let sun = if twig { 1.24 } else { 1.47 };
    plants.leaf(
        print,
        base,
        span,
        width * 0.82,
        [base_tint, body * 1.24, light * sun],
        [flex, flex + flutter],
    );
    let leading = plants.distant.len();
    for sign in [-1., 1.] {
        let t = rng.range(0.13, 0.46);
        let start = base + t * span + above * (t * width * 0.82 * 0.56);
        let reach = width * rng.range(0.8, 1.33);
        let tip = span * rng.range(0.39, 0.68) + across * (sign * reach)
            - Vec3::Y * width * rng.range(0.12, 0.65);
        plants.leaf(
            print,
            start,
            tip,
            width * 0.58,
            [base_tint, body * 1.18, light * rng.range(0.88, 1.47)],
            [flex + flutter * t, flex + flutter],
        );
    }
    plants.distant.truncate(leading);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_distant_crown_is_compact_and_retains_vertex_bindings() {
        let mut fir = Planting::default();
        super::super::trees::pine(&mut fir, Vec3::ZERO, 1., &mut Scatter(17));
        let (proxy, bounds) = fir.proxy(Vec3::X * 25.).unwrap();
        assert!(bounds.contains(Vec2::new(25., 0.)));
        assert!(proxy.count_vertices() < fir.positions.len());
        let indices = proxy.indices().unwrap();
        assert!(indices.len() * 2 < fir.indices.len());
        assert!(indices.iter().all(|i| i < proxy.count_vertices()));
        for attribute in [
            Mesh::ATTRIBUTE_COLOR,
            Mesh::ATTRIBUTE_NORMAL,
            Mesh::ATTRIBUTE_UV_0,
        ] {
            assert_eq!(
                proxy.attribute(attribute).unwrap().len(),
                proxy.count_vertices()
            );
        }
    }
}

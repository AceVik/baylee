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
}

impl Planting {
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
    }

    pub(super) fn triangle(&mut self, a: u32, b: u32, c: u32) {
        self.indices.extend([a, b, c]);
    }

    pub(super) fn stem(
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
    pub(super) fn leaf(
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
            self.quad(a, a + 2, a + 3, a + 1);
        }
    }
}

/// Each bough has three curved sprays. The two shorter ones break the
/// silhouette and leave ragged gaps of light between adjacent branches.
pub(super) fn spray(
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
    plants.leaf(
        print,
        base,
        span,
        width * 0.82,
        [shadow, body * 1.2, light * 1.47],
        [flex, flex + flutter],
    );
    for sign in [-1., 1.] {
        let t = rng.range(0.12, 0.39);
        let start = base + t * span + above * (t * width * 0.82 * 0.56);
        let reach = width * rng.range(0.8, 1.33);
        let tip = span * rng.range(0.39, 0.68) + across * (sign * reach)
            - Vec3::Y * width * rng.range(0.12, 0.65);
        plants.leaf(
            print,
            start,
            tip,
            width * 0.58,
            [shadow, body * 1.1, light * rng.range(0.88, 1.36)],
            [flex + flutter * t, flex + flutter],
        );
    }
}

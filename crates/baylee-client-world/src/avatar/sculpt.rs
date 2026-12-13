//! One indexed, painted mesh per moving part. Proportions are authored in centimetres
//! about the joint, then converted to the world's metres at the mesh boundary.
//! The seam of each ring shares indices so the fabric shades continuously.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;

use super::palette::Paint;

#[derive(Default)]
pub(super) struct Sculpt {
    positions: Vec<[f32; 3]>,
    colors: Vec<[f32; 4]>,
    triangles: Vec<u32>,
}

impl Sculpt {
    pub fn mesh(self) -> Mesh {
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        )
        .with_inserted_indices(Indices::U32(self.triangles))
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colors)
        // Angle weighting discards corners below a size threshold. The
        // small iris and filigree meshes would end up with zero normals.
        .with_computed_area_weighted_normals()
    }

    fn vertex(&mut self, p: Vec3, color: Paint) -> u32 {
        let index = self.positions.len() as u32;
        self.positions.push((p * 0.01).to_array());
        self.colors.push(color.linear());
        index
    }

    /// Stitch two rails into one curved strip, with a sharp edge on either side.
    pub fn panel(&mut self, steps: u8, color: Paint, sample: impl Fn(f32) -> [Vec3; 2]) {
        for i in 0..=steps {
            let [a, b] = sample(f32::from(i) / f32::from(steps));
            let left = self.vertex(a, color);
            let right = self.vertex(b, color);
            if i != 0 {
                self.triangles
                    .extend([left - 2, left, right, left - 2, right, right - 2]);
            }
        }
    }

    /// The side at angle zero faces forward. A strip goes up from the first
    /// ring to the last. Ends are closed with fans centred at the two poles.
    pub fn rings(
        &mut self,
        sides: u8,
        rows: usize,
        bottom: Vec3,
        top: Vec3,
        color: Paint,
        sample: impl Fn(usize, f32) -> Vec3,
    ) {
        debug_assert!(sides >= 3 && rows >= 2);
        let width = u32::from(sides);
        let start = self.vertex(bottom, color.tone(0.75));
        let end = self.vertex(top, color);
        let mut row = start + 2;
        for i in 0..rows {
            let paint = color.tone(if i == 0 { 0.84 } else { 1.0 });
            for j in 0..sides {
                let angle = f32::from(j) * TAU / f32::from(sides);
                let a = self.vertex(sample(i, angle), paint);
                let b = row + (u32::from(j) + 1) % width;
                if i == 0 {
                    self.triangles.extend([start, b, a]);
                } else {
                    self.triangles
                        .extend([a - width, b - width, b, a - width, b, a]);
                }
                if i + 1 == rows {
                    self.triangles.extend([end, a, b]);
                }
            }
            row += width;
        }
    }

    /// Stacked elliptical cross sections. Each row is height, half-width,
    /// half-depth and forward offset, ordered from bottom to top.
    pub fn profile(&mut self, color: Paint, rows: &[[f32; 4]]) {
        let center = |[y, _, _, z]: [f32; 4]| vec3(0., y, z);
        self.rings(
            16,
            rows.len(),
            center(rows[0]),
            center(rows[rows.len() - 1]),
            color,
            |i, a| {
                let [y, w, d, z] = rows[i];
                vec3(w * a.sin(), y, z + d * a.cos())
            },
        );
    }

    pub fn oval(&mut self, color: Paint, at: Vec3, size: Vec3, rotation: Quat) {
        let (sides, latitudes) = if size.max_element() < 2.5 {
            (8, 4_u8)
        } else {
            (12, 6)
        };
        let pole = rotation * Vec3::Y * size.y;
        let step = PI / f32::from(latitudes + 1);
        self.rings(
            sides,
            latitudes.into(),
            at - pole,
            at + pole,
            color,
            |i, a| {
                // At most six latitudes per oval.
                let (y, r) = (step * f32::from(i as u8 + 1) - FRAC_PI_2).sin_cos();
                at + rotation * (vec3(r * a.sin(), y, r * a.cos()) * size)
            },
        );
    }

    pub fn bead(&mut self, color: Paint, at: Vec3, size: Vec3) {
        self.oval(color, at, size, Quat::IDENTITY);
    }

    /// Sweep a tapered lock or cord along a polyline. Transporting the lateral
    /// axis between samples keeps curls from twisting through themselves.
    pub fn sweep(&mut self, color: Paint, depth: f32, points: &[(Vec3, f32)]) {
        let last = points.len() - 1;
        let mut across = Vec3::X;
        let frames: Vec<_> = (0..=last)
            .map(|i| {
                let tangent =
                    (points[(i + 1).min(last)].0 - points[i.saturating_sub(1)].0).normalize();
                let facing = across
                    .cross(tangent)
                    .try_normalize()
                    .unwrap_or_else(|| tangent.any_orthonormal_vector());
                across = tangent.cross(facing);
                (across, facing * depth)
            })
            .collect();
        self.rings(
            8,
            points.len(),
            points[0].0,
            points[last].0,
            color,
            |i, a| {
                let (p, r) = points[i];
                let (u, v) = frames[i];
                p + (u * a.sin() + v * a.cos()) * r
            },
        );
    }

    pub fn cord(&mut self, color: Paint, r: f32, a: Vec3, b: Vec3) {
        self.sweep(color, 1., &[(a, r), (b, r)]);
    }
}

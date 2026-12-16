//! One indexed, painted mesh per moving part. Proportions are authored in centimetres
//! about the joint, then converted to the world's metres at the mesh boundary.
//! The seam of each ring shares indices so the fabric shades continuously.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology, VertexAttributeValues::Float32x3};
use bevy::prelude::*;

use super::palette::Paint;

#[derive(Default)]
pub(super) struct Sculpt {
    positions: Vec<[f32; 3]>,
    colors: Vec<[f32; 4]>,
    triangles: Vec<u32>,
    surfaces: Vec<Surface>,
    locks: Vec<Surface>,
    coat_vertices: usize,
    skin_vertices: usize,
}

/// Ranges of broad, continuous quad grids, excluding their end caps.
/// Keep the topology until the waist has been fitted to the final body.
struct Surface {
    start: usize,
    sides: usize,
    rows: usize,
}

impl Surface {
    /// Shade a complete ring from its circumferential and longitudinal
    /// tangents. The diagonal of the triangulated quad and the much larger
    /// hidden end cap must not tilt the cuff or produce a sawtooth highlight.
    fn smooth(&self, points: &[[f32; 3]], normals: &mut [[f32; 3]]) {
        let Self { start, sides, rows } = *self;
        let point = |index: usize| Vec3::from_array(points[index]);
        for row in 0..rows {
            let first = start + sides * row;
            for col in 0..sides {
                let index = first + col;
                let left = first + (col + sides - 1) % sides;
                let right = first + (col + 1) % sides;
                let around = point(right) - point(left);
                let current = point(index);
                let mut along = Vec3::ZERO;
                if row > 0 {
                    along += (current - point(index - sides)).normalize_or_zero();
                }
                if row + 1 < rows {
                    along += (point(index + sides) - current).normalize_or_zero();
                }
                if let Some(normal) = around.cross(along).try_normalize() {
                    normals[index] = normal.to_array();
                }
            }
        }
    }
}

impl Sculpt {
    /// Alter the cut before computing normals. A hat can share its mesh
    /// with the face without changing any of the vertices underneath.
    pub fn shape_layer(&mut self, add: impl FnOnce(&mut Self), cut: impl Fn(Vec3) -> Vec3) {
        let start = self.positions.len();
        add(self);
        self.reshape_from(start, cut);
    }

    pub fn reshape(&mut self, cut: impl Fn(Vec3) -> Vec3) {
        self.reshape_from(0, cut);
    }

    fn reshape_from(&mut self, start: usize, cut: impl Fn(Vec3) -> Vec3) {
        for point in &mut self.positions[start..] {
            *point = cut(Vec3::from(*point)).to_array();
        }
    }

    /// Blend from the hem's width at the belt to the rib cage higher up.
    /// Fitting the complete jacket also fits the straps and buckles to it.
    pub fn fit_waist(&mut self, build: super::motion::Build) {
        let change = build.hips / build.torso.x - 1.;
        let depth = build.waist - 1.;
        if change.abs() < f32::EPSILON && depth.abs() < f32::EPSILON {
            return;
        }
        for [x, y, z] in &mut self.positions {
            let t = ((0.29 - *y) / 0.18).clamp(0., 1.);
            let blend = t * t * (3. - 2. * t);
            *x *= 1. + change * blend;
            *z *= 1. + depth * blend;
        }
    }

    pub fn mesh(self) -> Mesh {
        let grain = self
            .positions
            .iter()
            .map(|&[x, y, z]| [3.8 * x + 1.9 * z, 3.8 * y - 1.32 * z + 0.33 * x])
            .collect::<Vec<_>>();
        self.finish(grain)
    }

    /// Mark the skull before attaching lids, ear jewellery or other fittings.
    pub fn coat(&mut self) {
        self.coat_vertices = self.positions.len();
    }

    /// Only the anatomical surface gets pores. Details attached later
    /// (lids, lips, jewellery and brows) keep their authored colour.
    pub fn skin(&mut self) {
        self.skin_vertices = self.positions.len();
    }

    /// Project in head space before posing. A cylindrical projection
    /// keeps the temples from stretching when the player turns the face.
    /// Zero is reserved for untextured vertices in the NPC editor.
    pub fn complexion(&self) -> impl Iterator<Item = [f32; 2]> + '_ {
        self.positions
            .iter()
            .enumerate()
            .map(|(index, &[x, y, z])| {
                if index >= self.skin_vertices {
                    return [0.; 2];
                }
                let u = 0.5 + 0.5 * x.atan2(0.19 + z.max(0.));
                [u.clamp(0.04, 0.96), (0.54 - y * 1.78).clamp(0.04, 0.96)]
            })
    }

    /// Roots and tips share poles. Mirror a band around the lock so its
    /// seam keeps the original shared normals. Skin and fibres occupy
    /// separate halves of one atlas and share a single draw per joint.
    pub fn portrait_mesh(mut self) -> Mesh {
        let mut uv = vec![[0.75, 0.]; self.positions.len()];
        for (tex, [u, v]) in uv[..self.skin_vertices].iter_mut().zip(self.complexion()) {
            *tex = [0.5 * u, v];
        }
        for colour in &mut self.colors[..self.skin_vertices] {
            for value in &mut colour[..3] {
                *value *= super::grain::SKIN_SCALE;
            }
        }
        // Sweep short fibres out from the bridge and down over both cheeks.
        // Continuous projected coordinates avoid seams at the temples.
        for (tex, &[x, y, z]) in uv[..self.coat_vertices].iter_mut().zip(&self.positions) {
            let sweep = x * (1. + 0.24 * (y * 17.).sin() + 0.32 * z);
            *tex = [0.75 + (sweep * 3.4).tanh() * 0.24, 0.59 - y * 1.48];
        }
        for &Surface { start, sides, rows } in &self.locks {
            uv[start - 2] = [0.75, 0.2];
            uv[start - 1] = [0.75, 0.98];
            for row in 0..rows {
                let t = row as f32 / (rows - 1).max(1) as f32;
                for col in 0..sides {
                    let u = (2. * col as f32 / sides as f32 - 1.).abs();
                    uv[start + row * sides + col] = [0.51 + 0.48 * u, 0.2 + 0.78 * t];
                }
            }
        }
        self.finish(uv)
    }

    fn finish(self, grain: Vec<[f32; 2]>) -> Mesh {
        let mut mesh = Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        )
        .with_inserted_indices(Indices::U32(self.triangles))
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, grain)
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colors)
        // Angle weighting discards corners below a size threshold. The
        // small iris and filigree meshes would end up with zero normals.
        .with_computed_area_weighted_normals();
        if !self.surfaces.is_empty() {
            let Some(Float32x3(mut normals)) = mesh.remove_attribute(Mesh::ATTRIBUTE_NORMAL) else {
                unreachable!("the triangle mesh just received normals");
            };
            let Some(Float32x3(points)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION) else {
                unreachable!("the painted mesh contains positions");
            };
            for surface in self.surfaces {
                surface.smooth(points, &mut normals);
            }
            mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
        }
        mesh
    }

    fn vertex(&mut self, p: Vec3, color: Paint) -> u32 {
        let index = self.positions.len() as u32;
        self.positions.push((p * 0.01).to_array());
        self.colors.push(color.linear());
        index
    }

    /// Stitch two rails into one curved strip, with a sharp edge on either side.
    pub fn panel(&mut self, steps: u8, color: Paint, sample: impl Fn(f32) -> [Vec3; 2]) {
        self.painted_panel(steps, |f| sample(f).map(|p| (p, color)));
    }

    pub fn painted_panel(&mut self, steps: u8, sample: impl Fn(f32) -> [(Vec3, Paint); 2]) {
        for i in 0..=steps {
            let [(a, ca), (b, cb)] = sample(f32::from(i) / f32::from(steps));
            let left = self.vertex(a, ca);
            let right = self.vertex(b, cb);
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
        self.painted_rings(sides, rows, bottom, top, color, |i, a| {
            let rim = if i == 0 {
                0.72
            } else if i + 1 == rows {
                1.06
            } else {
                0.95
            };
            (sample(i, a), color.tone(rim + 0.09 * (3. * a + 0.7).cos()))
        });
    }

    /// Colour and position together allow a glaze to follow the carved
    /// surface, e.g. the shadows around a socket or in a fold of velvet.
    pub fn painted_rings(
        &mut self,
        sides: u8,
        rows: usize,
        bottom: Vec3,
        top: Vec3,
        color: Paint,
        sample: impl Fn(usize, f32) -> (Vec3, Paint),
    ) {
        self.shell(sides, rows, Some((bottom, top, color)), sample);
    }

    fn shell(
        &mut self,
        sides: u8,
        rows: usize,
        caps: Option<(Vec3, Vec3, Paint)>,
        sample: impl Fn(usize, f32) -> (Vec3, Paint),
    ) {
        debug_assert!(sides >= 3 && rows >= 2);
        let width = u32::from(sides);
        let caps = caps.map(|(bottom, top, color)| {
            (
                self.vertex(bottom, color.tone(0.75)),
                self.vertex(top, color),
            )
        });
        let mut row = self.positions.len() as u32;
        if sides >= 12 {
            self.surfaces.push(Surface {
                start: row as usize,
                sides: usize::from(sides),
                rows,
            });
        }
        for i in 0..rows {
            for j in 0..sides {
                let angle = f32::from(j) * TAU / f32::from(sides);
                let (point, paint) = sample(i, angle);
                let a = self.vertex(point, paint);
                let b = row + (u32::from(j) + 1) % width;
                if i == 0
                    && let Some((start, _)) = caps
                {
                    self.triangles.extend([start, b, a]);
                } else if i > 0 {
                    self.triangles
                        .extend([a - width, b - width, b, a - width, b, a]);
                }
                if i + 1 == rows
                    && let Some((_, end)) = caps
                {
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
        let broad = rows.iter().any(|&[_, w, d, _]| w.max(d) >= 9.);
        self.rings(
            if broad { 20 } else { 14 },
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

    /// Trim sits on another garment. It needs a curved outer wall but no
    /// discs crossing through the sleeve, glove or boot on the inside.
    pub fn trim(&mut self, color: Paint, rows: &[[f32; 4]]) {
        self.shell(18, rows.len(), None, |i, a| {
            let [y, w, d, z] = rows[i];
            let rim = if i == 0 { 0.72 } else { 1.06 };
            (
                vec3(w * a.sin(), y, z + d * a.cos()),
                color.tone(rim + 0.09 * (3. * a + 0.7).cos()),
            )
        });
    }

    pub fn oval(&mut self, color: Paint, at: Vec3, size: Vec3, rotation: Quat) {
        // Tiny studs and highlights take under two pixels at the normal
        // world zoom. Reserve extra silhouette samples for shoulders, folds
        // and boots by giving these details twenty equal-area faces.
        if size.max_element() < 1.65 {
            let pole = rotation * Vec3::Y * size.y;
            self.rings(5, 2, at - pole, at + pole, color, |row, angle| {
                let offset = if row == 0 { 0. } else { -PI / 5. };
                let (lateral, front) = (angle + offset).sin_cos();
                let height = if row == 0 { -1. } else { 1. };
                let unit = vec3(2. * lateral, height, 2. * front) / 5_f32.sqrt();
                at + rotation * (unit * size)
            });
            return;
        }
        let (sides, latitudes) = if size.max_element() < 3.5 {
            (8, 3_u8)
        } else if size.max_element() < 7.5 {
            (10, 5)
        } else {
            (14, 6)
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
        self.strand(color, depth, points, false);
    }

    pub fn lock(&mut self, color: Paint, depth: f32, points: &[(Vec3, f32)]) {
        self.strand(color, depth, points, true);
    }

    fn strand(&mut self, color: Paint, depth: f32, points: &[(Vec3, f32)], hair: bool) {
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
        // A tapered tip ends at a single pole instead of a subpixel ring.
        // Dense braids already have many samples along their length.
        let slim = points.iter().all(|&(_, radius)| radius <= 1.5);
        let sides = match (hair, slim, points.len()) {
            (true, _, 10..) => 8,
            (true, _, _) => 12,
            (false, true, 2) => 4,
            (false, _, 2) => 5,
            (false, true, _) => 6,
            _ => 8,
        };
        let pointed = last > 1 && points[last].1 < 0.46 && points[last - 1].1 > points[last].1 * 2.;
        let start = usize::from(last > 2 && points[0].1 < 0.37 && points[1].1 > points[0].1 * 2.);
        if hair {
            self.locks.push(Surface {
                start: self.positions.len() + 2,
                sides: usize::from(sides),
                rows: points.len() - start - usize::from(pointed),
            });
        }
        self.painted_rings(
            sides,
            points.len() - start - usize::from(pointed),
            points[0].0,
            points[last].0,
            color,
            |i, a| {
                let i = i + start;
                let (centre, radius) = points[i];
                let (u, v) = frames[i];
                let value = if hair {
                    let t = i as f32 / last as f32;
                    let highlight = (t * PI).sin();
                    let lines = (a * 5. + t).cos() + 0.6 * (a * 3.).cos();
                    0.62 + highlight * (0.63 + 0.30 * lines)
                } else {
                    0.79 + 0.27 * (a * 2. + 0.3).cos() + 0.08 * (a * 3.).sin()
                };
                (
                    centre + (u * a.sin() + v * a.cos()) * radius,
                    color.tone(value),
                )
            },
        );
    }

    pub fn cord(&mut self, color: Paint, r: f32, a: Vec3, b: Vec3) {
        self.sweep(color, 1., &[(a, r), (b, r)]);
    }
}

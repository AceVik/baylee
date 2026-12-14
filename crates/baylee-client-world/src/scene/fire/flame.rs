//! A loop of painted fire, sampled once on entry. The outer tongues curl at
//! different rates, stretching as hot gas rises. Every ember has its own age
//! and leaves the basket at a different point in the cycle.

use std::f32::consts::TAU;

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;

use super::super::{Scatter, radial};

#[derive(Default)]
struct Plume {
    positions: Vec<[f32; 3]>,
    colors: Vec<[f32; 4]>,
    triangles: Vec<u16>,
}

impl Plume {
    fn vertex(&mut self, point: Vec3, color: [f32; 4]) {
        self.positions.push(point.to_array());
        self.colors.push(color);
    }

    fn mesh(self) -> Mesh {
        let normals = vec![[0.0_f32, 1.0, 0.0]; self.positions.len()];
        // Emitters are unlit. Keep their normals simple, and share vertices
        // between rings to keep the entire animation small.
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colors)
        .with_inserted_indices(Indices::U16(self.triangles))
    }

    fn tongue(&mut self, phase: f32, index: u32) {
        const SIDES: u16 = 8;
        const ROWS: u16 = 9;
        let core = index == 0;
        let dir = radial(index, 6);
        let seed = index as f32 * 2.4;
        let surge = (phase * 3.0 - seed).sin() * 0.18 + (phase * 7.0 + seed).sin() * 0.09;
        let height = (1.0 + surge) * if core { 0.79 } else { 0.46 + 0.12 * seed.cos() };
        let mut start = self.positions.len() as u16;
        for row in 0..=ROWS {
            let h = f32::from(row) / f32::from(ROWS);
            let rising = phase * 4.0 - h * 5.3 + seed;
            let radius = if core { 0.137 } else { 0.073 }
                * (1.0 - 0.97 * h.powf(1.48))
                * (1.0 + 0.19 * rising.cos());
            let base = if core { Vec3::ZERO } else { dir * 0.127 };
            let curl = Vec3::new(rising.sin(), 0.0, (phase * 5.0 - h * 7.0).cos()) * (0.08 * h);
            let centre = base * (1.0 - h * 0.33) + Vec3::Y * (height * h - 0.025) + curl;
            let heat = (1.0 - h) * if core { 1.0 } else { 0.73 };
            let color = [
                1.5 + 6.7 * heat,
                0.085 + 4.3 * heat.powi(2),
                0.012 + 0.83 * heat.powi(3),
                (if core { 0.96 } else { 0.71 }) * (1.0 - h.powi(3)),
            ];
            for side in 0..SIDES {
                let spoke = radial(u32::from(side), u32::from(SIDES));
                self.vertex(centre + spoke * radius, color);
                if row < ROWS {
                    let a = start + side;
                    let b = start + (side + 1) % SIDES;
                    self.triangles
                        .extend([a, b, b + SIDES, a, b + SIDES, a + SIDES]);
                }
            }
            start += SIDES;
        }
    }

    fn embers(&mut self, cycle: f32) {
        let mut seed = Scatter(0x8029_f22c);
        for i in 0..22 {
            let age = (cycle + (i as f32 + seed.unit()) / 22.0).fract();
            let dir = radial(i, 22);
            let at = dir * (0.13 + age * seed.range(0.06, 0.30))
                + Vec3::Y * (0.08 + age * seed.range(1.1, 1.78))
                + Vec3::X * (0.064 * (age * 7.0 + i as f32).sin());
            let glow = (1.0 - age).sqrt();
            let color = [5.2, 1.45 * glow, 0.06, glow * (age * 9.0).min(1.0)];
            let size = seed.range(0.007, 0.018) * glow;
            let tip = Vec3::Y * (size * 2.0);
            let side = Vec3::X * size;
            let n = self.positions.len() as u16;
            for offset in [-tip, side, tip, -side] {
                self.vertex(at + offset, color);
            }
            self.triangles.extend([n, n + 1, n + 2, n, n + 2, n + 3]);
        }
    }
}

pub(super) fn frame(cycle: f32) -> Mesh {
    let mut plume = Plume::default();
    for index in 0..=6 {
        plume.tongue(TAU * cycle, index);
    }
    plume.embers(cycle);
    plume.mesh()
}

#[cfg(test)]
mod tests {
    use bevy::mesh::VertexAttributeValues::{Float32x3, Float32x4};

    use super::*;

    #[test]
    fn fire_stays_in_the_basket_and_sheds_hot_embers_above_it() {
        for i in 0..super::super::FRAMES {
            let mesh = frame(i as f32 / super::super::FRAMES as f32);
            let Some(Float32x3(positions)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION) else {
                panic!("missing flame geometry")
            };
            let Some(Float32x4(colors)) = mesh.attribute(Mesh::ATTRIBUTE_COLOR) else {
                panic!("missing heat gradient")
            };
            assert!(positions.len() < 750);
            assert!(mesh.indices().unwrap().iter().all(|i| i < positions.len()));
            let mut sparks = 0;
            for (&p, &[red, green, blue, alpha]) in positions.iter().zip(colors) {
                let p = Vec3::from_array(p);
                assert!(p.is_finite() && (-0.05..1.9).contains(&p.y));
                if p.y < 0.08 {
                    assert!(p.xz().length() < 0.27);
                }
                if p.y > 0.95 && alpha > 0.05 {
                    sparks += 1;
                }
                assert!(red > green && blue < 1.0 && (0.0..=1.0).contains(&alpha));
            }
            assert!(sparks > 0);
        }
    }
}

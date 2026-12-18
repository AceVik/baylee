//! Small, original botanical cutouts. Branches are painted once per visit
//! into one texture, including veins, edge highlights and mottling. Both
//! the lit pass and the shadow depth pass sample the same silhouettes.

mod branches;

use std::f32::consts::PI;

use bevy::{
    asset::RenderAssetUsages,
    image::ImageSampler,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};

use super::Scatter;

const CELL: usize = 128;
const COLS: usize = 4;
const ROWS: usize = 3;
const WIDTH: usize = COLS * CELL;
const HEIGHT: usize = ROWS * CELL;
// Half a texel at the coarsest (8 × 8 per cell) mip keeps bilinear
// filtering inside the correct species even on a grazing blade of grass.
const EDGE: f32 = 0.0625;
const SCALE: f32 = 1.0 - 2.0 * EDGE;

#[derive(Clone, Copy)]
pub(in crate::scene) enum Print {
    Solid,
    Oak,
    Copper,
    Pine,
    Fern,
    Grass,
    Ivy,
    Petal,
    Bark,
    Birch,
    Needles,
    Raceme,
}

impl Print {
    pub fn uv(self, u: f32, v: f32) -> [f32; 2] {
        let cell = self as usize;
        [
            ((cell % COLS) as f32 + EDGE + SCALE * u) / COLS as f32,
            ((cell / COLS) as f32 + EDGE + SCALE * v) / ROWS as f32,
        ]
    }
}

struct Brush<'a> {
    pixels: &'a mut [u8],
    origin: usize,
    seed: Scatter,
}

impl Brush<'_> {
    /// Width is the half-width at the belly of the stroke. Negative widths
    /// draw tapering stems that reach all the way to the cut edge.
    fn stroke(&mut self, from: Vec2, to: Vec2, width: f32, curl: f32, value: f32) {
        let gutter = Vec2::splat(CELL as f32 * EDGE);
        let from = from * SCALE + gutter;
        let to = to * SCALE + gutter;
        let (width, curl) = (width * SCALE, curl * SCALE);
        let pad = Vec2::splat(width.abs() * 1.16 + curl.abs() + 1.);
        let lo = (from.min(to) - pad).max(Vec2::ZERO).as_uvec2();
        let hi = (from.max(to) + pad)
            .min(Vec2::splat(CELL as f32))
            .as_uvec2();
        let axis = to - from;
        let length = axis.length();
        let along = axis / length;
        for row in lo.y..hi.y {
            for col in lo.x..hi.x {
                let v = Vec2::new(col as f32 + 0.5, row as f32 + 0.5) - from;
                let t = along.dot(v) / length;
                if !(0.0..1.0).contains(&t) {
                    continue;
                }
                let arch = 4.0 * t * (1.0 - t);
                let d = along.perp_dot(v) - curl * arch;
                let grain = self.seed.range(-0.05, 0.05);
                let radius = if width < 0.0 {
                    -width * (1.0 - t * 0.58)
                } else {
                    let lobes = 1.0 + grain + 0.065 * (t * PI * 11.0).sin();
                    width * arch.sqrt() * (1.22 - t * 0.48) * lobes
                };
                if d.abs() >= radius {
                    continue;
                }
                let cross = d / radius;
                let vein = (1.0 - d.abs() * 1.3).max(0.0);
                let rib = ((t - cross.abs() * 0.21) * 35.0).sin().max(0.0);
                let light = 0.73 + 0.22 * t + 0.12 * cross + 0.19 * vein + 0.09 * rib + grain;
                let tint = value * light;
                let i = self.origin + 4 * (row as usize * WIDTH + col as usize);
                self.pixels[i..i + 4].copy_from_slice(&[
                    (tint * (0.92 + 0.1 * t)) as u8,
                    tint as u8,
                    (tint * (0.97 - 0.16 * t)) as u8,
                    255,
                ]);
            }
        }
    }

    fn frond(&mut self, pairs: usize, breadth: f32, lean: f32) {
        let stem = |t: f32| vec2(64.0 + 4.0 * t * (1.0 - t) * lean, 1.0 + 111.0 * t);
        for i in 0..pairs {
            let t = i as f32 / pairs as f32;
            self.stroke(
                stem(t),
                stem((i + 1) as f32 / pairs as f32),
                -2.6 + t * 1.6,
                0.0,
                164.0,
            );
            for side in [-1.0, 1.0] {
                let start = stem(t + self.seed.range(0., 0.35) / pairs as f32);
                let reach = self.seed.range(37., 52.) * (1.0 - t * t * 0.83);
                let tip = start + vec2(side * reach, self.seed.range(18., 36.) * (1.0 - t * 0.68));
                let bend = side * self.seed.range(-6., 4.);
                let color = self.seed.range(184., 253.);
                self.stroke(start, tip, breadth * (1.04 - t * 0.48), bend, color);
            }
        }
        self.stroke(stem(0.84), vec2(63., 126.), breadth * 0.71, 2., 252.);
    }

    fn paint(&mut self, print: Print) {
        match print {
            Print::Solid => {
                for row in 0..CELL {
                    let i = self.origin + 4 * row * WIDTH;
                    self.pixels[i..i + 4 * CELL].fill(255);
                }
            }
            Print::Oak => self.branch(3, 6.22, 8.),
            Print::Copper => self.branch(4, 5.17, -9.),
            Print::Birch => self.branch(4, 4.95, 4.),
            Print::Pine => self.spruce(6, 2.26),
            Print::Needles => self.spruce(7, 2.05),
            Print::Bark => self.bark(),
            Print::Raceme => self.raceme(),
            Print::Fern => self.frond(12, 4.96, -2.),
            Print::Grass => {
                for blade in -5..=5 {
                    let x = blade as f32 * 5.;
                    let high = self.seed.range(67., 125.) - x.abs();
                    let curl = self.seed.range(-9., 9.) + x * 0.2;
                    self.stroke(
                        vec2(64. + x, 0.),
                        vec2(64. + 2.32 * x, high),
                        -3.49,
                        curl,
                        228.,
                    );
                }
            }
            Print::Ivy => {
                self.stroke(vec2(64., 0.), vec2(64., 125.), 33., 3., 249.);
                for side in [-1., 1.] {
                    self.stroke(
                        vec2(64., 4.),
                        vec2(64. + side * 59., 66.),
                        21.,
                        side * 4.,
                        238.,
                    );
                }
            }
            Print::Petal => self.stroke(vec2(64., 126.), vec2(64., 0.), 56., 4., 250.),
        }
    }
}

pub(super) fn atlas() -> Image {
    // Bleed a neutral tint into clear areas to avoid black rims on small
    // leaves. Stop at eight texels per cell so mips never mix two species.
    let mut pixels = [218, 228, 213, 0].repeat(WIDTH * HEIGHT);
    let mut branches = [false; COLS * ROWS];
    for print in [
        Print::Solid,
        Print::Oak,
        Print::Copper,
        Print::Pine,
        Print::Fern,
        Print::Grass,
        Print::Ivy,
        Print::Petal,
        Print::Bark,
        Print::Birch,
        Print::Needles,
        Print::Raceme,
    ] {
        let cell = print as usize;
        branches[cell] = matches!(
            print,
            Print::Oak
                | Print::Copper
                | Print::Birch
                | Print::Pine
                | Print::Needles
                | Print::Raceme
        );
        Brush {
            pixels: &mut pixels,
            origin: 4 * CELL * (cell % COLS + cell / COLS * WIDTH),
            seed: Scatter(0x54f1_d76b),
        }
        .paint(print);
    }
    let mut image = Image::new(
        Extent3d {
            width: WIDTH as u32,
            height: HEIGHT as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        pixels,
        TextureFormat::Rgba8Unorm,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.sampler = ImageSampler::linear();
    let data = image.data.as_mut().expect("new foliage has pixels");
    data.reserve(data.len() / 3);
    let mut width = WIDTH;
    while width > COLS * 8 {
        let height = width / COLS * ROWS;
        let start = data.len() - 4 * width * height;
        for y in (0..height).step_by(2) {
            for x in (0..width).step_by(2) {
                let a = start + 4 * (y * width + x);
                let b = a + 4 * width;
                // A 39% depth cutout otherwise closes the spaces
                // between neighbouring leaves at game camera distance.
                // Compensate only once and only on the leafy cells.
                let cell = x / CELL + y / CELL * COLS;
                let leaves = width == WIDTH && branches[cell];
                for i in 0..4 {
                    let total = [a, a + 4, b, b + 4]
                        .map(|p| u16::from(data[p + i]))
                        .into_iter()
                        .sum::<u16>();
                    let average = (total + 2) / 4;
                    let sample = if leaves && i == 3 {
                        (average * 86 + 50) / 100
                    } else {
                        average
                    };
                    data.push(sample as u8);
                }
            }
        }
        image.texture_descriptor.mip_level_count += 1;
        width /= 2;
    }
    image
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distant_masks_retain_their_cutouts_and_bark_stays_opaque() {
        let image = atlas();
        let data = image.data.unwrap();
        let mut start = 0;
        for level in 0..image.texture_descriptor.mip_level_count {
            let size = CELL >> level;
            let width = COLS * size;
            for print in [
                Print::Solid,
                Print::Bark,
                Print::Oak,
                Print::Birch,
                Print::Copper,
                Print::Pine,
                Print::Needles,
                Print::Raceme,
            ] {
                let cell = print as usize;
                let origin = start + 4 * size * (cell % COLS + cell / COLS * width);
                let mut visible = 0;
                for y in 0..size {
                    for x in 0..size {
                        let i = origin + 4 * (y * width + x);
                        // The material cuts out fragments below 0.39 alpha.
                        visible += usize::from(data[i + 3] >= 100);
                    }
                }
                if matches!(print, Print::Solid | Print::Bark) {
                    assert_eq!(visible, size * size);
                } else {
                    assert!(
                        (1..size * size).contains(&visible),
                        "cell {cell} mip {level}"
                    );
                }
            }
            start += 4 * width * size * ROWS;
        }
        assert_eq!(start, data.len());
    }

    #[test]
    fn each_leaf_has_holes_and_coverage_at_full_resolution() {
        let image = atlas();
        assert_eq!(image.texture_descriptor.mip_level_count, 5);
        let pixels = image.data.unwrap();
        for cell in 0..COLS * ROWS {
            let origin = 4 * CELL * (cell % COLS + cell / COLS * WIDTH);
            let mut opaque = 0;
            for y in 0..CELL {
                for x in 0..CELL {
                    if pixels[origin + 4 * (y * WIDTH + x) + 3] == 255 {
                        opaque += 1;
                    }
                }
            }
            if cell == Print::Solid as usize || cell == Print::Bark as usize {
                assert_eq!(opaque, CELL * CELL);
            } else {
                assert!(
                    (CELL * CELL / 8..CELL * CELL * 4 / 5).contains(&opaque),
                    "{cell}: {opaque}"
                );
            }
        }
    }
}

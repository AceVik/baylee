//! The shapes of the things on the lobby's table, from their cut-out layers.
//!
//! The client takes every colour from the painting itself, so all it needs of
//! a layer is its outline: full size for the edge, a quarter of the size for
//! the shadows and the distance to the edge. The core gets the same outlines
//! as one bit per thing and cell, to say what lies under the pointer.

// Pixels, cells and bytes: every value is bounded by the picture's own size.
#![allow(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss
)]

use std::path::Path;

use anyhow::{Context, Result, ensure};
use image::{ExtendedColorType, ImageEncoder, codecs::webp::WebPEncoder};
use serde::Deserialize;

const SOURCE: &str = "art/baylee/lobby/table";
const SHAPES: &str = "crates/baylee-client/assets/scenes/lobby/things.webp";
const SOFT: &str = "crates/baylee-client/assets/scenes/lobby/things-soft.webp";
const CELLS: &str = "crates/baylee-client-core/src/lobby/home/things.cells";

/// A cell of the core's map, and of the soft picture, in the master's pixels.
const CELL: usize = 4;
/// The two shadows' softness, in the master's pixels.
const TIGHT: f32 = 3.0;
const WIDE: f32 = 11.0;
/// How many steps of the third channel one pixel of distance is; its middle
/// is the edge, and more is outside.
const STEPS: f32 = 4.0;
/// The things the pointer meets, by their bit; the cards and the ribbon move
/// with theirs.
const MET: [&str; 6] = ["map", "book", "box", "tower", "hourglass", "shield"];

#[derive(clap::Args)]
pub(super) struct Args {
    /// Compare with the files that are there and write nothing.
    #[arg(long)]
    check: bool,
}

#[derive(Deserialize)]
struct Plan {
    strip: [usize; 4],
    atlas: [usize; 2],
    room: usize,
    layers: Vec<Layer>,
}

#[derive(Deserialize)]
struct Layer {
    name: String,
    px: [usize; 4],
    atlas: [usize; 2],
}

/// A picture of one number a pixel, 0 to 1.
struct Grey {
    wide: usize,
    high: usize,
    at: Vec<f32>,
}

impl Grey {
    fn new(wide: usize, high: usize, of: f32) -> Self {
        Self {
            wide,
            high,
            at: vec![of; wide * high],
        }
    }

    fn row(&self, y: usize) -> &[f32] {
        &self.at[y * self.wide..(y + 1) * self.wide]
    }

    fn turned(&self) -> Self {
        let mut turned = Self::new(self.high, self.wide, 0.0);
        for y in 0..self.high {
            for x in 0..self.wide {
                turned.at[x * self.high + y] = self.at[y * self.wide + x];
            }
        }
        turned
    }

    /// The same picture with every row put through `line`, then every column.
    fn both_ways(&self, line: impl Fn(&[f32]) -> Vec<f32>) -> Self {
        let along = |grey: &Self| Self {
            wide: grey.wide,
            high: grey.high,
            at: (0..grey.high).flat_map(|y| line(grey.row(y))).collect(),
        };
        along(&along(self).turned()).turned()
    }

    fn blurred(&self, soft: f32) -> Self {
        let reach = (soft * 3.0).ceil() as i32;
        let weigh: Vec<f32> = (-reach..=reach)
            .map(|i| (-0.5 * (i as f32 / soft).powi(2)).exp())
            .collect();
        let all: f32 = weigh.iter().sum();
        self.both_ways(|row| {
            let last = row.len() as i32 - 1;
            (0..=last)
                .map(|x| {
                    let sum: f32 = weigh
                        .iter()
                        .zip(-reach..)
                        .filter(|(_, i)| (0..=last).contains(&(x + i)))
                        .map(|(w, i)| w * row[(x + i) as usize])
                        .sum();
                    sum / all
                })
                .collect()
        })
    }

    /// How far each pixel is from the nearest one `on` holds for.
    fn far_from(&self, on: impl Fn(f32) -> bool) -> Self {
        const NOWHERE: f32 = 1e9;
        let squares = Self {
            wide: self.wide,
            high: self.high,
            at: self
                .at
                .iter()
                .map(|v| if on(*v) { 0.0 } else { NOWHERE })
                .collect(),
        };
        let mut far = squares.both_ways(nearest);
        for v in &mut far.at {
            *v = v.sqrt();
        }
        far
    }
}

/// The lower envelope of a parabola on every point of a row (Felzenszwalb and
/// Huttenlocher's distance transform, one dimension of it).
fn nearest(row: &[f32]) -> Vec<f32> {
    let cross = |p: usize, q: usize| {
        let (a, b) = (p as f32, q as f32);
        ((row[q] + b * b) - (row[p] + a * a)) / (2.0 * (b - a))
    };
    let mut low = vec![0_usize];
    let mut from = vec![f32::NEG_INFINITY];
    for q in 1..row.len() {
        let mut at = cross(low[low.len() - 1], q);
        while at <= from[from.len() - 1] && low.len() > 1 {
            low.pop();
            from.pop();
            at = cross(low[low.len() - 1], q);
        }
        low.push(q);
        from.push(at);
    }
    let mut k = 0;
    (0..row.len())
        .map(|x| {
            while k + 1 < low.len() && from[k + 1] < x as f32 {
                k += 1;
            }
            (x as f32 - low[k] as f32).powi(2) + row[low[k]]
        })
        .collect()
}

fn byte(share: f32) -> u8 {
    (share.clamp(0.0, 1.0) * 255.0).round() as u8
}

fn webp(pixels: &[u8], size: [usize; 2], kind: ExtendedColorType) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    WebPEncoder::new_lossless(&mut bytes).write_image(
        pixels,
        u32::try_from(size[0])?,
        u32::try_from(size[1])?,
        kind,
    )?;
    Ok(bytes)
}

/// Writes a layer's two blurs and its distance into the coarse atlas, `across`
/// cells wide, with the layer's corner at the cell `[left, up]`.
fn soften(shape: &Grey, soft: &mut [u8], across: usize, [left, up]: [usize; 2]) {
    let (tight, loose) = (shape.blurred(TIGHT), shape.blurred(WIDE));
    let (out, within) = (shape.far_from(|v| v >= 0.5), shape.far_from(|v| v < 0.5));
    for y in 0..shape.high / CELL {
        for x in 0..shape.wide / CELL {
            let mean = |of: &dyn Fn(usize) -> f32| {
                let mut sum = 0.0;
                for dy in 0..CELL {
                    for dx in 0..CELL {
                        sum += of((y * CELL + dy) * shape.wide + x * CELL + dx);
                    }
                }
                sum / (CELL * CELL) as f32
            };
            let at = ((y + up) * across + x + left) * 3;
            soft[at] = byte(mean(&|i| tight.at[i]));
            soft[at + 1] = byte(mean(&|i| loose.at[i]));
            let far = mean(&|i| out.at[i] - within.at[i]);
            soft[at + 2] = (128.0 + far * STEPS).clamp(0.0, 255.0).round() as u8;
        }
    }
}

pub(super) fn run(root: &Path, args: &Args) -> Result<()> {
    let source = root.join(SOURCE);
    let plan: Plan = serde_json::from_slice(&std::fs::read(source.join("layers.json"))?)?;
    let [wide, high] = plan.atlas;
    ensure!(
        wide % CELL == 0 && high % CELL == 0,
        "an atlas of whole cells"
    );
    let mut shapes = vec![0_u8; wide * high * 3];
    let mut soft = vec![0_u8; (wide / CELL) * (high / CELL) * 3];
    for pixel in soft.as_chunks_mut::<3>().0 {
        pixel[2] = 255;
    }
    let [_, top, across, down] = plan.strip;
    let mut cells = vec![0_u8; (across / CELL) * (down / CELL)];
    for layer in &plan.layers {
        let path = source.join(format!("{}.png", layer.name));
        let picture = image::open(&path)
            .with_context(|| format!("read {}", path.display()))?
            .into_rgba8();
        let [x0, y0, w, h] = layer.px;
        ensure!(
            (picture.width() as usize, picture.height() as usize) == (w, h),
            "{} is not {w} x {h}",
            layer.name
        );
        let room = plan.room;
        let mut shape = Grey::new(w + 2 * room, h + 2 * room, 0.0);
        let [left, up] = layer.atlas;
        ensure!(
            left % CELL == 0 && up % CELL == 0,
            "{} stands between two cells",
            layer.name
        );
        ensure!(
            left + shape.wide <= wide && up + shape.high <= high,
            "{} leaves the atlas",
            layer.name
        );
        for (x, y, pixel) in picture.enumerate_pixels() {
            let at = (y as usize + room) * shape.wide + x as usize + room;
            shape.at[at] = f32::from(pixel.0[3]) / 255.0;
        }
        for y in 0..shape.high {
            for x in 0..shape.wide {
                let at = ((y + up) * wide + x + left) * 3;
                shapes[at..at + 3].fill(byte(shape.at[y * shape.wide + x]));
            }
        }
        soften(&shape, &mut soft, wide / CELL, [left / CELL, up / CELL]);
        if let Some(bit) = MET.iter().position(|name| *name == layer.name) {
            for (i, cell) in cells.iter_mut().enumerate() {
                let (x, y) = (i % (across / CELL) * CELL, i / (across / CELL) * CELL + top);
                let mut covered = 0.0;
                for (px, py) in (0..CELL * CELL).map(|n| (x + n % CELL, y + n / CELL)) {
                    if (x0..x0 + w).contains(&px) && (y0..y0 + h).contains(&py) {
                        covered += shape.at[(py - y0 + room) * shape.wide + px - x0 + room];
                    }
                }
                if covered * 2.0 >= (CELL * CELL) as f32 {
                    *cell |= 1 << bit;
                }
            }
        }
    }
    let rgb = ExtendedColorType::Rgb8;
    for (path, bytes) in [
        (SHAPES, webp(&shapes, [wide, high], rgb)?),
        (SOFT, webp(&soft, [wide / CELL, high / CELL], rgb)?),
        (CELLS, cells),
    ] {
        let path = root.join(path);
        if args.check {
            ensure!(
                std::fs::read(&path)? == bytes,
                "{} is not what its layers make",
                path.display()
            );
        } else {
            super::write_file(&path, &bytes)?;
            println!("{} ({} bytes)", path.display(), bytes.len());
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_distance_is_the_straight_line_to_the_nearest_point() {
        let mut grey = Grey::new(9, 7, 0.0);
        grey.at[2 * 9 + 3] = 1.0;
        grey.at[6 * 9 + 8] = 1.0;
        let far = grey.far_from(|v| v > 0.5);
        for y in 0..7 {
            for x in 0..9 {
                let to = |(a, b): (f32, f32)| (x as f32 - a).hypot(y as f32 - b);
                let want = to((3.0, 2.0)).min(to((8.0, 6.0)));
                let got = far.at[y * 9 + x];
                assert!((got - want).abs() < 1e-3, "{x},{y}: {got} is not {want}");
            }
        }
    }

    #[test]
    fn the_shapes_that_ship_are_the_layers_own() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        run(&root, &Args { check: true }).unwrap();
    }
}

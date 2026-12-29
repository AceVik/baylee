//! Signed distances to a drawing's outline, which is what a shader wants of
//! a mark: one small picture that is sharp at every size, with a rim, a
//! bevel and a glow for the price of one read. The dice's marks and the
//! table's keyword marks and numerals are both baked with it.

use swash::{
    FontRef,
    scale::{Render, ScaleContext, Source, StrikeWith, image::Image},
    zeno::Format,
};

/// One glyph, rasterised at an em size in pixels.
///
/// An embedded bitmap is accepted after an outline, because a symbol font is
/// allowed to carry one and a mark drawn from a strike is still a mark; what
/// it must not be is nothing.
pub fn render_glyph(
    context: &mut ScaleContext,
    font: FontRef<'_>,
    id: u16,
    size: f32,
) -> Option<Image> {
    let mut scaler = context.builder(font).size(size).hint(false).build();
    Render::new(&[Source::Outline, Source::Bitmap(StrikeWith::BestFit)])
        .format(Format::Alpha)
        .render(&mut scaler, id)
}

/// Lays a rasterised glyph's coverage into the supersampled mask.
///
/// Clipped rather than trusted: a glyph whose sidebearing puts it past the
/// cell wall is a bake bug, and the alternative to clipping is an index that
/// wraps into the row above and draws a slice of the wrong character.
pub fn stamp(mask: &mut [bool], side: usize, data: &[u8], gw: usize, gh: usize, x0: i32, y0: i32) {
    for y in 0..gh {
        let ty = y0 + y as i32;
        if ty < 0 || ty >= side as i32 {
            continue;
        }
        for x in 0..gw {
            let tx = x0 + x as i32;
            if tx < 0 || tx >= side as i32 {
                continue;
            }
            if data[y * gw + x] >= 128 {
                mask[ty as usize * side + tx as usize] = true;
            }
        }
    }
}

/// Signed distance to the mask's outline, in pixels, negative inside.
///
/// Felzenszwalb and Huttenlocher's transform: two passes of an exact 1D
/// squared-distance transform over a lower envelope of parabolas, which is
/// linear in the number of pixels. The brute-force alternative is a windowed
/// search, and a window is a lie at exactly the distance that matters — it
/// reports the window's own radius for everything beyond it, so a mark's halo
/// would end in a ring.
pub fn signed_distance(mask: &[bool], side: usize) -> Vec<f32> {
    let inside = squared_distance(mask, side, false);
    let outside = squared_distance(mask, side, true);
    (0..side * side)
        .map(|i| {
            if mask[i] {
                -inside[i].sqrt()
            } else {
                outside[i].sqrt()
            }
        })
        .collect()
}

/// Squared distance to the nearest texel of the wanted kind.
fn squared_distance(mask: &[bool], side: usize, to_ink: bool) -> Vec<f32> {
    const FAR: f32 = 1e20;
    let mut grid: Vec<f32> = mask
        .iter()
        .map(|&ink| if ink == to_ink { 0.0 } else { FAR })
        .collect();

    let mut column = vec![0.0f32; side];
    for x in 0..side {
        for y in 0..side {
            column[y] = grid[y * side + x];
        }
        let done = envelope(&column);
        for y in 0..side {
            grid[y * side + x] = done[y];
        }
    }
    for y in 0..side {
        let row = envelope(&grid[y * side..(y + 1) * side]);
        grid[y * side..(y + 1) * side].copy_from_slice(&row);
    }
    grid
}

/// One dimension of it: the lower envelope of the parabolas `height[q] + (x-q)²`.
///
/// The names are the paper's — `v` the parabolas in the envelope, `z` the
/// boundaries between them, `k` the one being considered — because anybody
/// checking this against Felzenszwalb and Huttenlocher is reading their
/// figure 1 and not ours.
fn envelope(height: &[f32]) -> Vec<f32> {
    let n = height.len();
    let mut vertex = vec![0usize; n];
    let mut edge = vec![0.0f32; n + 1];
    let mut k = 0usize;
    edge[0] = f32::NEG_INFINITY;
    edge[1] = f32::INFINITY;
    for q in 1..n {
        loop {
            let p = vertex[k];
            let cross = ((height[q] + (q * q) as f32) - (height[p] + (p * p) as f32))
                / (2.0 * (q as f32 - p as f32));
            if cross <= edge[k] && k > 0 {
                k -= 1;
            } else {
                k += 1;
                vertex[k] = q;
                edge[k] = cross;
                edge[k + 1] = f32::INFINITY;
                break;
            }
        }
    }
    let mut out = vec![0.0f32; n];
    let mut k = 0usize;
    for (q, slot) in out.iter_mut().enumerate() {
        while edge[k + 1] < q as f32 {
            k += 1;
        }
        let p = vertex[k];
        let dx = q as f32 - p as f32;
        *slot = dx.mul_add(dx, height[p]);
    }
    out
}

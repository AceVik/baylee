//! The one small picture of noise the client's shaders read instead of
//! summing octaves in every pixel.
//!
//! A value noise is four hashes and a mix, a cloud five of those, and a
//! lit cloud three clouds: that is what the sky behind the table cost in
//! every pixel of the window, most of them under the table
//! (`docs/client/perf-client.md`). None of it depends on the frame, so
//! it is painted once, at start, and a shader reads the sum in one
//! fetch.
//!
//! The picture tiles: its lattices close at its edges, so a repeating
//! sampler carries it as far as a surface goes. Its four channels:
//!
//! | Channel | What | For |
//! | --- | --- | --- |
//! | red | five octaves of gradient noise, 8 cells a tile | clouds, mist, any soft field |
//! | green | three octaves of round billows, 8 cells a tile | the heads of a cumulus |
//! | blue | the same from 32 cells a tile | their fine edge |
//! | alpha | [`hash_cell`], `noise.wesl`'s own, at every texel | its `vnoise` in one fetch (`tile_noise.wesl`) |
//!
//! It is painted here and not by a pass on the GPU, so that it is the same
//! picture on every machine, needs no pipeline of its own and can be argued
//! with in a test.

use crate::feltveins::hash_cell;
use glam::{FloatExt as _, IVec2, Vec2};

/// The picture's side in texels, a power of two.
pub const SIDE: usize = 512;
/// How many mip levels it has, down to one texel.
pub const LEVELS: u32 = SIDE.ilog2() + 1;

/// The lattice point `(x, y)` of a field `cells` wide, as a hash from 0 to 1:
/// it closes at the picture's edge, and every octave draws from a place of
/// its own.
fn lattice(x: i32, y: i32, cells: i32, salt: i32) -> f32 {
    hash_cell(
        x.rem_euclid(cells) + salt * 1031,
        y.rem_euclid(cells) - salt * 577,
    )
}

/// Where a field `cells` wide stands at a point of the picture: the cell and
/// the place in it.
fn place(at: Vec2, cells: i32) -> (IVec2, Vec2) {
    #[expect(clippy::cast_precision_loss)]
    let p = at * cells as f32;
    let cell = p.floor();
    (cell.as_ivec2(), p - cell)
}

/// Gradient noise, about -0.7 to 0.7. Eight directions from a table: no
/// trigonometry, whose last bits differ between machines.
fn gradient_noise(at: Vec2, cells: i32, salt: i32) -> f32 {
    const D: f32 = std::f32::consts::FRAC_1_SQRT_2;
    const WAYS: [Vec2; 8] = [
        Vec2::new(1.0, 0.0),
        Vec2::new(D, D),
        Vec2::new(0.0, 1.0),
        Vec2::new(-D, D),
        Vec2::new(-1.0, 0.0),
        Vec2::new(-D, -D),
        Vec2::new(0.0, -1.0),
        Vec2::new(D, -D),
    ];
    let (cell, f) = place(at, cells);
    let corner = |x: i32, y: i32| {
        #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let way = WAYS[(lattice(cell.x + x, cell.y + y, cells, salt) * 8.0) as usize];
        way.dot(f - IVec2::new(x, y).as_vec2())
    };
    let u = f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
    let top = corner(0, 0).lerp(corner(1, 0), u.x);
    let low = corner(0, 1).lerp(corner(1, 1), u.x);
    top.lerp(low, u.y)
}

/// Round heads packed side by side, 0 in the seams to 1 in their middles:
/// one less the distance to the nearest of a point per cell.
fn billow(at: Vec2, cells: i32, salt: i32) -> f32 {
    let (cell, f) = place(at, cells);
    let mut nearest = f32::MAX;
    for y in -1..=1 {
        for x in -1..=1 {
            // A hash has 24 bits, which are two places of 12.
            let h = lattice(cell.x + x, cell.y + y, cells, salt) * 4096.0;
            let point = Vec2::new(h.floor() / 4096.0, h.fract());
            nearest = nearest.min((IVec2::new(x, y).as_vec2() + point).distance_squared(f));
        }
    }
    1.0 - nearest.sqrt().min(1.0)
}

/// `octaves` of `field` from `cells` a tile, each half as strong as the one
/// before and twice as fine; the strengths add up to one.
fn octaves(field: impl Fn(i32, i32) -> f32, cells: i32, octaves: i32) -> f32 {
    let (mut sum, mut amplitude, mut total) = (0.0, 0.5, 0.0);
    for octave in 0..octaves {
        sum += amplitude * field(cells << octave, octave);
        total += amplitude;
        amplitude *= 0.5;
    }
    sum / total
}

/// One texel of the picture, `x` across and `y` down.
#[must_use]
pub fn texel(x: usize, y: usize) -> [u8; 4] {
    #[expect(clippy::cast_precision_loss)]
    let at = Vec2::new(x as f32 + 0.5, y as f32 + 0.5) / SIDE as f32;
    let soft = octaves(|cells, salt| gradient_noise(at, cells, salt), 8, 5);
    let heads = octaves(|cells, salt| billow(at, cells, 8 + salt), 8, 3);
    let fine = octaves(|cells, salt| billow(at, cells, 16 + salt), 32, 3);
    let cell = |v: usize| i32::try_from(v).unwrap_or_default();
    // Spread over the byte, so that a threshold in a shader has all of its
    // steps: the sums keep to the middle of what they could reach.
    [
        byte(0.5 + soft * 1.45),
        byte((heads - 0.20) / 0.66),
        byte((fine - 0.20) / 0.66),
        byte(hash_cell(cell(x), cell(y))),
    ]
}

#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn byte(v: f32) -> u8 {
    (v.clamp(0.0, 1.0) * 255.0).round() as u8
}

/// Adds every smaller level below `texels`, each a mean of four of the last.
#[must_use]
pub fn with_levels(mut texels: Vec<u8>) -> Vec<u8> {
    let (mut from, mut side) = (0, SIDE);
    while side > 1 {
        let half = side / 2;
        let next = texels.len();
        for y in 0..half {
            for x in 0..half {
                for channel in 0..4 {
                    let at = |dx: usize, dy: usize| {
                        let texel = (y * 2 + dy) * side + x * 2 + dx;
                        u16::from(texels[from + texel * 4 + channel])
                    };
                    let mean = (at(0, 0) + at(1, 0) + at(0, 1) + at(1, 1) + 2) / 4;
                    texels.push(u8::try_from(mean).unwrap_or(u8::MAX));
                }
            }
        }
        (from, side) = (next, half);
    }
    texels
}

#[cfg(test)]
mod tests;

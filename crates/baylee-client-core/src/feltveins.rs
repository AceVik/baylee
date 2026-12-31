//! Where the table cloth's veins bend: the points of every Voronoi cell,
//! computed once when a table is cut instead of on every pixel of every frame.
//!
//! `felt.wesl` draws its mineral veins as the seams of two cellular fields
//! (`vein_distance`, a trunk scale and a capillary scale): where the nearest
//! and the second nearest point are equally far. Asked naively that is nine
//! cells a field, each with a point of two value noises, 36 noise lookups on
//! every pixel. The points are a function of the integer cell alone, so they
//! were taken out first, one texel a cell (`docs/client/perf-client.md`),
//! which left eighteen texture reads a pixel: little on a desktop card, a
//! good part of the table's time on a phone's.
//!
//! Which two of the nine are nearest is settled long before the pixel, too.
//! Each cell is parted into [`PARTS`] by [`PARTS`], and a part keeps only the
//! points that are the nearest or the second nearest *somewhere in it*: two to
//! six of the nine, and all six fit one texel ([`pack`]). So a pixel reads one
//! texel a field and compares what is in it. Fewer than one part in a thousand
//! has a seventh ([`VeinTable`] says which one goes).
//!
//! The numbers are the shader's own: [`hash_cell`] is `noise.wesl`'s
//! integer hash bit for bit and [`vnoise`] is `felt.wesl`'s value noise, so
//! the veins keep exactly the shape they had. Eight bits per channel move a
//! point by at most 1/510 of a cell, under a third of a pixel at a duel.

/// `noise.wesl`'s `hash_cell`: the same integer operations in the same
/// order, so the same bits on every GPU and here.
#[must_use]
pub fn hash_cell(x: i32, y: i32) -> f32 {
    let (cx, cy) = (x as u32, y as u32);
    let mut h = cx.wrapping_mul(0x27d4_eb2d) ^ cy.wrapping_mul(0x1656_67b1);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2c1b_3c6d);
    h ^= h >> 12;
    h = h.wrapping_mul(0x2974_5c65);
    h ^= h >> 15;
    #[allow(clippy::cast_precision_loss)]
    let top = (h >> 8) as f32;
    top * (1.0 / 16_777_216.0)
}

/// `felt.wesl`'s `vnoise`: value noise with the cubic smoothstep.
#[must_use]
pub fn vnoise(px: f32, py: f32) -> f32 {
    let (ix, iy) = (px.floor(), py.floor());
    let (fx, fy) = (px - ix, py - iy);
    let (ux, uy) = (fx * fx * (3.0 - 2.0 * fx), fy * fy * (3.0 - 2.0 * fy));
    let (cx, cy) = (ix as i32, iy as i32);
    let a = hash_cell(cx, cy);
    let b = hash_cell(cx.wrapping_add(1), cy);
    let c = hash_cell(cx, cy.wrapping_add(1));
    let d = hash_cell(cx.wrapping_add(1), cy.wrapping_add(1));
    let mix = |p: f32, q: f32, t: f32| p * (1.0 - t) + q * t;
    mix(mix(a, b, ux), mix(c, d, ux), uy)
}

/// A cell's point inside it, as `felt.wesl`'s `vein_distance` placed it.
#[must_use]
pub fn cell_point(x: i32, y: i32) -> [f32; 2] {
    #[allow(clippy::cast_precision_loss)]
    let (sx, sy) = (x as f32, y as f32);
    [
        vnoise(sx * 7.13, sy * 7.13),
        vnoise(sx * 9.71 + 31.7, sy * 9.71 + 31.7),
    ]
}

/// The two cellular fields `felt.wesl` draws: scale and offset of the warped
/// table point, as `glass_at` passes them to `vein_distance`.
pub const FIELDS: [(f32, f32); 2] = [(0.28, 0.0), (0.73, 8.3)];

// How far `glass_at`'s domain warp can push a point (`fbm(…) * 3.4`, fbm in
// 0..1): the baked warp's own.
use crate::feltwarp::WARP_REACH;

/// The largest field one region holds. A table at eight seats needs under
/// 180 cells; anything past this reads the region's edge instead of failing.
pub const MAX_REGION: u32 = 512;

/// How many parts a cell has along each side.
pub const PARTS: u32 = 4;

/// The points a part has room for.
pub const NEAR: usize = 6;

/// Every part of every cell the table can reach, laid out for upload: an
/// `Rgba32Uint` texture with one region per field side by side.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VeinTable {
    /// Texels across.
    pub width: u32,
    /// Texels down.
    pub height: u32,
    /// The points that count in each part ([`pack`]), row-major.
    pub texels: Vec<[u32; 4]>,
    /// Per field, what to add to a part's number (its cell times [`PARTS`],
    /// and its place in the cell) to get its texel.
    pub offsets: [[i32; 2]; 2],
}

/// A point as a texel holds it: in 255ths of a cell from one cell before the
/// part's own, so a neighbour's point and its own are one scale.
type Point = [u16; 2];

/// A place no pixel of the part is nearer to than to any point.
const NOWHERE: Point = [1023, 1023];

/// Six points in one texel: the three `x` of the first three in one word, ten
/// bits each, their `y` in the next, and the same for the last three.
#[must_use]
pub fn pack(points: [Point; NEAR]) -> [u32; 4] {
    let word = |first: usize, axis: usize| {
        (0..3).fold(0, |word, n| {
            word | u32::from(points[first + n][axis]) << (10 * n)
        })
    };
    [word(0, 0), word(0, 1), word(3, 0), word(3, 1)]
}

/// The squared distances from a point to the nearest and the farthest place
/// of the square with its near corner at `corner` and sides `side` long.
fn reach_of(point: [f32; 2], corner: [f32; 2], side: f32) -> (f32, f32) {
    let axis = |n: usize| {
        let (before, past) = (corner[n] - point[n], point[n] - corner[n] - side);
        let near = before.max(past).max(0.0);
        let far = before.abs().max(past.abs());
        (near * near, far * far)
    };
    let (x, y) = (axis(0), axis(1));
    (x.0 + y.0, x.1 + y.1)
}

/// The points of `around` (a cell's own and its eight neighbours', all from
/// the cell's corner) that are nearest or second nearest somewhere in the part
/// at `corner`.
fn nearest(around: &[Point; 9], corner: [f32; 2]) -> [Point; NEAR] {
    let side = 1.0 / PARTS as f32;
    let place = |point: Point| point.map(|v| f32::from(v) / 255.0 - 1.0);
    let reaches = around.map(|point| reach_of(place(point), corner, side));
    let mut farthest = reaches.map(|(_, far)| far);
    farthest.sort_unstable_by(f32::total_cmp);
    // Two points are at most this far from anywhere in the part.
    let bound = farthest[1];
    let mut found: Vec<usize> = (0..9).filter(|&n| reaches[n].0 <= bound).collect();
    if found.len() > NEAR {
        // The bound is loose. Exactly: of two points one is nearer on a whole
        // side of a line, so it is nearer in all of the part when it is at the
        // part's four corners; and a point with two such before it is never
        // second.
        let corners = [[0.0, 0.0], [side, 0.0], [0.0, side], [side, side]];
        let beats = |a: usize, b: usize| {
            corners.iter().all(|c| {
                let from = |n: usize| {
                    let p = place(around[n]);
                    let (x, y) = (p[0] - corner[0] - c[0], p[1] - corner[1] - c[1]);
                    x * x + y * y
                };
                from(a) < from(b)
            })
        };
        let all = found.clone();
        found.retain(|&n| all.iter().filter(|&&other| beats(other, n)).count() < 2);
    }
    // Where even so a seventh is left, the one farthest from the part goes: it
    // is second only in some corner of it, and only just.
    found.sort_by(|&a, &b| reaches[a].0.total_cmp(&reaches[b].0));
    let mut near = [NOWHERE; NEAR];
    for (slot, n) in near.iter_mut().zip(found) {
        *slot = around[n];
    }
    near
}

impl VeinTable {
    /// The table for a slab `span` across, under the cloth's `pattern`
    /// (`FeltParams::pattern`: offset xy, rotation in 256ths of a turn,
    /// scale in 256ths of 0.30 over 0.85).
    #[must_use]
    pub fn for_table(span: [f32; 2], pattern: [f32; 4]) -> Self {
        // Every point on the slab lies within its half-diagonal of the
        // centre, whatever the pattern's rotation; the scale only grows it.
        let reach = (span[0] * span[0] + span[1] * span[1]).sqrt() * 0.5;
        let scale = 0.85 + pattern[3] * (0.30 / 256.0);
        let radius = reach * scale;
        let regions = FIELDS.map(|(k, b)| {
            // A point's warp lies in `domain + [0, WARP_REACH]`.
            let lo = |c: f32| ((c - radius) * k + b).floor();
            let hi = |c: f32| ((c + radius + WARP_REACH) * k + b).floor();
            let (x0, y0) = (lo(pattern[0]) as i32, lo(pattern[1]) as i32);
            (
                x0,
                y0,
                ((hi(pattern[0]) as i32 - x0 + 1) as u32).min(MAX_REGION),
                ((hi(pattern[1]) as i32 - y0 + 1) as u32).min(MAX_REGION),
            )
        });
        let width = (regions[0].2 + regions[1].2) * PARTS;
        let height = regions[0].3.max(regions[1].3) * PARTS;
        let mut texels = vec![pack([NOWHERE; NEAR]); (width * height) as usize];
        let mut left = 0;
        let mut offsets = [[0i32; 2]; 2];
        for (offset, (x0, y0, w, h)) in offsets.iter_mut().zip(regions) {
            *offset = [left as i32 - x0 * PARTS as i32, -y0 * PARTS as i32];
            // The cells' points, with a border of one for the neighbours.
            let across = w + 2;
            let points: Vec<[u8; 2]> = (0..across * (h + 2))
                .map(|n| {
                    let (x, y) = ((n % across) as i32, (n / across) as i32);
                    cell_point(x0 - 1 + x, y0 - 1 + y).map(quantise)
                })
                .collect();
            for n in 0..w * h {
                let (x, y) = (n % w, n / w);
                let around = std::array::from_fn(|n| {
                    let (dx, dy) = (n as u32 % 3, n as u32 / 3);
                    let point = points[((y + dy) * across + x + dx) as usize];
                    [
                        dx as u16 * 255 + u16::from(point[0]),
                        dy as u16 * 255 + u16::from(point[1]),
                    ]
                });
                for part in 0..PARTS * PARTS {
                    let (px, py) = (part % PARTS, part / PARTS);
                    let corner = [px, py].map(|n| n as f32 / PARTS as f32);
                    let row = y * PARTS + py;
                    let at = row * width + left + x * PARTS + px;
                    texels[at as usize] = pack(nearest(&around, corner));
                }
            }
            left += w * PARTS;
        }
        Self {
            width,
            height,
            texels,
            offsets,
        }
    }

    /// What `felt.wesl`'s `vein_distance` makes of point `p` of a field: half
    /// of how much farther the second nearest point is than the nearest.
    #[must_use]
    pub fn distance(&self, field: usize, p: [f32; 2]) -> f32 {
        let parts = PARTS as f32;
        let local = p.map(|v| v - v.floor());
        let at = |axis: usize, side: u32| {
            let part = p[axis].floor() * parts + (local[axis] * parts).floor();
            (part as i32 + self.offsets[field][axis]).clamp(0, side as i32 - 1) as u32
        };
        let texel = self.texels[(at(1, self.height) * self.width + at(0, self.width)) as usize];
        let (mut first, mut second) = (f32::MAX, f32::MAX);
        for n in 0..NEAR {
            let axis = |axis: usize| {
                let word = texel[n / 3 * 2 + axis] >> (10 * (n % 3)) & 1023;
                word as f32 / 255.0 - 1.0 - local[axis]
            };
            let (x, y) = (axis(0), axis(1));
            let d = x * x + y * y;
            second = second.min(first.max(d));
            first = first.min(d);
        }
        (second.sqrt() - first.sqrt()) * 0.5
    }
}

fn quantise(value: f32) -> u8 {
    (value.clamp(0.0, 1.0) * 255.0).round() as u8
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The hash is `noise.wesl`'s: these are values its integer arithmetic
    /// gives, worked out by hand from the constants, and a lattice point of
    /// the general `hash2` (place zero) is the same function.
    #[test]
    fn the_hash_is_the_shaders_integer_hash() {
        // h = 0 at the origin: every step keeps zero.
        assert!(hash_cell(0, 0).abs() < f32::EPSILON);
        let one = {
            let mut h: u32 = 0x27d4_eb2d;
            h ^= h >> 15;
            h = h.wrapping_mul(0x2c1b_3c6d);
            h ^= h >> 12;
            h = h.wrapping_mul(0x2974_5c65);
            h ^= h >> 15;
            f64::from(h >> 8) / 16_777_216.0
        };
        assert!((f64::from(hash_cell(1, 0)) - one).abs() < 1e-9);
        // Negative cells hash their two's complement, as `bitcast` does.
        assert_ne!(hash_cell(-1, 0), hash_cell(1, 0));
        for x in -50..50 {
            let v = hash_cell(x, 3 * x);
            assert!((0.0..1.0).contains(&v));
        }
    }

    /// Value noise meets every lattice corner exactly and stays inside it.
    #[test]
    fn value_noise_is_its_corners_at_the_lattice() {
        for (x, y) in [(0, 0), (3, -7), (-12, 40)] {
            #[allow(clippy::cast_precision_loss)]
            let at = vnoise(x as f32, y as f32);
            assert!((at - hash_cell(x, y)).abs() < 1e-6);
        }
        let mid = vnoise(0.5, 0.5);
        let corners = [
            hash_cell(0, 0),
            hash_cell(1, 0),
            hash_cell(0, 1),
            hash_cell(1, 1),
        ];
        let (lo, hi) = corners
            .iter()
            .fold((1.0f32, 0.0f32), |(l, h), c| (l.min(*c), h.max(*c)));
        assert!(mid >= lo && mid <= hi);
    }

    /// The nine cells asked one by one, as the shader once did.
    fn asked_nine_times(p: [f32; 2]) -> f32 {
        let (cell, local) = (p.map(f32::floor), p.map(|v| v - v.floor()));
        let (mut first, mut second) = (f32::MAX, f32::MAX);
        for n in 0..9 {
            let (ox, oy) = (n % 3 - 1, n / 3 - 1);
            let point = cell_point(cell[0] as i32 + ox, cell[1] as i32 + oy)
                .map(|v| f32::from(quantise(v)) / 255.0);
            let x = ox as f32 + point[0] - local[0];
            let y = oy as f32 + point[1] - local[1];
            let d = x * x + y * y;
            second = second.min(first.max(d));
            first = first.min(d);
        }
        (second.sqrt() - first.sqrt()) * 0.5
    }

    /// Every point the slab's warp can reach is in the table and is as far
    /// from its seam as nine cells say, for a duel and for eight seats, under
    /// every turn of the pattern. Where a part lacks its seventh point the
    /// seam moves by less than a pixel does, and hardly any part does.
    #[test]
    fn the_table_draws_the_seams_nine_cells_draw() {
        let (mut asked, mut off) = (0, 0);
        for span in [[38.0f32, 24.0f32], [190.0, 76.0]] {
            for pattern in [
                [0.0, 0.0, 0.0, 0.0],
                [131.5, 17.25, 64.0, 128.0],
                [255.9, 255.9, 97.0, 255.9],
            ] {
                let table = VeinTable::for_table(span, pattern);
                assert!(table.width <= 2 * MAX_REGION * PARTS);
                for n in 0..20_000 {
                    let place = |at: i32| hash_cell(n, at) * 2.0 - 1.0;
                    let on_table = [place(0) * span[0] * 0.5, place(1) * span[1] * 0.5];
                    let domain = crate::feltwarp::domain(on_table, pattern);
                    let warp = [2, 3].map(|at| hash_cell(n, at) * WARP_REACH);
                    for (field, (k, b)) in FIELDS.into_iter().enumerate() {
                        let p = [0, 1].map(|axis| (domain[axis] + warp[axis]) * k + b);
                        let apart = (table.distance(field, p) - asked_nine_times(p)).abs();
                        assert!(apart < 0.02, "{span:?} {pattern:?} {p:?}: {apart}");
                        asked += 1;
                        off += i32::from(apart > 1e-5);
                    }
                }
            }
        }
        assert!(off * 20_000 < asked, "{off} of {asked} off");
    }

    /// A part's six points come out of its texel as they went in.
    #[test]
    fn six_points_fit_a_texel() {
        let points: [Point; NEAR] = std::array::from_fn(|n| [n as u16 * 153, 765 - n as u16 * 153]);
        let texel = pack(points);
        for (n, point) in points.iter().enumerate() {
            for axis in 0..2 {
                let word = texel[n / 3 * 2 + axis] >> (10 * (n % 3)) & 1023;
                assert_eq!(word, u32::from(point[axis]));
            }
        }
    }
}

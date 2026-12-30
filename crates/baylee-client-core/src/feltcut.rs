//! Where the slab's channels run, baked once per cut: how far every place of
//! the table is from the nearest channel's middle.
//!
//! The channels stand still, and working them out took a third of the felt:
//! two cellular fields of six candidates each, for every pixel of every
//! frame. Here that distance is worked out on a grid, with
//! [`crate::feltveins`]'s points and through [`crate::feltwarp`]'s warp, the
//! way `felt.wesl`'s `veins_at` does it, and the shader reads it back with
//! one filtered read.
//!
//! A distance changes evenly from place to place, so a filtered read between
//! two grid points is the distance there; the creases it does have lie on a
//! channel's middle, where the bed is flat, and halfway between two channels,
//! where nothing is drawn. That is why the distance is baked and not the
//! picture: the banks stay as sharp as the pixels are, and what moves and
//! what depends on the eye is still drawn for each of them. Coarser copies
//! ([`CutField::levels`]) serve a small window, which reads every pixel's own
//! patch of the grid and not a speck of it: without them the channels of a
//! phone's table crawl as it moves.

use crate::feltveins::VeinTable;
use crate::feltwarp::{WarpField, domain};

/// Grid points per table unit, where the table is small enough to afford
/// them ([`MAX_TEXELS`] caps a large one). A bank is about a seventh of a
/// unit wide, and its slope is read off the distance.
pub const TEXELS_PER_UNIT: f32 = 64.0;

/// The most texels along either side.
pub const MAX_TEXELS: u32 = 2560;

/// Farther than this from a channel nothing depends on how far
/// (`felt.wesl`'s `CUT_SPILL` is less).
pub const FAR: f32 = 4.0;

fn smoothstep(low: f32, high: f32, x: f32) -> f32 {
    let t = ((x - low) / (high - low)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// `felt.wesl`'s `veins_at`: the distance of table point `p` from the
/// nearest channel's middle, in channel widths, at most [`FAR`].
#[must_use]
pub fn cut_at(p: [f32; 2], pattern: [f32; 4], warp: &WarpField, veins: &VeinTable) -> f32 {
    let [bend_x, bend_y, heat, _] = warp.sample(p);
    let at = domain(p, pattern);
    let reach = crate::feltwarp::WARP_REACH;
    let bent = [at[0] + bend_x * reach, at[1] + bend_y * reach];
    let [trunk, capillary] = [0, 1].map(|field| {
        let (scale, offset) = crate::feltveins::FIELDS[field];
        veins.distance(field, bent.map(|v| v * scale + offset))
    });
    let branch = trunk.min(capillary * 3.2 + 0.012 + smoothstep(0.04, 0.20, trunk) * 0.065);
    let hot = smoothstep(0.42, 0.58, heat);
    (branch * (21.0 + 6.0 * hot)).min(FAR)
}

/// The grid over one slab, over the same rectangle as its [`WarpField`].
#[derive(Clone, Debug, PartialEq)]
pub struct CutField {
    /// Texels across.
    pub width: u32,
    /// Texels down.
    pub height: u32,
    /// The distances ([`cut_at`]), row-major from the top-left, and after
    /// them each level half as large as the one before, down to one texel.
    pub levels: Vec<Vec<f32>>,
}

/// A [`CutField`] being worked out, a row at a time.
#[derive(Clone, Debug)]
pub struct Bake {
    field: CutField,
    row: u32,
}

impl Bake {
    /// Begins the grid over a slab whose slow fields are `warp`.
    #[must_use]
    pub fn over(warp: &WarpField) -> Self {
        let longest = warp.size[0].max(warp.size[1]);
        #[allow(clippy::cast_precision_loss)]
        let density = TEXELS_PER_UNIT.min(MAX_TEXELS as f32 / longest);
        let side = |units: f32| ((units * density).ceil() as u32).clamp(2, MAX_TEXELS);
        let (width, height) = (side(warp.size[0]), side(warp.size[1]));
        Self {
            field: CutField {
                width,
                height,
                levels: vec![Vec::with_capacity((width * height) as usize)],
            },
            row: 0,
        }
    }

    /// Works out the next row of the finest level. Says whether another is
    /// left. The arguments are the ones the bake was begun with.
    pub fn row(&mut self, pattern: [f32; 4], warp: &WarpField, veins: &VeinTable) -> bool {
        let CutField { width, height, .. } = self.field;
        if self.row < height {
            let level = &mut self.field.levels[0];
            #[allow(clippy::cast_precision_loss)]
            let at = |n: u32, count: u32| (n as f32 + 0.5) / count as f32;
            let y = warp.origin[1] - at(self.row, height) * warp.size[1];
            level.extend((0..width).map(|col| {
                let x = warp.origin[0] + at(col, width) * warp.size[0];
                cut_at([x, y], pattern, warp, veins)
            }));
            self.row += 1;
        }
        self.row < height
    }

    /// The grid and its coarser copies, once [`Self::row`] has said there is
    /// no row left.
    #[must_use]
    pub fn field(mut self) -> CutField {
        let (mut width, mut height) = (self.field.width, self.field.height);
        while width.max(height) > 1 {
            let last = &self.field.levels[self.field.levels.len() - 1];
            let (w, h) = ((width / 2).max(1), (height / 2).max(1));
            let read =
                |x: u32, y: u32| last[(y.min(height - 1) * width + x.min(width - 1)) as usize];
            let next = (0..w * h)
                .map(|n| {
                    let (x, y) = (n % w * 2, n / w * 2);
                    (read(x, y) + read(x + 1, y) + read(x, y + 1) + read(x + 1, y + 1)) * 0.25
                })
                .collect();
            self.field.levels.push(next);
            (width, height) = (w, h);
        }
        self.field
    }
}

impl CutField {
    /// The whole grid at once ([`Bake`]).
    #[must_use]
    pub fn over(pattern: [f32; 4], warp: &WarpField, veins: &VeinTable) -> Self {
        let mut bake = Bake::over(warp);
        while bake.row(pattern, warp, veins) {}
        bake.field()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PATTERN: [f32; 4] = [131.5, 17.25, 64.0, 128.0];

    /// What a filtered read of the finest level gives at `(across, down)`,
    /// both 0 to 1.
    fn read(field: &CutField, across: f32, down: f32) -> f32 {
        let (x, y) = (
            across * field.width as f32 - 0.5,
            down * field.height as f32 - 0.5,
        );
        let texel = |dx: f32, dy: f32| {
            let col = (x.floor() + dx).clamp(0.0, field.width as f32 - 1.0) as u32;
            let row = (y.floor() + dy).clamp(0.0, field.height as f32 - 1.0) as u32;
            field.levels[0][(row * field.width + col) as usize]
        };
        let (fx, fy) = (x - x.floor(), y - y.floor());
        let top = texel(0.0, 0.0) * (1.0 - fx) + texel(1.0, 0.0) * fx;
        let bottom = texel(0.0, 1.0) * (1.0 - fx) + texel(1.0, 1.0) * fx;
        top * (1.0 - fy) + bottom * fy
    }

    /// Read between its points the grid is the distance worked out there, on
    /// a bank, whose slope is drawn, to a fiftieth of a channel's width. One
    /// point in ten may miss it: a hair-fine crack is hardly wider than a
    /// texel, and the read rounds off its crease.
    #[test]
    fn a_read_between_two_points_is_the_distance_there() {
        let span = [9.0, 6.0];
        let warp = WarpField::for_table(span, PATTERN);
        let veins = VeinTable::for_table(span, PATTERN);
        let field = CutField::over(PATTERN, &warp, &veins);
        let (mut rounded, mut banks) = (0, 0);
        for n in 0..20_000u32 {
            let at = [0.618_034, 0.754_877_7].map(|step| (n as f32 * step).fract());
            let p = [(at[0] - 0.5) * span[0], (0.5 - at[1]) * span[1]];
            let exact = cut_at(p, PATTERN, &warp, &veins);
            if !(0.42..1.3).contains(&exact) {
                continue;
            }
            banks += 1;
            let across = (p[0] - warp.origin[0]) / warp.size[0];
            let down = (warp.origin[1] - p[1]) / warp.size[1];
            rounded += u32::from((read(&field, across, down) - exact).abs() > 0.02);
        }
        assert!(banks > 1000, "only {banks} points on a bank");
        assert!(rounded * 10 < banks, "{rounded} of {banks} are off");
    }

    /// Every level is the one before it, halved, down to one number, and the
    /// eight-seat table's grid stays under its cap.
    #[test]
    fn the_levels_halve_to_one_number() {
        let warp = WarpField::at_density([190.0, 76.0], PATTERN, 0.2);
        let mut field = Bake::over(&warp).field;
        assert_eq!(field.width, MAX_TEXELS);
        assert!(field.height < field.width);
        (field.width, field.height) = (5, 2);
        field.levels = vec![vec![1.0, 3.0, 0.0, 4.0, 9.0, 1.0, 3.0, 2.0, 2.0, 9.0]];
        let field = Bake { field, row: 2 }.field();
        assert_eq!(field.levels[1..], [vec![2.0, 2.0], vec![2.0]]);
    }
}

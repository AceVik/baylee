//! The marks as one picture: a grid of cells, each a mark's signed distance.
//!
//! Two numbers a texel: the distance close to the outline, fine enough for a
//! bevel, and the same distance much farther out, for a glow and for the
//! calm a figure stands in. Baking one mark takes a millisecond or two, so a
//! [`Baker`] makes one at a time and nobody drops a frame over it.

use crate::{
    field::{render_glyph, signed_distance, stamp},
    marks::Mark,
};
use std::borrow::Cow;
use swash::{CacheKey, FontRef, scale::ScaleContext, shape::ShapeContext};

/// The marks of this crate's own drawing: the coin's two and the planar
/// die's two (`art/baylee/dice/marks.svg`).
pub const SIGNS: &[u8] = include_bytes!("BayleeDice.ttf");

/// The first private code of [`SIGNS`], in the order won, lost, planeswalk,
/// chaos.
const FIRST_SIGN: u32 = 0xe980;

/// The first private code of the upkeep dice's font.
const FIRST_UPKEEP: u32 = 0xe900;

/// Cells in a row.
pub const COLUMNS: usize = 8;

/// How far the near distance reaches either way, in cells.
pub const NEAR: f32 = 0.0415;

/// How far the wide distance reaches either way, in cells.
pub const WIDE: f32 = 0.25;

/// A picture of marks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Sheet {
    /// Every number, the coin's marks and the planar die's.
    Plain,
    /// The upkeep dice's eight.
    Upkeep,
}

impl Sheet {
    /// Its marks, in the order of their cells.
    #[must_use]
    pub fn marks(self) -> Vec<Mark> {
        match self {
            Self::Plain => (0..=20)
                .map(Mark::Number)
                .chain([6, 9].map(Mark::Underlined))
                .chain((0..10).map(Mark::Tens))
                .chain([Mark::Won, Mark::Lost, Mark::Planeswalk, Mark::Chaos])
                .collect(),
            Self::Upkeep => (0..8).map(Mark::Upkeep).collect(),
        }
    }

    /// Where `mark` lies in it.
    #[must_use]
    pub fn cell(self, mark: Mark) -> u8 {
        self.marks()
            .iter()
            .position(|&m| m == mark)
            .unwrap_or_default() as u8
    }

    /// How many rows of cells it has.
    #[must_use]
    pub fn rows(self) -> usize {
        self.marks().len().div_ceil(COLUMNS)
    }

    /// Texels along a cell. The upkeep marks are drawings with fine lines,
    /// and theirs is a small sheet.
    #[must_use]
    pub const fn texels(self) -> usize {
        match self {
            Self::Plain => 128,
            Self::Upkeep => 192,
        }
    }
}

/// A baked sheet: two bytes a texel, near and wide, 0.5 on the outline and
/// more inside.
#[derive(Clone, Debug)]
pub struct Baked {
    /// Texels across.
    pub width: usize,
    /// Texels down.
    pub height: usize,
    /// Row by row.
    pub texels: Vec<u8>,
}

/// A font that is kept from one mark to the next.
struct Face {
    bytes: Cow<'static, [u8]>,
    offset: u32,
    key: CacheKey,
}

impl Face {
    fn new(bytes: Cow<'static, [u8]>) -> Option<Self> {
        let font = FontRef::from_index(&bytes, 0)?;
        let (offset, key) = (font.offset, font.key);
        Some(Self { bytes, offset, key })
    }

    fn font(&self) -> FontRef<'_> {
        FontRef {
            data: &self.bytes,
            offset: self.offset,
            key: self.key,
        }
    }
}

/// Bakes a sheet, a mark at a time.
pub struct Baker {
    sheet: Sheet,
    numbers: Face,
    drawings: Face,
    left: std::vec::IntoIter<Mark>,
    cell: usize,
    baked: Baked,
    scale: ScaleContext,
    shape: ShapeContext,
}

impl Baker {
    /// Begins `sheet` with the figures of the font `numbers` and the
    /// drawings of `drawings` ([`SIGNS`], or the upkeep dice's own font).
    /// `None` where one of them is no font.
    #[must_use]
    pub fn new(
        sheet: Sheet,
        numbers: impl Into<Cow<'static, [u8]>>,
        drawings: impl Into<Cow<'static, [u8]>>,
    ) -> Option<Self> {
        let (width, height) = (COLUMNS * sheet.texels(), sheet.rows() * sheet.texels());
        Some(Self {
            sheet,
            numbers: Face::new(numbers.into())?,
            drawings: Face::new(drawings.into())?,
            left: sheet.marks().into_iter(),
            cell: 0,
            baked: Baked {
                width,
                height,
                texels: vec![0; width * height * 2],
            },
            scale: ScaleContext::new(),
            shape: ShapeContext::new(),
        })
    }

    /// Bakes the next mark; `false` once there is none left.
    pub fn step(&mut self) -> bool {
        let Some(mark) = self.left.next() else {
            return false;
        };
        let side = self.sheet.texels() * 2;
        let mut mask = vec![false; side * side];
        match mark {
            Mark::Number(n) => self.figures(&mut mask, side, &n.to_string(), false),
            Mark::Underlined(n) => self.figures(&mut mask, side, &n.to_string(), true),
            Mark::Tens(n) => self.figures(&mut mask, side, &format!("{n}0"), false),
            Mark::Won => self.drawing(&mut mask, side, FIRST_SIGN),
            Mark::Lost => self.drawing(&mut mask, side, FIRST_SIGN + 1),
            Mark::Planeswalk => self.drawing(&mut mask, side, FIRST_SIGN + 2),
            Mark::Chaos => self.drawing(&mut mask, side, FIRST_SIGN + 3),
            Mark::Upkeep(k) => self.drawing(&mut mask, side, FIRST_UPKEEP + u32::from(k)),
        }
        self.write(&signed_distance(&mask, side), side);
        self.cell += 1;
        self.left.len() > 0
    }

    /// The picture, whole once [`Self::step`] has said so.
    #[must_use]
    pub fn finish(self) -> Baked {
        self.baked
    }

    /// A drawing fills its em square, the baseline 13/16 down it, as the
    /// font's maker leaves it (`art/baylee/upkeep-dice/font`).
    fn drawing(&mut self, mask: &mut [bool], side: usize, code: u32) {
        let font = self.drawings.font();
        let id = font.charmap().map(code);
        let Some(glyph) = render_glyph(&mut self.scale, font, id, side as f32) else {
            return;
        };
        let at = glyph.placement;
        stamp(
            mask,
            side,
            &glyph.data,
            at.width as usize,
            at.height as usize,
            at.left,
            (side * 13 / 16) as i32 - at.top,
        );
    }

    /// Figures, all of one height, in the middle of the cell. A line under
    /// them says which way up they are.
    fn figures(&mut self, mask: &mut [bool], side: usize, text: &str, line: bool) {
        let cell = side as f32;
        // Drawn once at a size that is easy to measure, then to fit: as high
        // as one figure may be, or as wide as two.
        let trial = self.lay(text, cell * 0.5);
        let ink = Ink::of(&trial);
        let (high, wide) = (ink.height() as f32, ink.width() as f32);
        let tall = if line { 0.60 } else { 0.68 };
        let size = cell * 0.5 * (cell * tall / high).min(cell * 0.84 / wide);
        let set = self.lay(text, size);
        let ink = Ink::of(&set);
        let (gap, bar) = ((cell * 0.055) as i32, (cell * 0.062) as i32);
        let below = if line { gap + bar } else { 0 };
        let left = (side as i32 - ink.width()) / 2 - ink.left;
        let top = (side as i32 - ink.height() - below) / 2 - ink.top;
        for glyph in &set {
            stamp(
                mask,
                side,
                &glyph.mask,
                glyph.size[0],
                glyph.size[1],
                glyph.at[0] + left,
                glyph.at[1] + top,
            );
        }
        if line {
            let foot = ink.bottom + top + gap;
            let (from, to) = (ink.left + left, ink.right + left);
            for y in foot..foot + bar {
                for x in from..to {
                    mask[y as usize * side + x as usize] = true;
                }
            }
        }
    }

    /// Shapes `text` with lining figures: this font's own default is
    /// oldstyle ones, whose 3, 4, 5, 7 and 9 hang below the line.
    fn lay(&mut self, text: &str, size: f32) -> Vec<Laid> {
        let font = self.numbers.font();
        let mut set = Vec::new();
        let mut pen = 0.0_f32;
        let mut shaper = self
            .shape
            .builder(font)
            .size(size)
            .features([("lnum", 1_u16)])
            .build();
        shaper.add_str(text);
        let mut glyphs = Vec::new();
        shaper.shape_with(|cluster| {
            for glyph in cluster.glyphs {
                glyphs.push((glyph.id, pen + glyph.x));
                pen += glyph.advance;
            }
        });
        for (id, x) in glyphs {
            if let Some(image) = render_glyph(&mut self.scale, font, id, size) {
                let place = image.placement;
                set.push(Laid {
                    at: [x.round() as i32 + place.left, -place.top],
                    size: [place.width as usize, place.height as usize],
                    mask: image.data,
                });
            }
        }
        set
    }

    fn write(&mut self, field: &[f32], side: usize) {
        let texels = self.sheet.texels();
        let (column, row) = (self.cell % COLUMNS, self.cell / COLUMNS);
        for y in 0..texels {
            for x in 0..texels {
                let at = 2 * (side * y + x);
                let sum = field[at] + field[at + 1] + field[at + side] + field[at + side + 1];
                // Texels of the doubled mask to cells; inside is positive.
                let distance = -sum * 0.25 / side as f32;
                let byte = |reach: f32| {
                    ((0.5 + 0.5 * distance / reach) * 255.0)
                        .round()
                        .clamp(0.0, 255.0) as u8
                };
                let to = 2 * ((row * texels + y) * self.baked.width + column * texels + x);
                self.baked.texels[to] = byte(NEAR);
                self.baked.texels[to + 1] = byte(WIDE);
            }
        }
    }
}

/// A rasterised glyph, placed on the line.
struct Laid {
    at: [i32; 2],
    size: [usize; 2],
    mask: Vec<u8>,
}

/// The box round what is drawn.
struct Ink {
    left: i32,
    right: i32,
    top: i32,
    bottom: i32,
}

impl Ink {
    fn of(set: &[Laid]) -> Self {
        let edge = |of: fn(&Laid) -> i32| set.iter().map(of);
        Self {
            left: edge(|g| g.at[0]).min().unwrap_or_default(),
            right: edge(|g| g.at[0] + g.size[0] as i32).max().unwrap_or(1),
            top: edge(|g| g.at[1]).min().unwrap_or_default(),
            bottom: edge(|g| g.at[1] + g.size[1] as i32).max().unwrap_or(1),
        }
    }

    fn width(&self) -> i32 {
        (self.right - self.left).max(1)
    }

    fn height(&self) -> i32 {
        (self.bottom - self.top).max(1)
    }
}

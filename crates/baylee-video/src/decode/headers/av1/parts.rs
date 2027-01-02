//! What a picture of AV1 says about its tiles, its quality and everything
//! that is done to it afterwards (§5.9.11 to §5.9.29).

use super::{SLOTS, Sequence};
use crate::{Error, bits::Bits, decode::headers::foreign};

/// Tiles that stand side by side, and below each other, at most (annex A.3).
const MOST_TILES: u32 = 64;
/// A factor of one in the numbers that describe a camera's movement.
const ONE: i32 = 1 << 16;

/// How a camera moved since an earlier picture.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Movement {
    /// Not at all, along, turned and scaled, or any other way.
    pub kind: u8,
    pub by: [i32; 6],
}

impl Default for Movement {
    fn default() -> Self {
        Self {
            kind: 0,
            by: [0, 0, ONE, 0, 0, ONE],
        }
    }
}

/// What differs by the part of a picture a block belongs to: which of eight
/// things, and how much.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Parts {
    pub known: [u8; 8],
    pub by: [[i16; 8]; 8],
}

/// Parts of a picture that stand for themselves, in the largest blocks.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Grid {
    pub wide: Vec<u32>,
    pub high: Vec<u32>,
    /// Bits that the number of a part takes, and bytes that its length takes.
    pub bits: u32,
    pub bytes: u32,
    /// The one whose statistics go on.
    pub goes_on: u32,
}

/// How much is lost where.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Quality {
    pub base: u8,
    /// Of brightness, and of both colours: the first coefficient, and the
    /// others.
    pub bright: i8,
    pub blue: (i8, i8),
    pub red: (i8, i8),
    /// Weights of the coefficients.
    pub weights: Option<[u8; 3]>,
    /// Blocks have their own, in steps of this power of two.
    pub own: Option<u8>,
}

/// What smooths the edges of blocks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Edges {
    /// Upright and level ones of brightness, and both colours.
    pub levels: [u8; 4],
    pub sharp: u8,
    pub differ: bool,
    pub changed: bool,
    pub by_picture: [i8; SLOTS],
    pub by_kind: [i8; 2],
    /// Blocks have their own, in steps of this power of two, and for each
    /// direction and colour.
    pub own: Option<(u8, bool)>,
}

/// What takes ringing away.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Ringing {
    /// Less 3.
    pub damping: u8,
    /// How many ways there are, as a power of two.
    pub bits: u8,
    /// Of brightness and colour: how strong along an edge (0 to 15), and across
    /// (0 to 3, where 3 means 4).
    pub bright: [(u8, u8); 8],
    pub colour: [(u8, u8); 8],
}

/// What a picture says about its parts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[allow(clippy::struct_excessive_bools)]
pub struct Divided {
    pub on: bool,
    pub map: bool,
    pub from_before: bool,
    pub changed: bool,
    pub parts: Parts,
}

impl Bits<'_> {
    /// A number with a sign, of `count` bits with it (§4.10.6).
    pub(super) fn signed(&mut self, count: u32) -> Result<i32, Error> {
        let value = self.take(count)?.cast_signed();
        Ok(value << (32 - count) >> (32 - count))
    }

    /// A number below `count` (§4.10.7).
    pub(super) fn below(&mut self, count: u32) -> Result<u32, Error> {
        let wide = 32 - count.leading_zeros();
        let short = (1 << wide) - count;
        let value = self.take(wide - 1)?;
        if value < short {
            return Ok(value);
        }
        Ok((value << 1) - short + self.take(1)?)
    }

    /// A difference in quality (§5.9.13).
    pub(super) fn change(&mut self) -> Result<i8, Error> {
        Ok(if self.flag()? {
            self.signed(7)? as i8
        } else {
            0
        })
    }

    /// A flag that only stands there if `written`.
    pub(super) fn flag_if(&mut self, written: bool) -> Result<bool, Error> {
        Ok(written && self.flag()?)
    }
}

/// The smallest power of two by which `of` is at least `target`.
fn power(of: u32, target: u32) -> u32 {
    (0..32)
        .find(|by| u64::from(of) << by >= u64::from(target))
        .unwrap_or(0)
}

impl Grid {
    /// §5.9.15.
    pub(super) fn read(bits: &mut Bits<'_>, sequence: &Sequence) -> Result<Self, Error> {
        let shift = if sequence.large { 7 } else { 6 };
        let blocks = |pixels: u32| pixels.div_ceil(8).div_ceil(1 << (shift - 3));
        let all = (blocks(sequence.size.0), blocks(sequence.size.1));
        let widest = 4096 >> shift;
        let most = (4096 * 2304) >> (2 * shift);
        let least_columns = power(widest, all.0);
        let least = least_columns.max(power(most, all.0 * all.1));
        let more = |bits: &mut Bits<'_>, mut at: u32, most: u32| {
            while at < most && bits.flag()? {
                at += 1;
            }
            Ok::<_, Error>(at)
        };
        let evenly = |all: u32, by: u32| {
            let each = (all + (1 << by) - 1) >> by;
            (0..all.div_ceil(each))
                .map(|at| each.min(all - at * each))
                .collect::<Vec<_>>()
        };
        let (wide, high, columns, rows);
        if bits.flag()? {
            columns = more(bits, least_columns, power(1, all.0.min(MOST_TILES)))?;
            wide = evenly(all.0, columns);
            let first = least.saturating_sub(columns);
            rows = more(bits, first, power(1, all.1.min(MOST_TILES)))?;
            high = evenly(all.1, rows);
        } else {
            wide = each(bits, all.0, widest)?;
            let area = (all.0 * all.1) >> if least > 0 { least + 1 } else { 0 };
            let highest = (area / wide.iter().max().unwrap_or(&1)).max(1);
            high = each(bits, all.1, highest)?;
            (columns, rows) = (power(1, wide.len() as u32), power(1, high.len() as u32));
        }
        let mut grid = Self {
            wide,
            high,
            bits: columns + rows,
            bytes: 0,
            goes_on: 0,
        };
        if grid.bits > 0 {
            grid.goes_on = bits.take(grid.bits)?;
            grid.bytes = bits.take(2)? + 1;
        }
        if grid.goes_on as usize >= grid.len() {
            return foreign("tiles");
        }
        Ok(grid)
    }

    pub(super) fn len(&self) -> usize {
        self.wide.len() * self.high.len()
    }
}

/// Parts of any size up to `most` that make up `all`.
fn each(bits: &mut Bits<'_>, all: u32, most: u32) -> Result<Vec<u32>, Error> {
    let mut parts = Vec::new();
    let mut left = all;
    while left > 0 {
        if parts.len() == MOST_TILES as usize {
            return foreign("tiles");
        }
        let part = bits.below(left.min(most))? + 1;
        parts.push(part);
        left -= part;
    }
    Ok(parts)
}

impl Quality {
    /// §5.9.12.
    pub(super) fn read(bits: &mut Bits<'_>, apart: bool) -> Result<Self, Error> {
        let base = bits.take(8)? as u8;
        let bright = bits.change()?;
        let apart_here = bits.flag_if(apart)?;
        let blue = (bits.change()?, bits.change()?);
        let red = if apart_here {
            (bits.change()?, bits.change()?)
        } else {
            blue
        };
        let weights = if bits.flag()? {
            let (bright, blue) = (bits.take(4)? as u8, bits.take(4)? as u8);
            let red = if apart { bits.take(4)? as u8 } else { blue };
            Some([bright, blue, red])
        } else {
            None
        };
        Ok(Self {
            base,
            bright,
            blue,
            red,
            weights,
            own: None,
        })
    }

    /// Whether a part that is `by` better or worse loses nothing.
    pub(super) fn lossless(&self, by: i16) -> bool {
        (i16::from(self.base) + by).clamp(0, 255) == 0
            && (self.bright, self.blue, self.red) == (0, (0, 0), (0, 0))
    }
}

impl Divided {
    /// §5.9.14. `before` is what the one had whose state goes on.
    pub(super) fn read(bits: &mut Bits<'_>, before: Option<Parts>) -> Result<Self, Error> {
        // Bits of each thing, whether it has a sign, and the most it may be.
        const THINGS: [(u32, bool, i32); 8] = [
            (8, true, 255),
            (6, true, 63),
            (6, true, 63),
            (6, true, 63),
            (6, true, 63),
            (3, false, 7),
            (0, false, 0),
            (0, false, 0),
        ];
        let mut all = Self {
            on: bits.flag()?,
            ..Self::default()
        };
        if !all.on {
            return Ok(all);
        }
        (all.map, all.changed) = (true, true);
        if let Some(before) = before {
            all.parts = before;
            all.map = bits.flag()?;
            all.from_before = bits.flag_if(all.map)?;
            all.changed = bits.flag()?;
        }
        if all.changed {
            all.parts = Parts::default();
            for (known, values) in all.parts.known.iter_mut().zip(&mut all.parts.by) {
                for (at, ((count, sign, most), to)) in THINGS.iter().zip(values).enumerate() {
                    if bits.flag()? {
                        *known |= 1 << at;
                        let value = if *sign {
                            bits.signed(count + 1)?
                        } else {
                            bits.take(*count)?.cast_signed()
                        };
                        *to = value.clamp(-most, *most) as i16;
                    }
                }
            }
        }
        Ok(all)
    }
}

impl Edges {
    /// §5.9.11, after what blocks have of their own.
    pub(super) fn read(&mut self, bits: &mut Bits<'_>) -> Result<(), Error> {
        self.levels[0] = bits.take(6)? as u8;
        self.levels[1] = bits.take(6)? as u8;
        if self.levels != [0; 4] {
            self.levels[2] = bits.take(6)? as u8;
            self.levels[3] = bits.take(6)? as u8;
        }
        self.sharp = bits.take(3)? as u8;
        self.differ = bits.flag()?;
        self.changed = bits.flag_if(self.differ)?;
        if self.changed {
            for by in self.by_picture.iter_mut().chain(&mut self.by_kind) {
                if bits.flag()? {
                    *by = bits.signed(7)? as i8;
                }
            }
        }
        Ok(())
    }
}

impl Ringing {
    /// §5.9.19.
    pub(super) fn read(bits: &mut Bits<'_>) -> Result<Self, Error> {
        let mut all = Self {
            damping: bits.take(2)? as u8,
            bits: bits.take(2)? as u8,
            ..Self::default()
        };
        for at in 0..1 << all.bits {
            all.bright[at] = (bits.take(4)? as u8, bits.take(2)? as u8);
            all.colour[at] = (bits.take(4)? as u8, bits.take(2)? as u8);
        }
        Ok(all)
    }
}

/// How each colour is restored, and the side of a unit as a power of two
/// (§5.9.20).
pub(super) fn restoring(bits: &mut Bits<'_>, large: bool) -> Result<([u8; 3], [u8; 3]), Error> {
    // As they are written: not, each unit its own way, by Wiener, by itself.
    const WAYS: [u8; 4] = [0, 3, 1, 2];
    let mut ways = [0; 3];
    for way in &mut ways {
        *way = WAYS[bits.take(2)? as usize];
    }
    let mut units = [8; 3];
    if ways != [0; 3] {
        let first = bits.flag()?;
        let shift = if large {
            1 + u8::from(first)
        } else {
            u8::from(first) + u8::from(bits.flag_if(first)?)
        };
        let smaller = bits.flag_if(ways[1..] != [0; 2])?;
        let side = 6 + shift;
        units = [side, side - u8::from(smaller), side - u8::from(smaller)];
    }
    Ok((ways, units))
}

impl Movement {
    /// §5.9.24. `before` is how it moved in the one whose state goes on.
    pub(super) fn read(bits: &mut Bits<'_>, before: &Self, fine: bool) -> Result<Self, Error> {
        let mut all = Self::default();
        if !bits.flag()? {
            return Ok(all);
        }
        let turned = bits.flag()?;
        all.kind = match turned || bits.flag()? {
            true if turned => 2,
            true => 1,
            false => 3,
        };
        if all.kind >= 2 {
            all.by[2] = before.number(bits, 2, 12, 15)?;
            all.by[3] = before.number(bits, 3, 12, 15)?;
            if all.kind == 3 {
                all.by[4] = before.number(bits, 4, 12, 15)?;
                all.by[5] = before.number(bits, 5, 12, 15)?;
            } else {
                (all.by[4], all.by[5]) = (-all.by[3], all.by[2]);
            }
        }
        let (size, fraction) = match all.kind {
            1 => (9 - u32::from(!fine), 3 - u32::from(!fine)),
            _ => (12, 6),
        };
        all.by[0] = before.number(bits, 0, size, fraction)?;
        all.by[1] = before.number(bits, 1, size, fraction)?;
        Ok(all)
    }

    /// §5.9.25: number `at`, of `size` bits, `fraction` of them behind the
    /// point, told by how far it is from what it was before.
    fn number(
        &self,
        bits: &mut Bits<'_>,
        at: usize,
        size: u32,
        fraction: u32,
    ) -> Result<i32, Error> {
        let down = 16 - fraction;
        let (round, sub) = if at % 3 == 2 {
            (ONE, 1 << fraction)
        } else {
            (0, 0)
        };
        let most = 1i32 << size;
        // What was before is at most 2^13 in these steps.
        let near = ((self.by[at] >> down) - sub + most).cast_unsigned();
        let count = (2 * most + 1).cast_unsigned();
        let way = nearby(bits, count)?;
        let value = if near << 1 <= count {
            around(near, way)
        } else {
            count - 1 - around(count - 1 - near, way)
        };
        Ok(((value.cast_signed() - most) << down) + round)
    }
}

/// A number below `count` that is small as a rule (§5.9.28).
fn nearby(bits: &mut Bits<'_>, count: u32) -> Result<u32, Error> {
    let (mut from, mut wide, mut first) = (0, 3, true);
    loop {
        let size = 1 << wide;
        if count <= from + 3 * size {
            return Ok(from + bits.below(count - from)?);
        }
        if !bits.flag()? {
            return Ok(from + bits.take(wide)?);
        }
        from += size;
        wide += u32::from(!first);
        first = false;
    }
}

/// The number that is `way` steps away from `near`, up and down by turns
/// (§5.9.29).
fn around(near: u32, way: u32) -> u32 {
    if way > 2 * near {
        way
    } else if way % 2 == 1 {
        near - way.div_ceil(2)
    } else {
        near + way / 2
    }
}

//! H.265, main and main 10: §7.3 and §8.3 of ITU-T H.265.
//!
//! Every piece of a picture repeats what it needs, so only the first one is
//! read, and only as far as the list of pictures that are kept.

use super::{PLACES, foreign, signed, upto};
use crate::{
    Error,
    bits::{Bits, unescaped},
    file::MOST_SIDE,
    stream::{Told, told},
};

/// Earlier pictures that are kept at most, beside the one that is made.
const MOST_KEPT: usize = 15;
/// Lists of them that a stream may name once for all its pictures.
const MOST_SETS: u32 = 64;

/// What the sequence's header says.
#[derive(Clone, Debug, PartialEq, Eq)]
#[allow(clippy::struct_excessive_bools)]
pub(in crate::decode) struct Sequence {
    id: u32,
    /// Pixels in a line and lines, with what is cut off.
    pub size: (u32, u32),
    pub deep: bool,
    /// Bits of a picture's number that are written, less 4.
    pub number_bits: u32,
    /// Pictures that are held, less the one that is made.
    pub held: u32,
    /// The side of the smallest block, as a power of two, less 3, and how
    /// many larger ones there are.
    pub blocks: (u32, u32),
    /// The same of the smallest transform, less 2.
    pub transforms: (u32, u32),
    /// How often a block's transform is divided: between pictures, and inside
    /// one.
    pub depths: (u32, u32),
    /// Weights of the coefficients, if there are any.
    pub weights: Option<Weights>,
    pub uneven: bool,
    pub offsets: bool,
    pub plain: Option<Plain>,
    sets: Vec<Set>,
    /// Pictures that stay for longer: how their numbers end, and whether this
    /// one needs them.
    long: Vec<(u32, bool)>,
    pub has_long: bool,
    pub motion: bool,
    pub smooth: bool,
    pub told: Option<Told>,
}

/// Blocks that are written as they are.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(in crate::decode) struct Plain {
    /// Bits of brightness and of colour, less 1.
    pub bits: (u32, u32),
    /// The smallest side, as a power of two, less 3, and how many larger ones.
    pub blocks: (u32, u32),
    pub unfiltered: bool,
}

/// What the pictures' header says.
#[derive(Clone, Debug, PartialEq, Eq)]
#[allow(clippy::struct_excessive_bools)]
pub(in crate::decode) struct Pictures {
    id: u32,
    pub dependent: bool,
    pub output: bool,
    pub extra: u32,
    pub signs: bool,
    pub tables: bool,
    /// Earlier pictures a block may choose from, less 1, in both lists.
    pub choices: (u32, u32),
    /// The quality to start with, less 26.
    pub quality: i32,
    pub only_inside: bool,
    pub skips: bool,
    /// How far blocks may be divided that have a quality of their own.
    pub qualities: Option<u32>,
    pub colours: (i32, i32),
    pub colours_change: bool,
    pub weighted: (bool, bool),
    pub lossless: bool,
    pub tiles: Option<Tiles>,
    pub rows: bool,
    pub across_slices: bool,
    pub edges_change: bool,
    pub edges_off: bool,
    pub edges: (i32, i32),
    pub weights: Option<Weights>,
    pub lists_change: bool,
    pub merges: u32,
    pub extended: bool,
}

/// Parts of a picture that stand for themselves.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::decode) struct Tiles {
    /// How wide and how high each is, in the largest blocks.
    pub wide: Vec<u32>,
    pub high: Vec<u32>,
    pub even: bool,
    pub across: bool,
}

/// Weights of the coefficients, in the order they are written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::decode) struct Weights {
    pub four: [[u8; 16]; 6],
    pub eight: [[u8; 64]; 6],
    pub sixteen: [[u8; 64]; 6],
    pub large: [[u8; 64]; 2],
    /// The first one of each of the last two.
    pub sixteen_first: [u8; 6],
    pub large_first: [u8; 2],
}

/// Pictures that are kept: how far their numbers are away, and whether this
/// one needs them. Those before it, and those after it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Set {
    before: Vec<(i32, bool)>,
    after: Vec<(i32, bool)>,
}

/// An earlier picture that is kept.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::decode) struct Kept {
    /// Where it lies.
    pub place: u8,
    pub number: i32,
    pub long: bool,
}

/// What one picture needs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::decode) struct Picture {
    /// Where it is put.
    pub place: u8,
    pub number: i32,
    /// Reading can start with it, and nothing before it is ever needed.
    pub starts: bool,
    pub clears: bool,
    /// Bits that its own list of pictures takes, and how many pictures the one
    /// has that it is written after.
    pub list_bits: u32,
    pub list_from: u32,
    /// All that are kept for it or for later ones.
    pub kept: Vec<Kept>,
    /// Those it needs, as places in `kept`: before it, after it, and those
    /// that stay for longer.
    pub before: Vec<u8>,
    pub after: Vec<u8>,
    pub long: Vec<u8>,
}

/// The stream as far as it was read.
pub(in crate::decode) struct Stream {
    pub sequence: Sequence,
    pub pictures: Pictures,
    kept: Vec<Kept>,
    /// The number of the last one that later numbers count from.
    last: i32,
    /// Nothing was read yet.
    fresh: bool,
}

/// The order a list of weights has if none is written (table 7-6).
const INSIDE: [u8; 64] = [
    16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 17, 16, 17, 16, 17, 18, 17, 18, 18, 17, 18, 21, 19, 20,
    21, 20, 19, 21, 24, 22, 22, 24, 24, 22, 22, 24, 25, 25, 27, 30, 27, 25, 25, 29, 31, 35, 35, 31,
    29, 36, 41, 44, 41, 36, 47, 54, 54, 47, 65, 70, 65, 88, 88, 115,
];
const BETWEEN: [u8; 64] = [
    16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 17, 17, 17, 17, 17, 18, 18, 18, 18, 18, 18, 20, 20, 20,
    20, 20, 20, 20, 24, 24, 24, 24, 24, 24, 24, 24, 25, 25, 25, 25, 25, 25, 25, 28, 28, 28, 28, 28,
    28, 33, 33, 33, 33, 33, 41, 41, 41, 41, 54, 54, 54, 71, 71, 91,
];

impl Default for Weights {
    fn default() -> Self {
        let (i, b) = (INSIDE, BETWEEN);
        Self {
            four: [[16; 16]; 6],
            eight: [i, i, i, b, b, b],
            sixteen: [i, i, i, b, b, b],
            large: [i, b],
            sixteen_first: [16; 6],
            large_first: [16; 2],
        }
    }
}

impl Weights {
    /// §7.3.4.
    fn read(bits: &mut Bits<'_>) -> Result<Self, Error> {
        let mut all = Self::default();
        for at in 0..6 {
            one(bits, &mut all.four, None, at)?;
        }
        for at in 0..6 {
            one(bits, &mut all.eight, None, at)?;
        }
        for at in 0..6 {
            one(bits, &mut all.sixteen, Some(&mut all.sixteen_first), at)?;
        }
        for at in 0..2 {
            one(bits, &mut all.large, Some(&mut all.large_first), at)?;
        }
        Ok(all)
    }
}

/// List `at`, which so far is as if none was written.
fn one<const LEN: usize>(
    bits: &mut Bits<'_>,
    lists: &mut [[u8; LEN]],
    first: Option<&mut [u8]>,
    at: usize,
) -> Result<(), Error> {
    if !bits.flag()? {
        // The same as one before it, or as if none was written.
        let back = upto(bits, at as u32, "weights")? as usize;
        if back > 0 {
            lists[at] = lists[at - back];
            if let Some(first) = first {
                first[at] = first[at - back];
            }
        }
        return Ok(());
    }
    let mut next = 8;
    if let Some(first) = first {
        next = 8 + signed(bits, -7, 247, "weights")?;
        first[at] = next as u8;
    }
    for weight in &mut lists[at] {
        next = (next + signed(bits, -128, 127, "weights")?).rem_euclid(256);
        if next == 0 {
            return foreign("weights");
        }
        *weight = next as u8;
    }
    Ok(())
}

impl Set {
    fn len(&self) -> usize {
        self.before.len() + self.after.len()
    }

    /// §7.3.7. `known` are those before it, and `loose` says that it stands in
    /// a picture and not in the sequence's header. Returns how many pictures
    /// the one has that it is written after as well.
    fn read(bits: &mut Bits<'_>, known: &[Self], loose: bool) -> Result<(Self, u32), Error> {
        let mut set = Self::default();
        let mut from = 0;
        if !known.is_empty() && bits.flag()? {
            let most = known.len() as u32 - 1;
            let back = if loose { upto(bits, most, "list")? } else { 0 };
            let of = &known[known.len() - 1 - back as usize];
            from = of.len() as u32;
            let down = bits.flag()?;
            let by = upto(bits, 0x7FFF, "list")? as i32 + 1;
            let by = if down { -by } else { by };
            // Of each, whether this picture needs it, and whether it stays.
            let mut all = Vec::with_capacity(of.len() + 1);
            for _ in 0..=of.len() {
                let needed = bits.flag()?;
                all.push((needed, needed || bits.flag()?));
            }
            let (itself, before) = (all[of.len()], of.before.len());
            let stays =
                |(far, (needed, stays)): (i32, (bool, bool))| stays.then_some((far + by, needed));
            let firsts = || of.before.iter().zip(&all).map(|(one, how)| (one.0, *how));
            let lasts = || {
                let all = &all[before..];
                of.after.iter().zip(all).map(|(one, how)| (one.0, *how))
            };
            // (7-61) and (7-62).
            let middle = || std::iter::once((0, itself));
            set.before = (lasts().rev().chain(middle()).chain(firsts()))
                .filter_map(stays)
                .filter(|(far, _)| *far < 0)
                .collect();
            set.after = (firsts().rev().chain(middle()).chain(lasts()))
                .filter_map(stays)
                .filter(|(far, _)| *far > 0)
                .collect();
        } else {
            let counts = [upto(bits, 16, "list")?, upto(bits, 16, "list")?];
            for (count, sign, to) in [
                (counts[0], -1, &mut set.before),
                (counts[1], 1, &mut set.after),
            ] {
                let mut far = 0;
                for _ in 0..count {
                    far += sign * (upto(bits, 0x7FFF, "list")? as i32 + 1);
                    to.push((far, bits.flag()?));
                }
            }
        }
        if set.len() > MOST_KEPT {
            return foreign("list");
        }
        Ok((set, from))
    }
}

impl Sequence {
    /// §7.3.2.2.1, up to where no more is needed.
    #[allow(clippy::too_many_lines)]
    fn read(set: &[u8]) -> Result<Self, Error> {
        let plain = unescaped(set.get(2..).ok_or(Error::Short)?);
        let bits = &mut Bits::new(&plain);
        bits.skip(4)?;
        let layers = bits.take(3)? as usize;
        bits.skip(1)?;
        // Which profile, or which ones can read it as well.
        bits.skip(3)?;
        let profile = bits.take(5)?;
        let fits = bits.take(32)?;
        // Main, and main with ten bits.
        if !matches!(profile, 1 | 2) && fits & 0x6000_0000 == 0 {
            return foreign("profile");
        }
        bits.skip(56)?;
        let mut skipped = 0;
        if layers > 0 {
            for at in 0..8 {
                let (own, level) = (bits.flag()?, bits.flag()?);
                if at < layers {
                    skipped += usize::from(own) * 88 + usize::from(level) * 8;
                }
            }
        }
        bits.skip(skipped)?;
        let id = upto(bits, 15, "sequence")?;
        if bits.golomb()? != 1 {
            return foreign("chroma");
        }
        // What fills the last blocks.
        let most = MOST_SIDE + 64;
        let size = (upto(bits, most, "size")?, upto(bits, most, "size")?);
        if bits.flag()? {
            let (left, _) = (bits.golomb()?, bits.golomb()?);
            let (top, _) = (bits.golomb()?, bits.golomb()?);
            if (left, top) != (0, 0) {
                return foreign("edges");
            }
        }
        let depth = bits.golomb()?;
        if depth != bits.golomb()? || !matches!(depth, 0 | 2) {
            return foreign("depth");
        }
        let number_bits = upto(bits, 12, "number")?;
        let every = bits.flag()?;
        let mut held = 0;
        for _ in if every { 0 } else { layers }..=layers {
            held = upto(bits, MOST_KEPT as u32, "pictures")?;
            bits.golomb()?;
            bits.golomb()?;
        }
        let blocks = (upto(bits, 3, "blocks")?, upto(bits, 3, "blocks")?);
        let transforms = (upto(bits, 3, "blocks")?, upto(bits, 3, "blocks")?);
        let largest = blocks.0 + blocks.1 + 3;
        if !(4..=6).contains(&largest)
            || transforms.0 + 2 >= blocks.0 + 3
            || transforms.0 + transforms.1 + 2 > largest.min(5)
            || size.0 == 0
            || size.1 == 0
            || !size.0.is_multiple_of(8 << blocks.0)
            || !size.1.is_multiple_of(8 << blocks.0)
        {
            return foreign("blocks");
        }
        let depths = (upto(bits, 4, "blocks")?, upto(bits, 4, "blocks")?);
        let weights = if bits.flag()? {
            Some(if bits.flag()? {
                Weights::read(bits)?
            } else {
                Weights::default()
            })
        } else {
            None
        };
        let (uneven, offsets) = (bits.flag()?, bits.flag()?);
        let plain = if bits.flag()? {
            let plain = Plain {
                bits: (bits.take(4)?, bits.take(4)?),
                blocks: (upto(bits, 2, "blocks")?, upto(bits, 2, "blocks")?),
                unfiltered: bits.flag()?,
            };
            let most = 7 + depth;
            if plain.bits.0 > most
                || plain.bits.1 > most
                || plain.blocks.0 + plain.blocks.1 + 3 > largest.min(5)
            {
                return foreign("blocks");
            }
            Some(plain)
        } else {
            None
        };
        let count = upto(bits, MOST_SETS, "lists")?;
        let mut sets = Vec::new();
        for _ in 0..count {
            sets.push(Set::read(bits, &sets, false)?.0);
        }
        let has_long = bits.flag()?;
        let mut long = Vec::new();
        if has_long {
            for _ in 0..upto(bits, 32, "lists")? {
                long.push((bits.take(number_bits + 4)?, bits.flag()?));
            }
        }
        Ok(Self {
            id,
            size,
            deep: depth == 2,
            number_bits,
            held,
            blocks,
            transforms,
            depths,
            weights,
            uneven,
            offsets,
            plain,
            sets,
            long,
            has_long,
            motion: bits.flag()?,
            smooth: bits.flag()?,
            // No picture needs it to be decoded.
            told: told(bits).unwrap_or_default(),
        })
    }

    /// How many short lists of pictures its header has, and how many that stay
    /// for longer.
    pub(in crate::decode) fn lists(&self) -> (usize, usize) {
        (self.sets.len(), self.long.len())
    }

    /// The picture in the largest blocks.
    fn blocks(&self) -> (u32, u32) {
        let side = 8 << (self.blocks.0 + self.blocks.1);
        (self.size.0.div_ceil(side), self.size.1.div_ceil(side))
    }
}

/// How `all` blocks are divided into `count` parts of one size (6-3, 6-4).
fn evenly(all: u32, count: u32) -> Vec<u32> {
    (0..count)
        .map(|at| (at + 1) * all / count - at * all / count)
        .collect()
}

/// The sizes of `count` parts, the last of which has what is left.
fn each(bits: &mut Bits<'_>, all: u32, count: u32) -> Result<Vec<u32>, Error> {
    let mut left = all;
    let mut parts = Vec::new();
    for _ in 1..count {
        let part = upto(bits, all, "tiles")? + 1;
        left = left.checked_sub(part).ok_or(Error::Foreign("tiles"))?;
        parts.push(part);
    }
    if left == 0 {
        return foreign("tiles");
    }
    parts.push(left);
    Ok(parts)
}

impl Pictures {
    /// §7.3.2.3.1, up to where no more is needed.
    fn read(set: &[u8], of: &Sequence) -> Result<Self, Error> {
        let plain = unescaped(set.get(2..).ok_or(Error::Short)?);
        let bits = &mut Bits::new(&plain);
        let id = upto(bits, 63, "pictures")?;
        if bits.golomb()? != of.id {
            return foreign("sequence");
        }
        let (dependent, output) = (bits.flag()?, bits.flag()?);
        let extra = bits.take(3)?;
        let (signs, tables) = (bits.flag()?, bits.flag()?);
        let choices = (upto(bits, 14, "lists")?, upto(bits, 14, "lists")?);
        let quality = signed(bits, -38, 25, "quality")?;
        let (only_inside, skips) = (bits.flag()?, bits.flag()?);
        let qualities = if bits.flag()? {
            Some(upto(bits, of.blocks.1, "quality")?)
        } else {
            None
        };
        let colours = (
            signed(bits, -12, 12, "quality")?,
            signed(bits, -12, 12, "quality")?,
        );
        let colours_change = bits.flag()?;
        let weighted = (bits.flag()?, bits.flag()?);
        let lossless = bits.flag()?;
        let (tiled, rows) = (bits.flag()?, bits.flag()?);
        let tiles = if tiled {
            let all = of.blocks();
            let most = |most: u32, all: u32| (most - 1).min(all - 1);
            // As many as the highest level allows.
            let wide = upto(bits, most(20, all.0), "tiles")? + 1;
            let high = upto(bits, most(22, all.1), "tiles")? + 1;
            let even = bits.flag()?;
            let (wide, high) = if even {
                (evenly(all.0, wide), evenly(all.1, high))
            } else {
                (each(bits, all.0, wide)?, each(bits, all.1, high)?)
            };
            Some(Tiles {
                wide,
                high,
                even,
                across: bits.flag()?,
            })
        } else {
            None
        };
        let across_slices = bits.flag()?;
        let (mut edges_change, mut edges_off, mut edges) = (false, false, (0, 0));
        if bits.flag()? {
            (edges_change, edges_off) = (bits.flag()?, bits.flag()?);
            if !edges_off {
                edges = (signed(bits, -6, 6, "edges")?, signed(bits, -6, 6, "edges")?);
            }
        }
        let weights = if bits.flag()? {
            Some(Weights::read(bits)?)
        } else {
            None
        };
        Ok(Self {
            id,
            dependent,
            output,
            extra,
            signs,
            tables,
            choices,
            quality,
            only_inside,
            skips,
            qualities,
            colours,
            colours_change,
            weighted,
            lossless,
            tiles,
            rows,
            across_slices,
            edges_change,
            edges_off,
            edges,
            weights,
            lists_change: bits.flag()?,
            merges: upto(bits, 4, "blocks")?,
            extended: bits.flag()?,
        })
    }
}

/// What the first piece of a picture says.
struct Head {
    kind: u8,
    /// How its number ends.
    number: u32,
    set: Set,
    list_bits: u32,
    list_from: u32,
    /// Those that stay for longer: the number or how it ends, whether that is
    /// all of it, and whether this one needs it.
    long: Vec<(Far, bool)>,
}

/// How a picture is found that stays for longer.
enum Far {
    /// By how its number ends.
    Ends(u32),
    /// By how often that ending came since, as well.
    Since(u32, u32),
}

impl Head {
    /// §7.3.6.1, up to the lists of pictures.
    fn read(unit: &[u8], sequence: &Sequence, pictures: &Pictures) -> Result<Self, Error> {
        // All of it fits into the first bytes.
        let plain = unescaped(&unit[..unit.len().min(1024)]);
        let bits = &mut Bits::new(plain.get(2..).ok_or(Error::Short)?);
        let kind = plain[0] >> 1 & 63;
        if !bits.flag()? {
            return foreign("first piece");
        }
        if (16..=23).contains(&kind) {
            bits.skip(1)?;
        }
        if bits.golomb()? != pictures.id {
            return foreign("pictures");
        }
        bits.skip(pictures.extra as usize)?;
        upto(bits, 2, "piece")?;
        if pictures.output {
            bits.skip(1)?;
        }
        let mut head = Self {
            kind,
            number: 0,
            set: Set::default(),
            list_bits: 0,
            list_from: 0,
            long: Vec::new(),
        };
        if (19..=20).contains(&kind) {
            return Ok(head);
        }
        head.number = bits.take(sequence.number_bits + 4)?;
        let sets = &sequence.sets;
        if bits.flag()? {
            let count = sets.len() as u32;
            let at = bits.take(wide(count))? as usize;
            head.set = sets.get(at).ok_or(Error::Foreign("list"))?.clone();
        } else {
            let from = bits.at();
            (head.set, head.list_from) = Set::read(bits, sets, true)?;
            head.list_bits = (bits.at() - from) as u32;
        }
        if sequence.has_long {
            let known = sequence.long.len() as u32;
            let named = if known > 0 {
                upto(bits, known, "list")?
            } else {
                0
            };
            let count = named + upto(bits, MOST_KEPT as u32, "list")?;
            let mut since = 0;
            for at in 0..count {
                let (ends, needed) = if at < named {
                    let at = bits.take(wide(known))? as usize;
                    *sequence.long.get(at).ok_or(Error::Foreign("list"))?
                } else {
                    (bits.take(sequence.number_bits + 4)?, bits.flag()?)
                };
                // Each counts on from the one before, in both parts.
                if at == 0 || at == named {
                    since = 0;
                }
                let far = if bits.flag()? {
                    since += upto(bits, 1 << 24, "list")?;
                    Far::Since(ends, since)
                } else {
                    Far::Ends(ends)
                };
                head.long.push((far, needed));
            }
        }
        if head.set.len() + head.long.len() > MOST_KEPT {
            return foreign("list");
        }
        Ok(head)
    }

    /// Whether reading can start with it.
    fn starts(&self) -> bool {
        (16..=23).contains(&self.kind)
    }
}

/// Bits that a number below `count` takes.
const fn wide(count: u32) -> u32 {
    if count < 2 {
        0
    } else {
        32 - (count - 1).leading_zeros()
    }
}

impl Stream {
    /// For the headers of a file or a call, without start codes.
    pub(in crate::decode) fn new(sets: &[Vec<u8>; 3]) -> Result<Self, Error> {
        let sequence = Sequence::read(&sets[1])?;
        let pictures = Pictures::read(&sets[2], &sequence)?;
        Ok(Self {
            sequence,
            pictures,
            kept: Vec::new(),
            last: 0,
            fresh: true,
        })
    }

    /// Forgets every picture. The next one is one to start with.
    pub(in crate::decode) fn reset(&mut self) {
        self.kept.clear();
        self.fresh = true;
    }

    /// What the picture needs that begins with this piece. It counts as made
    /// from here on.
    pub(in crate::decode) fn next(&mut self, piece: &[u8]) -> Result<Picture, Error> {
        let head = Head::read(piece, &self.sequence, &self.pictures)?;
        let starts = head.starts();
        if self.fresh && !starts {
            return foreign("no start");
        }
        let (idle, clears) = (self.fresh, (19..=20).contains(&head.kind));
        // Nothing before it is needed: a new start, or a cut.
        let anew = starts && (idle || head.kind <= 20);
        let all = 1i64 << (self.sequence.number_bits + 4);
        // §8.3.1.
        let number = {
            let (ends, last) = (i64::from(head.number), i64::from(self.last));
            let was = last.rem_euclid(all);
            let round = last - was;
            let round = if anew {
                0
            } else if ends < was && was - ends >= all / 2 {
                round + all
            } else if ends > was && ends - was > all / 2 {
                round - all
            } else {
                round
            };
            i32::try_from(round + ends).map_err(|_| Error::Limit)?
        };
        if anew {
            self.kept.clear();
        }
        let mut picture = Picture {
            place: 0,
            number,
            starts,
            clears,
            list_bits: head.list_bits,
            list_from: head.list_from,
            kept: Vec::new(),
            before: Vec::new(),
            after: Vec::new(),
            long: Vec::new(),
        };
        self.choose(&head, all, &mut picture)?;
        self.kept.clone_from(&picture.kept);
        picture.place = (0..PLACES)
            .find(|place| self.kept.iter().all(|kept| kept.place != *place))
            .ok_or(Error::Limit)?;
        self.kept.push(Kept {
            place: picture.place,
            number,
            long: false,
        });
        self.fresh = false;
        // Not one that others could do without, or that goes with a start.
        let second = piece.get(1).ok_or(Error::Short)? & 7;
        if second == 1 && !matches!(head.kind, 0 | 2 | 4 | 6..=10 | 12 | 14) {
            self.last = number;
        }
        Ok(picture)
    }

    /// §8.3.2: which pictures stay, and which of them this one needs.
    fn choose(&self, head: &Head, all: i64, picture: &mut Picture) -> Result<(), Error> {
        let number = i64::from(picture.number);
        let mut stay = |kept: Option<&Kept>, long: bool, to: Option<&mut Vec<u8>>| {
            let Some(kept) = kept else {
                // One that is only kept for later may be gone.
                return to.map_or(Ok(()), |_| foreign("a picture that is not there"));
            };
            if picture.kept.iter().any(|other| other.place == kept.place) {
                return foreign("a picture twice");
            }
            if let Some(to) = to {
                to.push(picture.kept.len() as u8);
            }
            picture.kept.push(Kept { long, ..*kept });
            Ok(())
        };
        let (mut before, mut after, mut long) = (Vec::new(), Vec::new(), Vec::new());
        let short = |far: i32| {
            self.kept
                .iter()
                .find(|kept| !kept.long && i64::from(kept.number) == number + i64::from(far))
        };
        for (far, needed) in &head.set.before {
            stay(short(*far), false, needed.then_some(&mut before))?;
        }
        for (far, needed) in &head.set.after {
            stay(short(*far), false, needed.then_some(&mut after))?;
        }
        for (far, needed) in &head.long {
            let found = self.kept.iter().find(|kept| {
                let kept = i64::from(kept.number);
                match *far {
                    Far::Ends(ends) => kept.rem_euclid(all) == i64::from(ends),
                    Far::Since(ends, since) => {
                        let round = number - number.rem_euclid(all) - i64::from(since) * all;
                        kept == round + i64::from(ends)
                    }
                }
            });
            stay(found, true, needed.then_some(&mut long))?;
        }
        if [&before, &after, &long].iter().any(|list| list.len() > 8) {
            return foreign("list");
        }
        (picture.before, picture.after, picture.long) = (before, after, long);
        Ok(())
    }
}

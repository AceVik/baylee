//! What an encoder puts out, and what of it goes into a file.
//!
//! An encoder adds its name, its settings and what it measured. Only the
//! pictures themselves and the headers needed to read them are kept, in one
//! order. So a picture that comes from a file is held against what would be
//! kept of it, and has to be the same.
#![forbid(unsafe_code)]

use crate::{
    Error,
    bits::{Bits, unescaped},
};

/// How the pictures are coded.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Codec {
    /// AV1, main profile.
    Av1,
    /// H.265, main or main 10.
    H265,
    /// H.264, baseline to high.
    H264,
}

/// The headers that come before the first picture.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Setup {
    /// The sequence header, as an OBU with its size.
    Av1(Vec<u8>),
    /// The video, sequence and picture parameter sets.
    H265([Vec<u8>; 3]),
    /// The sequence and picture parameter sets.
    H264([Vec<u8>; 2]),
}

/// What the headers say about every picture.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Shape {
    /// Visible pixels in a line, and lines.
    pub size: (u32, u32),
    /// Ten bits for each sample rather than eight.
    pub deep: bool,
    /// What the file's own record repeats from the headers, for AV1 the
    /// profile, level and tier, for the others the profile's bytes.
    pub(crate) profile: [u8; 12],
}

/// The largest parameter set or sequence header.
const MOST_HEADER: usize = 1024;
/// The pieces one picture may be cut into.
const MOST_PIECES: usize = 512;

impl Setup {
    /// Which codec they belong to.
    #[must_use]
    pub fn codec(&self) -> Codec {
        match self {
            Self::Av1(_) => Codec::Av1,
            Self::H265(_) => Codec::H265,
            Self::H264(_) => Codec::H264,
        }
    }

    /// The headers at the start of an encoder's first picture: OBUs for AV1,
    /// units behind start codes for the others.
    ///
    /// # Errors
    /// One is missing, or it is not one of ours.
    pub fn find(codec: Codec, first: &[u8]) -> Result<Self, Error> {
        let set = |kind: u8| {
            units(first)
                .find(|unit| sort(codec, unit) == Some(Kind::Set(kind)))
                .map(<[u8]>::to_vec)
                .ok_or(Error::Foreign("headers"))
        };
        let setup = match codec {
            Codec::Av1 => {
                let mut rest = first;
                loop {
                    let (kind, body) = obu(&mut rest)?.ok_or(Error::Foreign("headers"))?;
                    if kind == SEQUENCE {
                        let mut kept = Vec::new();
                        keep(&mut kept, kind, body);
                        break Self::Av1(kept);
                    }
                }
            }
            Codec::H265 => Self::H265([set(32)?, set(33)?, set(34)?]),
            Codec::H264 => Self::H264([set(7)?, set(8)?]),
        };
        setup.shape()?;
        Ok(setup)
    }

    /// What they say.
    ///
    /// # Errors
    /// They are damaged, or describe what no video of ours is.
    pub fn shape(&self) -> Result<Shape, Error> {
        match self {
            Self::Av1(header) => {
                let mut rest = header.as_slice();
                let (kind, body) = obu(&mut rest)?.ok_or(Error::Short)?;
                let mut again = Vec::new();
                keep(&mut again, kind, body);
                if kind != SEQUENCE || &again != header || header.len() > MOST_HEADER {
                    return Err(Error::Foreign("sequence header"));
                }
                sequence(body)
            }
            Self::H265(sets) => {
                for (set, kind) in sets.iter().zip([32, 33, 34]) {
                    header(Codec::H265, set, kind)?;
                }
                h265(&sets[1])
            }
            Self::H264(sets) => {
                for (set, kind) in sets.iter().zip([7, 8]) {
                    header(Codec::H264, set, kind)?;
                }
                h264(&sets[0])
            }
        }
    }

    /// An encoder's picture as it goes into a file, and whether reading can
    /// start with it.
    ///
    /// # Errors
    /// It is damaged or empty, or its headers are not these.
    pub fn picture(&self, coded: &[u8]) -> Result<(Vec<u8>, bool), Error> {
        let mut out = Vec::with_capacity(coded.len());
        let key = match self {
            Self::Av1(header) => temporal_unit(header, coded, &mut out)?,
            Self::H265(_) | Self::H264(_) => {
                let mut key = None;
                for unit in units(coded) {
                    match sort(self.codec(), unit) {
                        Some(Kind::Picture(starts)) => {
                            if self.begins(unit) != key.is_none() {
                                return Err(Error::Foreign("two pictures in one"));
                            }
                            if key.replace(starts).is_some_and(|was| was != starts) {
                                return Err(Error::Foreign("mixed picture"));
                            }
                            let len = u32::try_from(unit.len()).map_err(|_| Error::Limit)?;
                            out.extend(len.to_be_bytes());
                            out.extend(unit);
                        }
                        Some(Kind::Set(_)) if !self.holds(unit) => {
                            return Err(Error::Foreign("changed headers"));
                        }
                        Some(Kind::Set(_) | Kind::Aside) => (),
                        None => return Err(Error::Foreign("unit")),
                    }
                }
                key.ok_or(Error::Foreign("no picture"))?
            }
        };
        Ok((out, key))
    }

    /// Whether `kept`, a picture of a file, is what [`Self::picture`] keeps,
    /// and whether reading can start with it.
    ///
    /// # Errors
    /// It is anything else.
    pub fn check(&self, kept: &[u8]) -> Result<bool, Error> {
        if let Self::Av1(header) = self {
            let mut again = Vec::with_capacity(kept.len());
            let key = temporal_unit(header, kept, &mut again)?;
            return if again == kept {
                Ok(key)
            } else {
                Err(Error::Foreign("picture"))
            };
        }
        let mut rest = kept;
        let mut key = None;
        let mut pieces = 0;
        while !rest.is_empty() {
            let (len, after) = rest.split_first_chunk::<4>().ok_or(Error::Short)?;
            let len = u32::from_be_bytes(*len) as usize;
            let unit = after.get(..len).ok_or(Error::Short)?;
            rest = &after[len..];
            pieces += 1;
            let Some(Kind::Picture(starts)) = sort(self.codec(), unit) else {
                return Err(Error::Foreign("unit"));
            };
            if self.begins(unit) != key.is_none() {
                return Err(Error::Foreign("two pictures in one"));
            }
            if key.replace(starts).is_some_and(|was| was != starts) || pieces > MOST_PIECES {
                return Err(Error::Foreign("picture"));
            }
            // A reader with start codes must find the same units.
            if unit.windows(3).any(|w| w[..2] == [0, 0] && w[2] < 3) || unit.ends_with(&[0]) {
                return Err(Error::Foreign("start code"));
            }
        }
        key.ok_or(Error::Foreign("no picture"))
    }

    /// Whether reading can start with `kept`, a picture that [`Self::check`]
    /// has found to be one.
    pub(crate) fn starts(&self, kept: &[u8]) -> bool {
        if let Self::Av1(_) = self {
            let mut rest = kept;
            // show_existing_frame, frame_type, show_frame
            return obu(&mut rest)
                .ok()
                .flatten()
                .and_then(|(_, body)| body.first())
                .is_some_and(|head| head >> 4 == 1);
        }
        kept.get(4..)
            .and_then(|unit| sort(self.codec(), unit))
            .is_some_and(|kind| kind == Kind::Picture(true))
    }

    fn holds(&self, unit: &[u8]) -> bool {
        match self {
            Self::Av1(_) => false,
            Self::H265(sets) => sets.iter().any(|set| set == unit),
            Self::H264(sets) => sets.iter().any(|set| set == unit),
        }
    }

    /// Whether this piece is the first of its picture: one bit says so, or a
    /// number that is written as one bit if it is none.
    fn begins(&self, unit: &[u8]) -> bool {
        let at = if self.codec() == Codec::H265 { 2 } else { 1 };
        unit.get(at).is_some_and(|byte| byte & 0x80 != 0)
    }
}

/// What a unit behind a start code is.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    /// A piece of a picture. Reading can start with it, or not.
    Picture(bool),
    Set(u8),
    /// Remarks, and marks between pictures.
    Aside,
}

fn sort(codec: Codec, unit: &[u8]) -> Option<Kind> {
    let &[first, second, ..] = unit else {
        return None;
    };
    if first & 0x80 != 0 {
        return None;
    }
    if codec == Codec::H264 {
        return Some(match first & 31 {
            1 => Kind::Picture(false),
            5 => Kind::Picture(true),
            kind @ (7 | 8) => Kind::Set(kind),
            6 | 9..=12 => Kind::Aside,
            _ => return None,
        });
    }
    // One layer, and a time level of its own.
    if first & 1 != 0 || second >> 3 != 0 || second % 8 == 0 {
        return None;
    }
    Some(match first >> 1 & 63 {
        0..=9 => Kind::Picture(false),
        16..=21 => Kind::Picture(true),
        kind @ 32..=34 => Kind::Set(kind),
        35..=40 => Kind::Aside,
        _ => return None,
    })
}

/// A parameter set of this kind that a reader with start codes can find.
fn header(codec: Codec, set: &[u8], kind: u8) -> Result<(), Error> {
    if set.len() > MOST_HEADER
        || sort(codec, set) != Some(Kind::Set(kind))
        || set.windows(3).any(|w| w[..2] == [0, 0] && w[2] < 3)
        || set.ends_with(&[0])
    {
        return Err(Error::Foreign("parameter set"));
    }
    Ok(())
}

/// The units behind start codes, without the zeros around them.
fn units(stream: &[u8]) -> impl Iterator<Item = &[u8]> {
    let mut rest = stream;
    std::iter::from_fn(move || {
        loop {
            let start = find_code(rest)? + 3;
            let after = &rest[start..];
            let end = find_code(after).unwrap_or(after.len());
            rest = &after[end..];
            let unit = &after[..end];
            let zeros = unit.iter().rev().take_while(|&&byte| byte == 0).count();
            let unit = &unit[..unit.len() - zeros];
            if !unit.is_empty() {
                return Some(unit);
            }
        }
    })
}

pub(crate) fn find_code(bytes: &[u8]) -> Option<usize> {
    bytes.windows(3).position(|w| w == [0, 0, 1])
}

pub(crate) const SEQUENCE: u8 = 1;
pub(crate) const DELIMITER: u8 = 2;
const FRAME_HEADER: u8 = 3;
const TILES: u8 = 4;
const METADATA: u8 = 5;
const FRAME: u8 = 6;
pub(crate) const PADDING: u8 = 15;

/// The next OBU of `rest`: its type and body.
pub(crate) fn obu<'a>(rest: &mut &'a [u8]) -> Result<Option<(u8, &'a [u8])>, Error> {
    let Some((&head, mut after)) = rest.split_first() else {
        return Ok(None);
    };
    // No reserved bits and no layers, and always a size.
    if head & 0b1000_0111 != 0b10 {
        return Err(Error::Foreign("OBU header"));
    }
    let mut len = 0usize;
    for at in 0..4 {
        let (&byte, more) = after.split_first().ok_or(Error::Short)?;
        after = more;
        len |= usize::from(byte & 127) << (at * 7);
        if byte < 128 {
            let body = after.get(..len).ok_or(Error::Short)?;
            *rest = &after[len..];
            return Ok(Some((head >> 3, body)));
        }
    }
    Err(Error::Limit)
}

fn keep(out: &mut Vec<u8>, kind: u8, body: &[u8]) {
    out.push(kind << 3 | 2);
    let mut len = body.len();
    while len > 127 {
        out.push(u8::try_from(len & 127).unwrap_or_default() | 128);
        len >>= 7;
    }
    out.push(u8::try_from(len).unwrap_or_default());
    out.extend(body);
}

fn temporal_unit(header: &[u8], coded: &[u8], out: &mut Vec<u8>) -> Result<bool, Error> {
    let mut rest = coded;
    let mut key = None;
    let mut shown = false;
    let mut pieces = 0;
    while let Some((kind, body)) = obu(&mut rest)? {
        pieces += 1;
        if pieces > MOST_PIECES {
            return Err(Error::Limit);
        }
        match kind {
            SEQUENCE => {
                let at = out.len();
                keep(out, kind, body);
                if out[at..] != *header {
                    return Err(Error::Foreign("changed headers"));
                }
            }
            FRAME_HEADER | FRAME => {
                // Others only see what comes before the one that is shown.
                if shown {
                    return Err(Error::Foreign("two pictures in one"));
                }
                // show_existing_frame, frame_type, show_frame
                let head = body.first().ok_or(Error::Short)? >> 4;
                shown = head & 0b1001 != 0;
                key = key.or(Some(head == 1));
                keep(out, kind, body);
            }
            TILES => {
                if key.is_none() {
                    return Err(Error::Foreign("tiles without a picture"));
                }
                keep(out, kind, body);
            }
            DELIMITER | METADATA | PADDING => (),
            _ => return Err(Error::Foreign("OBU")),
        }
    }
    key.filter(|_| shown).ok_or(Error::Foreign("no picture"))
}

/// AV1 §5.5: everything up to the colours.
fn sequence(body: &[u8]) -> Result<Shape, Error> {
    let bits = &mut Bits::new(body);
    let foreign = |what| Err(Error::Foreign(what));
    // Main profile, not a still picture, no short header.
    if bits.take(5)? != 0 {
        return foreign("profile");
    }
    if bits.flag()? {
        bits.skip(64)?;
        if bits.flag()? {
            bits.golomb()?;
        }
        if bits.flag()? {
            return foreign("decoder model");
        }
    }
    let delay = bits.flag()?;
    if bits.take(5)? != 0 || bits.take(12)? != 0 {
        return foreign("layers");
    }
    let level = bits.take(5)?;
    let tier = level > 7 && bits.flag()?;
    if delay && bits.flag()? {
        bits.skip(4)?;
    }
    let (wide, high) = (bits.take(4)? + 1, bits.take(4)? + 1);
    let size = (bits.take(wide)? + 1, bits.take(high)? + 1);
    if bits.flag()? {
        bits.skip(7)?;
    }
    // Large blocks, filtered intra, edge filter, inter-intra, masks, warps
    // and two filters.
    bits.skip(7)?;
    let order = bits.flag()?;
    if order {
        bits.skip(2)?;
    }
    let screen = bits.flag()? || bits.flag()?;
    if screen && !bits.flag()? {
        bits.skip(1)?;
    }
    if order {
        bits.skip(3)?;
    }
    // Scaling inside the codec, CDEF, restoration.
    bits.skip(3)?;
    let deep = bits.flag()?;
    if bits.flag()? {
        return foreign("grey");
    }
    if bits.flag()? {
        for _ in 0..3 {
            if !matches!(bits.take(8)?, 1 | 2) {
                return foreign("colours");
            }
        }
    }
    if bits.flag()? {
        return foreign("full range");
    }
    let site = bits.take(2)?;
    let mut profile = [0; 12];
    profile[0] = 0x81;
    profile[1] = u8::try_from(level).unwrap_or_default();
    profile[2] = u8::from(tier) << 7
        | u8::from(deep) << 6
        // 4:2:0
        | 0b1100
        | u8::try_from(site).unwrap_or_default();
    Ok(Shape {
        size,
        deep,
        profile,
    })
}

/// H.265 §7.3.2.2.1: everything up to the depth.
fn h265(set: &[u8]) -> Result<Shape, Error> {
    let plain = unescaped(set.get(2..).ok_or(Error::Short)?);
    let bits = &mut Bits::new(&plain);
    bits.skip(4)?;
    let layers = bits.take(3)? as usize;
    bits.skip(1)?;
    let mut profile = [0; 12];
    for byte in &mut profile {
        *byte = u8::try_from(bits.take(8)?).unwrap_or_default();
    }
    if layers > 0 {
        let mut skipped = 0;
        for at in 0..8 {
            let (own, level) = (bits.flag()?, bits.flag()?);
            if at < layers {
                skipped += usize::from(own) * 88 + usize::from(level) * 8;
            }
        }
        bits.skip(skipped)?;
    }
    bits.golomb()?;
    if bits.golomb()? != 1 {
        return Err(Error::Foreign("chroma"));
    }
    let (wide, high) = (bits.golomb()?, bits.golomb()?);
    let cut = if bits.flag()? { cut(bits)? } else { (0, 0) };
    let depth = bits.golomb()?;
    if depth != bits.golomb()? || !matches!(depth, 0 | 2) {
        return Err(Error::Foreign("depth"));
    }
    Ok(Shape {
        size: within(wide, high, cut)?,
        deep: depth == 2,
        profile,
    })
}

/// H.264 §7.3.2.1.1: everything up to the size.
fn h264(set: &[u8]) -> Result<Shape, Error> {
    let plain = unescaped(set.get(1..).ok_or(Error::Short)?);
    h264_in(&mut Bits::new(&plain))
}

fn h264_in(bits: &mut Bits<'_>) -> Result<Shape, Error> {
    let mut profile = [0; 12];
    for byte in &mut profile[..3] {
        *byte = u8::try_from(bits.take(8)?).unwrap_or_default();
    }
    bits.golomb()?;
    match profile[0] {
        66 | 77 => (),
        100 => {
            let plain = bits.golomb()? == 1 && bits.golomb()? == 0 && bits.golomb()? == 0;
            if !plain || bits.take(2)? != 0 {
                return Err(Error::Foreign("depth"));
            }
        }
        _ => return Err(Error::Foreign("profile")),
    }
    bits.golomb()?;
    match bits.golomb()? {
        0 => {
            bits.golomb()?;
        }
        2 => (),
        _ => return Err(Error::Foreign("picture order")),
    }
    bits.golomb()?;
    bits.skip(1)?;
    let side = |blocks: u32| (blocks + 1).checked_mul(16).ok_or(Error::Limit);
    let (wide, high) = (side(bits.golomb()?)?, side(bits.golomb()?)?);
    if !bits.flag()? {
        return Err(Error::Foreign("half pictures"));
    }
    bits.skip(1)?;
    let cut = if bits.flag()? { cut(bits)? } else { (0, 0) };
    Ok(Shape {
        size: within(wide, high, cut)?,
        deep: false,
        profile,
    })
}

/// What the headers say about colours, in numbers that all codecs share.
#[cfg(any(windows, test, feature = "measure"))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Told {
    /// How light becomes a number, and how the three numbers of a pixel stand
    /// for red, green and blue. 2 says nothing.
    pub light: u32,
    pub matrix: u32,
    /// Black is 0 and not 16.
    pub full: bool,
}

#[cfg(any(windows, test))]
impl Setup {
    /// None where they say nothing.
    pub(crate) fn told(&self) -> Option<Told> {
        match self {
            Self::Av1(_) | Self::H265(_) => crate::decode::told(self),
            Self::H264(sets) => {
                let plain = unescaped(sets[0].get(1..)?);
                let bits = &mut Bits::new(&plain);
                h264_in(bits).ok()?;
                told(bits).ok()?
            }
        }
    }
}

/// The beginning of H.264 §E.1.1 and H.265 §E.2.1, which is the same.
#[cfg(any(windows, test, feature = "measure"))]
pub(crate) fn told(bits: &mut Bits<'_>) -> Result<Option<Told>, Error> {
    if !bits.flag()? {
        return Ok(None);
    }
    // The shape of a pixel, and whether an edge may be cut off.
    if bits.flag()? && bits.take(8)? == 255 {
        bits.skip(32)?;
    }
    if bits.flag()? {
        bits.skip(1)?;
    }
    if !bits.flag()? {
        return Ok(None);
    }
    bits.skip(3)?;
    let full = bits.flag()?;
    let [_, light, matrix] = if bits.flag()? {
        [bits.take(8)?, bits.take(8)?, bits.take(8)?]
    } else {
        [2; 3]
    };
    Ok(Some(Told {
        light,
        matrix,
        full,
    }))
}

/// What the codec's blocks hold beyond the picture, in both directions.
fn cut(bits: &mut Bits<'_>) -> Result<(u32, u32), Error> {
    let mut sides = [0; 4];
    for side in &mut sides {
        *side = bits.golomb()?;
        if *side > 64 {
            return Err(Error::Foreign("edges"));
        }
    }
    Ok(((sides[0] + sides[1]) * 2, (sides[2] + sides[3]) * 2))
}

fn within(wide: u32, high: u32, cut: (u32, u32)) -> Result<(u32, u32), Error> {
    wide.checked_sub(cut.0)
        .zip(high.checked_sub(cut.1))
        .ok_or(Error::Foreign("edges"))
}

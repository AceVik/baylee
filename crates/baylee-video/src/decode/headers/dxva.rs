//! What a card under Windows wants to know about a picture: the structures of
//! DirectX Video Acceleration for H.265 and AV1, and the coded data beside
//! them.
//!
//! They lie in memory without gaps, the lowest byte first, so they are written
//! here field after field. The names beside the fields are those of Microsoft's
//! papers.

use super::{av1, foreign, h265};
use crate::Error;

/// A picture to make.
#[derive(Debug, PartialEq, Eq)]
pub(in crate::decode) struct Work {
    /// Where it goes.
    pub place: u8,
    /// What its headers say.
    pub about: Vec<u8>,
    /// Weights of the coefficients, if the card cannot know them.
    pub weights: Option<Vec<u8>>,
    /// The coded data, and where its pieces are in there.
    pub coded: Vec<u8>,
    pub pieces: Vec<u8>,
}

/// What a card has to do for a piece of a file or a call.
#[derive(Debug, PartialEq, Eq)]
pub(in crate::decode) enum Job {
    Make(Work),
    /// The picture at this place is the one that is shown.
    Show(u8),
}

/// The coded data's length is a multiple of this.
const STEP: usize = 128;
/// No picture, and no weights.
const NONE: u8 = 0xFF;

#[derive(Default)]
struct Fields(Vec<u8>);

impl Fields {
    fn byte(&mut self, value: u8) {
        self.0.push(value);
    }

    fn bytes(&mut self, all: impl IntoIterator<Item = u8>) {
        self.0.extend(all);
    }

    fn signed(&mut self, value: i8) {
        self.0.extend(value.to_le_bytes());
    }

    fn short(&mut self, value: u16) {
        self.0.extend(value.to_le_bytes());
    }

    fn long(&mut self, value: u32) {
        self.0.extend(value.to_le_bytes());
    }

    /// Numbers of a few bits in a field of `LEN` bytes, the lowest first.
    fn bits<const LEN: usize>(&mut self, all: &[(u32, u32)]) {
        let (mut field, mut at) = (0, 0);
        for (value, wide) in all {
            debug_assert_eq!(value >> wide, 0, "{wide} bits");
            field |= value << at;
            at += wide;
        }
        debug_assert!(at as usize <= LEN * 8);
        self.0.extend(&field.to_le_bytes()[..LEN]);
    }
}

/// A flag as a number of one bit.
fn flag(on: bool) -> (u32, u32) {
    (u32::from(on), 1)
}

/// Fills the coded data up with zeros, and says how many.
fn fill(coded: &mut Vec<u8>) -> usize {
    let len = coded.len();
    coded.resize(len.next_multiple_of(STEP), 0);
    coded.len() - len
}

/// One picture of H.265, as units behind their lengths. `number` tells it
/// apart from the others.
pub(in crate::decode) fn h265(
    stream: &mut h265::Stream,
    picture: &[u8],
    number: u32,
) -> Result<Vec<Job>, Error> {
    let (mut coded, mut pieces) = (Vec::with_capacity(picture.len() + STEP), Vec::new());
    let (mut first, mut rest) = (None, picture);
    while let Some((len, after)) = rest.split_first_chunk::<4>() {
        let len = u32::from_be_bytes(*len) as usize;
        let (unit, after) = after.split_at_checked(len).ok_or(Error::Short)?;
        rest = after;
        // What only tells about the picture is not for the card.
        if unit.first().ok_or(Error::Short)? >> 1 & 63 >= 32 {
            continue;
        }
        if first.is_none() {
            first = Some(stream.next(unit)?);
        } else if unit.get(2).ok_or(Error::Short)? >> 7 == 1 {
            return foreign("two pictures in one");
        }
        pieces.push((coded.len(), len + 3));
        coded.extend([0, 0, 1]);
        coded.extend(unit);
    }
    let picture = first.ok_or(Error::Foreign("no picture"))?;
    let filled = fill(&mut coded);
    if let Some((_, len)) = pieces.last_mut() {
        *len += filled;
    }
    // DXVA_Slice_HEVC_Short
    let mut list = Fields::default();
    for (at, len) in pieces {
        list.long(at as u32);
        list.long(len as u32);
        list.short(0);
    }
    let (sequence, pictures) = (&stream.sequence, &stream.pictures);
    let weights = sequence.weights.as_ref();
    let weights = weights.map(|own| weigh(pictures.weights.as_ref().unwrap_or(own)));
    let place = picture.place;
    let about = about_h265(sequence, pictures, &picture, number);
    Ok(vec![
        Job::Make(Work {
            place,
            about,
            weights,
            coded,
            pieces: list.0,
        }),
        Job::Show(place),
    ])
}

/// `DXVA_Qmatrix_HEVC`.
fn weigh(all: &h265::Weights) -> Vec<u8> {
    let mut out = Fields::default();
    out.bytes(all.four.iter().flatten().copied());
    out.bytes(all.eight.iter().flatten().copied());
    out.bytes(all.sixteen.iter().flatten().copied());
    out.bytes(all.large.iter().flatten().copied());
    out.bytes(all.sixteen_first);
    out.bytes(all.large_first);
    out.0
}

/// `DXVA_PicParams_HEVC`.
#[allow(clippy::too_many_lines)]
fn about_h265(
    sequence: &h265::Sequence,
    pictures: &h265::Pictures,
    picture: &h265::Picture,
    number: u32,
) -> Vec<u8> {
    let mut out = Fields::default();
    let least = 8 << sequence.blocks.0;
    out.short((sequence.size.0 / least) as u16);
    out.short((sequence.size.1 / least) as u16);
    let depth = if sequence.deep { 2 } else { 0 };
    // chroma_format_idc, separate_colour_plane_flag, both depths,
    // log2_max_pic_order_cnt_lsb_minus4; what follows are promises.
    out.bits::<2>(&[
        (1, 2),
        (0, 1),
        (depth, 3),
        (depth, 3),
        (sequence.number_bits, 4),
    ]);
    out.byte(picture.place);
    out.byte(sequence.held as u8);
    out.byte(sequence.blocks.0 as u8);
    out.byte(sequence.blocks.1 as u8);
    out.byte(sequence.transforms.0 as u8);
    out.byte(sequence.transforms.1 as u8);
    out.byte(sequence.depths.0 as u8);
    out.byte(sequence.depths.1 as u8);
    let lists = sequence.lists();
    out.byte(lists.0 as u8);
    out.byte(lists.1 as u8);
    out.byte(pictures.choices.0 as u8);
    out.byte(pictures.choices.1 as u8);
    out.signed(pictures.quality as i8);
    out.byte(picture.list_from as u8);
    out.short(picture.list_bits as u16);
    out.short(0);
    let plain = sequence.plain.unwrap_or_default();
    // dwCodingParamToolFlags
    out.bits::<4>(&[
        flag(sequence.weights.is_some()),
        flag(sequence.uneven),
        flag(sequence.offsets),
        flag(sequence.plain.is_some()),
        (plain.bits.0, 4),
        (plain.bits.1, 4),
        (plain.blocks.0, 2),
        (plain.blocks.1, 2),
        flag(plain.unfiltered),
        flag(sequence.has_long),
        flag(sequence.motion),
        flag(sequence.smooth),
        flag(pictures.dependent),
        flag(pictures.output),
        (pictures.extra, 3),
        flag(pictures.signs),
        flag(pictures.tables),
    ]);
    let tiles = pictures.tiles.as_ref();
    // dwCodingSettingPicturePropertyFlags
    out.bits::<4>(&[
        flag(pictures.only_inside),
        flag(pictures.skips),
        flag(pictures.qualities.is_some()),
        flag(pictures.colours_change),
        flag(pictures.weighted.0),
        flag(pictures.weighted.1),
        flag(pictures.lossless),
        flag(tiles.is_some()),
        flag(pictures.rows),
        flag(tiles.is_none_or(|tiles| tiles.even)),
        flag(tiles.is_some_and(|tiles| tiles.across)),
        flag(pictures.across_slices),
        flag(pictures.edges_change),
        flag(pictures.edges_off),
        flag(pictures.lists_change),
        flag(pictures.extended),
        flag(picture.starts),
        flag(picture.clears),
        // Pictures of ours have no others inside.
        flag(picture.starts),
    ]);
    out.signed(pictures.colours.0 as i8);
    out.signed(pictures.colours.1 as i8);
    let (wide, high) = tiles.map_or((&[][..], &[][..]), |tiles| (&tiles.wide, &tiles.high));
    out.byte(wide.len().saturating_sub(1) as u8);
    out.byte(high.len().saturating_sub(1) as u8);
    let uneven = tiles.is_some_and(|tiles| !tiles.even);
    for (sizes, room) in [(wide, 19), (high, 21)] {
        // The last one is what is left, and has no place if there are most.
        for at in 0..room {
            let size = sizes.get(at).filter(|_| uneven);
            out.short(size.map_or(0, |size| size - 1) as u16);
        }
    }
    out.byte(pictures.qualities.unwrap_or(0) as u8);
    out.signed(pictures.edges.0 as i8);
    out.signed(pictures.edges.1 as i8);
    out.byte(pictures.merges as u8);
    out.long(picture.number.cast_unsigned());
    let kept = |at: usize| picture.kept.get(at);
    for at in 0..15 {
        out.byte(kept(at).map_or(NONE, |one| one.place | u8::from(one.long) << 7));
    }
    out.byte(0);
    for at in 0..15 {
        out.long(kept(at).map_or(0, |one| one.number).cast_unsigned());
    }
    for list in [&picture.before, &picture.after, &picture.long] {
        for at in 0..8 {
            out.byte(list.get(at).copied().unwrap_or(NONE));
        }
    }
    out.long(0);
    out.long(number);
    out.0
}

/// One piece of a file or a call of AV1. `number` counts its pictures on.
pub(in crate::decode) fn av1(
    stream: &mut av1::Stream,
    unit: &[u8],
    number: &mut u32,
) -> Result<Vec<Job>, Error> {
    let mut jobs = Vec::new();
    for step in stream.next(unit)? {
        let picture = match step {
            av1::Step::Make(picture) => picture,
            av1::Step::Show(place) => {
                jobs.push(Job::Show(place));
                continue;
            }
        };
        let (mut coded, mut pieces) = (Vec::new(), Fields::default());
        let columns = picture.grid.wide.len();
        for (at, tile) in picture.tiles.iter().enumerate() {
            let tile = unit.get(tile.clone()).ok_or(Error::Short)?;
            // DXVA_Tile_AV1
            pieces.long(coded.len() as u32);
            pieces.long(tile.len() as u32);
            pieces.short((at / columns) as u16);
            pieces.short((at % columns) as u16);
            pieces.short(0);
            pieces.byte(NONE);
            pieces.byte(0);
            coded.extend(tile);
        }
        fill(&mut coded);
        *number = number.wrapping_add(1);
        jobs.push(Job::Make(Work {
            place: picture.place,
            about: about_av1(&stream.sequence, &picture, *number),
            weights: None,
            coded,
            pieces: pieces.0,
        }));
        if picture.shown {
            jobs.push(Job::Show(picture.place));
        }
    }
    Ok(jobs)
}

/// `DXVA_PicParams_AV1`.
#[allow(clippy::too_many_lines)]
fn about_av1(sequence: &av1::Sequence, picture: &av1::Picture, number: u32) -> Vec<u8> {
    let mut out = Fields::default();
    let (wide, high) = sequence.size;
    for size in [wide, high, wide, high] {
        out.long(size);
    }
    out.byte(picture.place);
    // superres_denom: not scaled.
    out.byte(8);
    out.byte(if sequence.deep { 10 } else { 8 });
    out.byte(0);
    let grid = &picture.grid;
    out.byte(grid.wide.len() as u8);
    out.byte(grid.high.len() as u8);
    out.short(grid.goes_on as u16);
    for sizes in [&grid.wide, &grid.high] {
        for at in 0..64 {
            out.short(sizes.get(at).copied().unwrap_or(0) as u16);
        }
    }
    let transforms = if picture.own {
        2
    } else {
        u32::from(picture.large)
    };
    // CodingParamToolFlags
    out.bits::<4>(&[
        flag(sequence.large),
        flag(sequence.edges),
        flag(sequence.mixed),
        flag(sequence.masked),
        flag(picture.warps),
        flag(sequence.two_filters),
        flag(sequence.uneven),
        flag(picture.screen),
        flag(picture.whole),
        flag(sequence.cleaned),
        flag(sequence.restored),
        flag(sequence.grain),
        flag(picture.copies),
        flag(picture.fine),
        flag(picture.moves),
        flag(sequence.filtered),
        flag(picture.forgets),
        flag(picture.fixed),
        flag(picture.pairs),
        flag(picture.skips.is_some()),
        flag(picture.fewer),
        // superres
        flag(false),
        (transforms, 2),
        flag(picture.before),
        flag(sequence.movement),
        // reference_frame_update
        flag(true),
    ]);
    // FormatAndPictureInfoFlags
    out.bits::<1>(&[
        (u32::from(picture.kind), 2),
        flag(picture.shown),
        flag(picture.showable),
        flag(true),
        flag(true),
    ]);
    out.byte(picture.from);
    out.byte(picture.time as u8);
    out.byte(sequence.time_bits as u8);
    let between = picture.kind % 2 == 1;
    for (need, movement) in picture.needs.iter().zip(&picture.movements) {
        // DXVA_PicEntry_AV1
        let size = if between { sequence.size } else { (0, 0) };
        out.long(size.0);
        out.long(size.1);
        for by in movement.by {
            out.long(if between { by.cast_unsigned() } else { 0 });
        }
        let still = between && movement.kind == 0;
        out.bits::<1>(&[flag(still), (u32::from(movement.kind), 2)]);
        out.byte(if between { *need } else { NONE });
        out.short(0);
    }
    out.bytes(picture.slots.map(|place| place.unwrap_or(NONE)));
    let edges = &picture.edges;
    out.bytes(edges.levels);
    out.byte(edges.sharp);
    let (steps, each) = edges.own.unwrap_or_default();
    out.bits::<1>(&[
        flag(edges.differ),
        flag(edges.changed),
        flag(each),
        flag(edges.own.is_some()),
    ]);
    for by in edges.by_picture.iter().chain(&edges.by_kind) {
        out.signed(*by);
    }
    out.byte(steps);
    out.bytes(picture.restores);
    for side in picture.units {
        out.short(u16::from(side));
    }
    out.short(0);
    let quality = &picture.quality;
    out.bits::<1>(&[
        flag(quality.own.is_some()),
        (u32::from(quality.own.unwrap_or(0)), 2),
    ]);
    out.byte(quality.base);
    for by in [
        quality.bright,
        quality.blue.0,
        quality.red.0,
        quality.blue.1,
        quality.red.1,
    ] {
        out.signed(by);
    }
    out.bytes(quality.weights.unwrap_or([NONE; 3]));
    out.short(0);
    let ringing = &picture.ringing;
    out.bits::<1>(&[
        (u32::from(ringing.damping), 2),
        (u32::from(ringing.bits), 2),
    ]);
    for strengths in [&ringing.bright, &ringing.colour] {
        for (along, across) in strengths {
            out.bits::<1>(&[(u32::from(*along), 6), (u32::from(*across), 2)]);
        }
    }
    out.byte(picture.filter);
    let parts = &picture.parts;
    out.bits::<1>(&[
        flag(parts.on),
        flag(parts.map),
        flag(parts.changed),
        flag(parts.from_before),
    ]);
    out.bytes([0; 3]);
    out.bytes(parts.parts.known);
    for by in parts.parts.by.iter().flatten() {
        out.short(by.cast_unsigned());
    }
    // film_grain
    out.bytes([0; 158]);
    out.long(0);
    out.long(number);
    out.0
}

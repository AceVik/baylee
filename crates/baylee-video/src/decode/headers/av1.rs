//! AV1, main profile: §5.5 and §5.9 to §5.11 of its specification.
//!
//! Eight slots hold earlier pictures, and each picture says which of them it
//! needs and into which it goes. A piece of a file or a call may hold pictures
//! that are only made for others, and may show one that was made before.

mod parts;

use std::ops::Range;

use self::parts::{Divided, Edges, Grid, Movement, Parts, Quality, Ringing, restoring};
use super::{PLACES, foreign};
use crate::{
    Error,
    bits::Bits,
    stream::{Told, obu},
};

/// Slots for earlier pictures, and how many of them a picture needs.
const SLOTS: usize = 8;
const NEEDS: usize = 7;
/// No earlier picture is the one whose state goes on.
pub(in crate::decode) const NONE: u8 = 7;
/// What differs by the picture a block comes from, if nobody says anything.
const BY_PICTURE: [i8; SLOTS] = [1, 0, 0, 0, -1, 0, -1, -1];

/// What the sequence's header says.
#[derive(Clone, Debug, PartialEq, Eq)]
#[allow(clippy::struct_excessive_bools)]
pub(in crate::decode) struct Sequence {
    pub size: (u32, u32),
    /// Bits that a width and a height are written in.
    sides: (u32, u32),
    /// Bits of a picture's own number, and of the way from one to another.
    names: Option<(u32, u32)>,
    pub deep: bool,
    /// The largest blocks have 128 pixels and not 64.
    pub large: bool,
    pub filtered: bool,
    pub edges: bool,
    pub mixed: bool,
    pub masked: bool,
    pub warped: bool,
    pub two_filters: bool,
    /// Bits of a picture's place in time, or 0.
    pub time_bits: u32,
    pub uneven: bool,
    pub movement: bool,
    /// Whether tools for screens are on, and movement by whole pixels, if that
    /// is not said for each picture.
    screen: Option<bool>,
    whole: Option<bool>,
    scaled: bool,
    pub cleaned: bool,
    pub restored: bool,
    /// Both colours have qualities of their own.
    apart: bool,
    /// Pictures may have grain put on them. None that is read has.
    pub grain: bool,
    pub told: Option<Told>,
}

/// What a picture hands to one that goes on from it.
#[derive(Clone, Debug, PartialEq, Eq)]
struct State {
    movements: [Movement; NEEDS],
    by_picture: [i8; SLOTS],
    by_kind: [i8; 2],
    parts: Parts,
}

impl Default for State {
    fn default() -> Self {
        Self {
            movements: [Movement::default(); NEEDS],
            by_picture: BY_PICTURE,
            by_kind: [0; 2],
            parts: Parts::default(),
        }
    }
}

/// An earlier picture.
#[derive(Clone, Debug)]
struct Slot {
    place: u8,
    time: u32,
    key: bool,
    /// It was not shown, and may be later.
    hidden: bool,
    state: State,
}

/// One picture to make.
#[derive(Clone, Debug, PartialEq, Eq)]
#[allow(clippy::struct_excessive_bools)]
pub(in crate::decode) struct Picture {
    /// Where it is put.
    pub place: u8,
    /// A key, one between others, one from itself alone, or a switch.
    pub kind: u8,
    pub shown: bool,
    pub showable: bool,
    /// Every picture from here on can be read without one before it.
    pub starts: bool,
    pub time: u32,
    pub fixed: bool,
    pub screen: bool,
    pub whole: bool,
    pub copies: bool,
    pub fine: bool,
    /// 4 if each block has its own.
    pub filter: u8,
    pub moves: bool,
    pub before: bool,
    pub forgets: bool,
    /// Whose state goes on, by its place in `needs`.
    pub from: u8,
    pub grid: Grid,
    pub quality: Quality,
    pub lossless: bool,
    pub edges: Edges,
    pub ringing: Ringing,
    /// How each colour is restored, and the side of a unit as a power of two.
    pub restores: [u8; 3],
    pub units: [u8; 3],
    pub parts: Divided,
    /// The largest transform, or each block's own.
    pub large: bool,
    pub own: bool,
    pub pairs: bool,
    /// Which two a block takes that says nothing, as numbers of `needs` plus 1.
    pub skips: Option<(u8, u8)>,
    pub warps: bool,
    pub fewer: bool,
    /// Where the pictures in the slots lie, before this one goes into them.
    pub slots: [Option<u8>; SLOTS],
    /// The slots it needs, and how the camera moved since each.
    pub needs: [u8; NEEDS],
    pub movements: [Movement; NEEDS],
    /// Where its tiles are, in the order of the grid, in what was given.
    pub tiles: Vec<Range<usize>>,
}

/// What is to be done for a piece of a file or a call.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::decode) enum Step {
    Make(Box<Picture>),
    /// One that was made before is shown now.
    Show(u8),
}

/// The stream as far as it was read.
pub(in crate::decode) struct Stream {
    pub sequence: Sequence,
    slots: [Option<Slot>; SLOTS],
}

impl Sequence {
    /// §5.5. What [`crate::stream`] refuses is not read here: another profile,
    /// layers, a model of the decoder, or other colours than 4:2:0.
    fn read(body: &[u8]) -> Result<Self, Error> {
        let bits = &mut Bits::new(body);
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
        if bits.take(17)? != 0 {
            return foreign("layers");
        }
        if bits.take(5)? > 7 {
            bits.skip(1)?;
        }
        if delay && bits.flag()? {
            bits.skip(4)?;
        }
        let sides = (bits.take(4)? + 1, bits.take(4)? + 1);
        let size = (bits.take(sides.0)? + 1, bits.take(sides.1)? + 1);
        let names = if bits.flag()? {
            let way = bits.take(4)? + 2;
            Some((way + bits.take(3)? + 1, way))
        } else {
            None
        };
        let [large, filtered, edges, mixed, masked, warped, two_filters] = [
            bits.flag()?,
            bits.flag()?,
            bits.flag()?,
            bits.flag()?,
            bits.flag()?,
            bits.flag()?,
            bits.flag()?,
        ];
        let timed = bits.flag()?;
        let (uneven, movement) = (bits.flag_if(timed)?, bits.flag_if(timed)?);
        let screen = if bits.flag()? {
            None
        } else {
            Some(bits.flag()?)
        };
        let whole = if screen == Some(false) || bits.flag()? {
            None
        } else {
            Some(bits.flag()?)
        };
        let time_bits = if timed { bits.take(3)? + 1 } else { 0 };
        let (scaled, cleaned, restored) = (bits.flag()?, bits.flag()?, bits.flag()?);
        let deep = bits.flag()?;
        if bits.flag()? {
            return foreign("grey");
        }
        let [_, light, matrix] = if bits.flag()? {
            [bits.take(8)?, bits.take(8)?, bits.take(8)?]
        } else {
            [2; 3]
        };
        let full = bits.flag()?;
        // Where a colour sits.
        bits.skip(2)?;
        Ok(Self {
            told: Some(Told {
                light,
                matrix,
                full,
            }),
            size,
            sides,
            names,
            deep,
            large,
            filtered,
            edges,
            mixed,
            masked,
            warped,
            two_filters,
            time_bits,
            uneven,
            movement,
            screen,
            whole,
            scaled,
            cleaned,
            restored,
            apart: bits.flag()?,
            grain: bits.flag()?,
        })
    }

    /// How far it is from one picture to another (§5.9.3).
    fn way(&self, from: u32, to: u32) -> i32 {
        if self.time_bits == 0 {
            return 0;
        }
        let (way, half) = (
            to.cast_signed() - from.cast_signed(),
            1 << (self.time_bits - 1),
        );
        (way & (half - 1)) - (way & half)
    }

    /// Reads a picture's size. Ours all have the sequence's own.
    fn same_size(&self, bits: &mut Bits<'_>, written: bool) -> Result<(), Error> {
        if written {
            let size = (bits.take(self.sides.0)? + 1, bits.take(self.sides.1)? + 1);
            if size != self.size {
                return foreign("another size");
            }
        }
        self.unscaled(bits)?;
        // How large it is to be shown, which the file says as well.
        if bits.flag()? {
            bits.skip(32)?;
        }
        Ok(())
    }

    fn unscaled(&self, bits: &mut Bits<'_>) -> Result<(), Error> {
        if bits.flag_if(self.scaled)? {
            return foreign("a scaled picture");
        }
        Ok(())
    }
}

impl Stream {
    /// For the sequence's header, as an OBU with its size.
    pub(in crate::decode) fn new(header: &[u8]) -> Result<Self, Error> {
        let (_, body) = obu(&mut &*header)?.ok_or(Error::Short)?;
        Ok(Self {
            sequence: Sequence::read(body)?,
            slots: [const { None }; SLOTS],
        })
    }

    /// Forgets every picture. The next one is one to start with.
    pub(in crate::decode) fn reset(&mut self) {
        self.slots = [const { None }; SLOTS];
    }

    /// What is to be done for the next piece. Its pictures count as made from
    /// here on.
    pub(in crate::decode) fn next(&mut self, unit: &[u8]) -> Result<Vec<Step>, Error> {
        const HEADER: u8 = 3;
        const TILES: u8 = 4;
        const BOTH: u8 = 6;
        let mut steps = Vec::new();
        // The one whose tiles are still to come, and into which slots it goes.
        let mut open: Option<(Box<Picture>, u8)> = None;
        let mut rest = unit;
        while let Some((kind, body)) = obu(&mut rest)? {
            let from = unit.len() - rest.len() - body.len();
            let mut at = 0;
            if matches!(kind, HEADER | BOTH) {
                if open.is_some() {
                    return foreign("a picture without an end");
                }
                let bits = &mut Bits::new(body);
                match self.header(bits)? {
                    Ok(made) => open = Some(made),
                    Err(place) => steps.push(Step::Show(place)),
                }
                at = bits.at().div_ceil(8);
            }
            if matches!(kind, TILES | BOTH) {
                let (picture, _) = open.as_mut().ok_or(Error::Foreign("tiles"))?;
                let body = body.get(at..).ok_or(Error::Short)?;
                tiles(picture, body, from + at)?;
                if picture.tiles.len() == picture.grid.len()
                    && let Some((picture, into)) = open.take()
                {
                    self.keep(&picture, into);
                    steps.push(Step::Make(picture));
                }
            }
        }
        if open.is_some() {
            return foreign("a picture without an end");
        }
        Ok(steps)
    }

    /// Puts a picture into its slots (§7.20).
    fn keep(&mut self, picture: &Picture, into: u8) {
        for (at, slot) in self.slots.iter_mut().enumerate() {
            if into >> at & 1 == 1 {
                *slot = Some(Slot {
                    place: picture.place,
                    time: picture.time,
                    key: picture.kind == 0,
                    hidden: picture.showable,
                    state: State {
                        movements: picture.movements,
                        by_picture: picture.edges.by_picture,
                        by_kind: picture.edges.by_kind,
                        parts: picture.parts.parts,
                    },
                });
            }
        }
    }

    /// A place that holds nothing that is needed.
    fn place(&self) -> Result<u8, Error> {
        let taken = |place: u8| self.slots.iter().flatten().any(|slot| slot.place == place);
        (0..PLACES).find(|place| !taken(*place)).ok_or(Error::Limit)
    }

    /// Shows an earlier picture. A key can be one to start with by that.
    fn show(&mut self, bits: &mut Bits<'_>) -> Result<u8, Error> {
        let at = bits.take(3)? as usize;
        if let Some((name, _)) = self.sequence.names {
            bits.skip(name as usize)?;
        }
        let slot = self.slots[at].as_mut();
        let slot = slot.filter(|slot| slot.hidden);
        let slot = slot.ok_or(Error::Foreign("a picture that is not there"))?;
        slot.hidden = false;
        let slot = slot.clone();
        let place = slot.place;
        if slot.key {
            self.slots = std::array::from_fn(|_| Some(slot.clone()));
        }
        Ok(place)
    }

    /// §5.9.2: a picture to make and the slots it goes into, or where one lies
    /// that is shown.
    #[allow(clippy::too_many_lines)]
    fn header(&mut self, bits: &mut Bits<'_>) -> Result<Result<(Box<Picture>, u8), u8>, Error> {
        if bits.flag()? {
            return self.show(bits).map(Err);
        }
        let kind = bits.take(2)? as u8;
        let (key, between, switch) = (kind == 0, kind % 2 == 1, kind == 3);
        let shown = bits.flag()?;
        let showable = if shown { !key } else { bits.flag()? };
        let starts = key && shown;
        let careful = switch || starts || bits.flag()?;
        if starts {
            self.reset();
        }
        let sequence = self.sequence.clone();
        let fixed = bits.flag()?;
        let screen = match sequence.screen {
            Some(screen) => screen,
            None => bits.flag()?,
        };
        let whole = match sequence.whole {
            _ if !screen => false,
            Some(whole) => whole,
            None => bits.flag()?,
        } || !between;
        if let Some((name, _)) = sequence.names {
            bits.skip(name as usize)?;
        }
        let resized = switch || bits.flag()?;
        let time = bits.take(sequence.time_bits)?;
        let from = if between && !careful {
            bits.take(3)? as u8
        } else {
            NONE
        };
        let into = if switch || starts {
            0xFF
        } else {
            bits.take(8)? as u8
        };
        if kind == 2 && into == 0xFF {
            return foreign("slots");
        }
        if (between || into != 0xFF) && careful && sequence.time_bits > 0 {
            for slot in &mut self.slots {
                let time = bits.take(sequence.time_bits)?;
                // Another one was there for the sender. What is here was not
                // made from it, but this picture says by the times alone what
                // it needs.
                if let Some(slot) = slot {
                    slot.time = time;
                }
            }
        }
        let mut needs = [0; NEEDS];
        let (mut copies, mut fine, mut filter) = (false, false, 0);
        let (mut moves, mut before) = (false, false);
        if between {
            let short = bits.flag_if(sequence.time_bits > 0)?;
            if short {
                let (last, golden) = (bits.take(3)? as u8, bits.take(3)? as u8);
                needs = self.find(time, last, golden)?;
            }
            for need in &mut needs {
                if !short {
                    *need = bits.take(3)? as u8;
                }
                if let Some((_, way)) = sequence.names {
                    bits.skip(way as usize)?;
                }
            }
            if resized && !careful {
                // All of them have the one size there is.
                let mut found = false;
                for _ in 0..NEEDS {
                    if bits.flag()? {
                        found = true;
                        break;
                    }
                }
                if found {
                    sequence.unscaled(bits)?;
                } else {
                    sequence.same_size(bits, true)?;
                }
            } else {
                sequence.same_size(bits, resized)?;
            }
            fine = !whole && bits.flag()?;
            filter = if bits.flag()? { 4 } else { bits.take(2)? as u8 };
            moves = bits.flag()?;
            before = bits.flag_if(!careful && sequence.movement)?;
        } else {
            sequence.same_size(bits, resized)?;
            copies = bits.flag_if(screen)?;
        }
        let needed = |need: u8| {
            let slot = self.slots[usize::from(need)].as_ref();
            slot.ok_or(Error::Foreign("a picture that is not there"))
        };
        if between {
            for need in needs {
                needed(need)?;
            }
        }
        let forgets = fixed || bits.flag()?;
        let state = if from == NONE {
            State::default()
        } else {
            needed(needs[usize::from(from)])?.state.clone()
        };
        let grid = Grid::read(bits, &sequence)?;
        let mut quality = Quality::read(bits, sequence.apart)?;
        let parts = Divided::read(bits, (from != NONE).then_some(state.parts))?;
        let mut edges = Edges::default();
        if bits.flag_if(quality.base > 0)? {
            quality.own = Some(bits.take(2)? as u8);
            if bits.flag_if(!copies)? {
                edges.own = Some((bits.take(2)? as u8, bits.flag()?));
            }
        }
        let lossless = (0..8).all(|at| quality.lossless(parts.parts.by[at][0]));
        if lossless || copies {
            (edges.by_picture, edges.by_kind) = (BY_PICTURE, [0; 2]);
        } else {
            (edges.by_picture, edges.by_kind) = (state.by_picture, state.by_kind);
            edges.read(bits)?;
        }
        let ringing = if lossless || copies || !sequence.cleaned {
            Ringing::default()
        } else {
            Ringing::read(bits)?
        };
        let (restores, units) = if lossless || copies || !sequence.restored {
            ([0; 3], [8; 3])
        } else {
            restoring(bits, sequence.large)?
        };
        let own = !lossless && bits.flag()?;
        let pairs = bits.flag_if(between)?;
        let skips = if pairs { self.skips(time, needs) } else { None };
        let skips = if bits.flag_if(skips.is_some())? {
            skips
        } else {
            None
        };
        let warps = bits.flag_if(between && !careful && sequence.warped)?;
        let fewer = bits.flag()?;
        let mut movements = [Movement::default(); NEEDS];
        if between {
            for (movement, before) in movements.iter_mut().zip(&state.movements) {
                *movement = Movement::read(bits, before, fine)?;
            }
        }
        if bits.flag_if(sequence.grain && (shown || showable))? {
            return foreign("film grain");
        }
        let slots = std::array::from_fn(|at| self.slots[at].as_ref().map(|slot| slot.place));
        let picture = Picture {
            place: self.place()?,
            kind,
            shown,
            showable,
            starts,
            time,
            fixed,
            screen,
            whole,
            copies,
            fine,
            filter,
            moves,
            before,
            forgets,
            from,
            grid,
            quality,
            lossless,
            edges,
            ringing,
            restores,
            units,
            parts,
            large: !lossless && !own,
            own,
            pairs,
            skips,
            warps,
            fewer,
            slots,
            needs,
            movements,
            tiles: Vec::new(),
        };
        Ok(Ok((Box::new(picture), into)))
    }

    /// Which slots a picture needs that only names two of them (§7.8).
    fn find(&self, time: u32, last: u8, golden: u8) -> Result<[u8; NEEDS], Error> {
        let way = |at: u8| {
            let slot = self.slots[usize::from(at)].as_ref();
            slot.map(|slot| self.sequence.way(time, slot.time))
        };
        let gone = Error::Foreign("a picture that is not there");
        let mut ways = [0; SLOTS];
        for at in 0..SLOTS as u8 {
            ways[usize::from(at)] = way(at).ok_or(gone)?;
        }
        let mut free = [true; SLOTS];
        let mut needs = [None; NEEDS];
        (needs[0], needs[3]) = (Some(last), Some(golden));
        free[usize::from(last)] = false;
        free[usize::from(golden)] = false;
        // Of those after this one the last, and then the next two. Of several
        // that are as far the last counts, or the first.
        for (need, farthest) in [(6, true), (4, false), (5, false)] {
            let after = (0..SLOTS).filter(|at| free[*at] && ways[*at] >= 0);
            let found = if farthest {
                after.max_by_key(|at| ways[*at])
            } else {
                after.min_by_key(|at| ways[*at])
            };
            if let Some(at) = found {
                (needs[need], free[at]) = (Some(at as u8), false);
            }
        }
        // For what is left those before it, the nearest first.
        for need in [1, 2, 4, 5, 6] {
            if needs[need].is_none() {
                let before = (0..SLOTS).filter(|at| free[*at] && ways[*at] < 0);
                if let Some(at) = before.max_by_key(|at| ways[*at]) {
                    (needs[need], free[at]) = (Some(at as u8), false);
                }
            }
        }
        // And for what is left then the earliest of all.
        let first = (0..SLOTS).min_by_key(|at| ways[*at]).unwrap_or(0) as u8;
        Ok(needs.map(|need| need.unwrap_or(first)))
    }

    /// Which two a block takes that says nothing: the nearest before and the
    /// nearest after, or the nearest two before (§5.9.22).
    fn skips(&self, time: u32, needs: [u8; NEEDS]) -> Option<(u8, u8)> {
        if self.sequence.time_bits == 0 {
            return None;
        }
        let times = needs.map(|need| {
            let slot = self.slots[usize::from(need)].as_ref();
            slot.map_or(time, |slot| slot.time)
        });
        let way = |from: u32, to: u32| self.sequence.way(from, to);
        let (mut before, mut after) = (None::<usize>, None::<usize>);
        for (at, this) in times.into_iter().enumerate() {
            if way(time, this) < 0 && before.is_none_or(|one| way(times[one], this) > 0) {
                before = Some(at);
            } else if way(time, this) > 0 && after.is_none_or(|one| way(times[one], this) < 0) {
                after = Some(at);
            }
        }
        let before = before?;
        let other = after.or_else(|| {
            let mut second = None::<usize>;
            for (at, this) in times.into_iter().enumerate() {
                if way(times[before], this) < 0
                    && second.is_none_or(|one| way(times[one], this) > 0)
                {
                    second = Some(at);
                }
            }
            second
        })?;
        Some((before.min(other) as u8 + 1, before.max(other) as u8 + 1))
    }
}

/// Finds the next tiles of `picture` (§5.11.1). `body` begins at `from`.
fn tiles(picture: &mut Picture, body: &[u8], from: usize) -> Result<(), Error> {
    let count = picture.grid.len();
    let bits = &mut Bits::new(body);
    let (mut first, mut last) = (0, count - 1);
    if count > 1 && bits.flag()? {
        first = bits.take(picture.grid.bits)? as usize;
        last = bits.take(picture.grid.bits)? as usize;
    }
    if first != picture.tiles.len() || last < first || last >= count {
        return foreign("tiles");
    }
    let mut at = bits.at().div_ceil(8);
    for tile in first..=last {
        let mut len = body.len().checked_sub(at).ok_or(Error::Short)?;
        if tile < last {
            let bytes = picture.grid.bytes as usize;
            let size = body.get(at..at + bytes).ok_or(Error::Short)?;
            let size = size.iter().rev();
            let size = size.fold(0u32, |all, byte| all << 8 | u32::from(*byte));
            (at, len) = (at + bytes, size as usize + 1);
        }
        let end = at.checked_add(len).filter(|end| *end <= body.len());
        let end = end.ok_or(Error::Short)?;
        if at == end {
            return Err(Error::Short);
        }
        picture.tiles.push(from + at..from + end);
        at = end;
    }
    Ok(())
}

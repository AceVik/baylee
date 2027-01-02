//! What a stream says about its pictures, for a card that only decodes them.
//!
//! Most decoders read a stream themselves. A card that is used without the
//! system's help wants everything beforehand: what the headers say, which
//! earlier pictures the next one needs and where in its memory they lie. That
//! is read here, in safe Rust, and every number is held against what the card
//! has room for. Nothing of it knows a system or a card.
#![forbid(unsafe_code)]

mod av1;
mod dxva;
mod h265;
#[cfg(any(test, feature = "measure"))]
pub(super) mod samples;

pub(super) use dxva::{Job, Work};

use crate::{Error, Setup, bits::Bits, stream::Told};

/// Where a card may keep pictures: as many as one can need, and the one that
/// is made.
pub(super) const PLACES: u8 = 17;

/// A stream as far as it was read.
pub(super) struct Stream {
    of: Of,
    /// Pictures so far. The card's answers would name them by it.
    number: u32,
}

enum Of {
    Av1(Box<av1::Stream>),
    H265(Box<h265::Stream>),
}

impl Stream {
    pub(super) fn new(setup: &Setup) -> Result<Self, Error> {
        let of = match setup {
            Setup::Av1(header) => Of::Av1(Box::new(av1::Stream::new(header)?)),
            Setup::H265(sets) => Of::H265(Box::new(h265::Stream::new(sets)?)),
            Setup::H264(_) => return foreign("codec"),
        };
        Ok(Self { of, number: 0 })
    }

    /// The size with what is cut off.
    pub(super) fn size(&self) -> (u32, u32) {
        match &self.of {
            Of::Av1(stream) => stream.sequence.size,
            Of::H265(stream) => stream.sequence.size,
        }
    }

    /// What the card has to do for the next piece of a file or a call. It
    /// counts as done from here on.
    pub(super) fn next(&mut self, piece: &[u8]) -> Result<Vec<Job>, Error> {
        match &mut self.of {
            Of::Av1(stream) => dxva::av1(stream, piece, &mut self.number),
            Of::H265(stream) => {
                self.number = self.number.wrapping_add(1);
                dxva::h265(stream, piece, self.number)
            }
        }
    }

    /// Forgets every picture. The next one is one to start with.
    pub(super) fn reset(&mut self) {
        match &mut self.of {
            Of::Av1(stream) => stream.reset(),
            Of::H265(stream) => stream.reset(),
        }
    }
}

/// What the headers of H.265 and AV1 say about colours.
pub(crate) fn told(setup: &Setup) -> Option<Told> {
    match setup {
        Setup::Av1(header) => av1::Stream::new(header).ok()?.sequence.told,
        Setup::H265(sets) => h265::Stream::new(sets).ok()?.sequence.told,
        Setup::H264(_) => None,
    }
}

/// An error for what no video of ours has, or a card has no room for.
const fn foreign<T>(what: &'static str) -> Result<T, Error> {
    Err(Error::Foreign(what))
}

/// A number that is at most `most`.
fn upto(bits: &mut Bits<'_>, most: u32, what: &'static str) -> Result<u32, Error> {
    let value = bits.golomb()?;
    if value > most {
        return foreign(what);
    }
    Ok(value)
}

/// One with a sign, between `least` and `most` (§9.2.2 of H.265).
fn signed(bits: &mut Bits<'_>, least: i32, most: i32, what: &'static str) -> Result<i32, Error> {
    let code = bits.golomb()?;
    let half = i32::try_from(code.div_ceil(2)).unwrap_or(i32::MAX);
    let value = if code % 2 == 1 { half } else { -half };
    if !(least..=most).contains(&value) {
        return foreign(what);
    }
    Ok(value)
}

#[cfg(test)]
mod tests;

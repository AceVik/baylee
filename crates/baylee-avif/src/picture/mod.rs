//! The pictures people send each other: ten-bit AVIF, still or moving, made
//! on the sender's device and read on the receiver's.
//!
//! A received picture is another person's file, so nothing here may trust it,
//! and nothing here is `unsafe`: the boxes are read with lengths checked
//! against their parents, the header has to be the very one [`file`] writes
//! for those frames, and the AV1 samples go to `rav1d-safe`, which is built
//! with `forbid(unsafe_code)`. A file can still make a decoder panic, so a
//! desktop client reads it in a process of its own all the same.
//!
//! | What | Where |
//! | --- | --- |
//! | The file around the samples, written and read back exactly | [`file`] |
//! | Samples to planes to straight RGBA | [`Film`], `colour` |
//! | The choice of quality and colour resolution for one picture | `probe` |
//! | RGBA to samples | [`encode`] |
#![forbid(unsafe_code)]

mod colour;
#[cfg(feature = "encode")]
pub mod encode;
pub mod file;
mod film;
#[cfg(feature = "encode")]
mod probe;
#[cfg(all(test, feature = "encode"))]
mod tests;

#[cfg(feature = "encode")]
pub use colour::undither;
pub use film::Film;

use crate::{Bounds, Error};

/// The longest side of a still: a 4K frame, or a photograph of 12 megapixels.
pub const MAX_SIDE: u32 = 4096;
/// The longest side of a moving picture.
pub const MAX_MOVING_SIDE: u32 = 1280;
/// The most frames of a moving picture: [`MAX_MS`] of the shortest.
pub const MAX_FRAMES: usize = (MAX_MS / MIN_FRAME_MS) as usize;
/// The longest pass through one, in milliseconds.
pub const MAX_MS: u32 = 60_000;
/// The shortest a frame is shown: thirty in a second, give or take one.
pub const MIN_FRAME_MS: u32 = 30;

/// What a picture may ask of a reader.
const BOUNDS: Bounds = Bounds {
    max_bytes: 40_000_000,
    max_side: MAX_SIDE,
    pixel_limit: MAX_SIDE * MAX_SIDE,
    // A file from the player's disk may have twice as many.
    max_samples: 2 * MAX_FRAMES as u32,
    max_duration_ms: MAX_MS,
    exact_side: None,
};

const BAD: Error = Error::Unsupported("picture");

/// A count for a calculation that can do without its last digits.
#[cfg(feature = "encode")]
#[allow(clippy::cast_precision_loss)]
const fn real(count: usize) -> f64 {
    count as f64
}

/// Whether a picture of this size and with these frames may be sent at all.
#[must_use]
pub fn allowed(width: u32, height: u32, frames: usize, ms: u32) -> bool {
    let side = if frames > 1 {
        MAX_MOVING_SIDE
    } else {
        MAX_SIDE
    };
    let least = u32::try_from(frames).map_or(u32::MAX, |n| n.saturating_mul(MIN_FRAME_MS));
    (1..=side).contains(&width)
        && (1..=side).contains(&height)
        && match frames {
            1 => ms == 0,
            2..=MAX_FRAMES => (least..=MAX_MS).contains(&ms),
            _ => false,
        }
}

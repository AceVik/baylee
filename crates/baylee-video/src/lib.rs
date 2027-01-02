//! The videos people send each other.
//!
//! | What | Where | Reads outside input |
//! | --- | --- | --- |
//! | The file: `WebM` with AV1 and Opus, or MP4 with H.265 or H.264 and AAC | [`file`] | yes, safe Rust only |
//! | The pictures in memory, and the encoders | [`frame`], [`encode`], [`sound`] | no |
//! | The video somebody chose, read by the system's own players in the helper process | [`source`] | yes |
//! | From the one to the other, within a size | [`make`] | no |
//! | What an encoder puts out, and what of it goes into a file | [`stream`] | yes, safe Rust only |
//!
//! Nothing but pictures, sound and their times is written. A file that came
//! from somebody else is read by writing it once more: whatever is not byte
//! for byte what this crate makes of the same pictures and sounds is refused.

#![deny(unsafe_code)]

mod bits;
pub mod encode;
pub mod file;
pub mod frame;
// Times of a file, far below where a number of this kind rounds.
#[cfg(target_os = "linux")]
#[allow(clippy::cast_precision_loss)]
mod linux;
// Lengths and sizes of a file, far below where an `f64` rounds.
#[allow(clippy::cast_precision_loss)]
pub mod make;
pub mod sound;
pub mod source;
pub mod stream;
// Numbers of a picture, far below where a number of this kind rounds.
#[allow(clippy::cast_precision_loss)]
mod tone;

pub use file::{Movie, Sound, Video};
pub use frame::{Planes, Size};
pub use stream::{Codec, Setup};

/// Why a file or an encoder's output is not used.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum Error {
    /// It ends early, or a length runs past what holds it.
    #[error("the video is cut short")]
    Short,
    /// It is longer, larger or has more pictures than a message may.
    #[error("the video is outside the limits")]
    Limit,
    /// It holds something no video of ours does.
    #[error("the video is not one of ours: {0}")]
    Foreign(&'static str),
}

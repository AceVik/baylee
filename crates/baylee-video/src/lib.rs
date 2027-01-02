//! The videos people send each other.
//!
//! | What | Where | Reads outside input |
//! | --- | --- | --- |
//! | The file: `WebM` with AV1 and Opus, or MP4 with H.265 or H.264 and AAC | [`file`] | yes, safe Rust only |
//! | The pictures in memory, and the encoders | [`frame`], [`encode`] | no |
//! | The video somebody chose, read by the system's own players in the helper process | [`source`] | yes |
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
pub mod source;
pub mod stream;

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

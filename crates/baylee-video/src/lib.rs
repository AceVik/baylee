//! The videos people send each other.
//!
//! | What | Where | Reads outside input |
//! | --- | --- | --- |
//! | The file: `WebM` with AV1 and Opus, or MP4 with H.265 or H.264 and AAC | [`file`] | yes, safe Rust only |
//! | The pictures in memory, and the encoders | [`frame`], [`encode`], [`sound`] | no |
//! | The video somebody chose, read by the system's own players in the helper process | [`source`] | yes |
//! | The pictures of a call, each coded before the next one comes | [`live`] | no |
//! | From the one to the other, within a size | [`make`] | no |
//! | A received video, decoded in the helper process | [`decode`] | yes |
//! | The sound of a received video | [`sound::hear`] | yes, safe Rust only |
//! | The helper process, and what the client says to it | [`apart`] | yes, checked on both sides |
//! | A picture as small as the window that shows it | [`view`] | no |
//! | What an encoder puts out, and what of it goes into a file | [`stream`] | yes, safe Rust only |
//!
//! Nothing but pictures, sound and their times is written. A file that came
//! from somebody else is read by writing it once more: whatever is not byte
//! for byte what this crate makes of the same pictures and sounds is refused.

// PLATFORM(browser): a page starts no processes and neither makes nor reads videos yet.
#![cfg(not(target_arch = "wasm32"))]
#![deny(unsafe_code)]

pub mod apart;
mod bits;
// Numbers of a picture, far below where a number of this kind rounds.
#[allow(clippy::cast_precision_loss)]
pub mod decode;
pub mod encode;
pub mod file;
pub mod frame;
// Times of a file, far below where a number of this kind rounds.
#[cfg(target_os = "linux")]
#[allow(clippy::cast_precision_loss)]
mod linux;
pub mod live;
// Lengths and sizes of a file, far below where an `f64` rounds.
#[allow(clippy::cast_precision_loss)]
pub mod make;
// Times and sizes, far below where an `f64` rounds.
#[cfg(any(test, feature = "measure"))]
#[allow(clippy::cast_precision_loss)]
pub mod measure;
#[cfg(target_os = "windows")]
mod microsoft;
pub mod sound;
pub mod source;
pub mod stream;
// Numbers of a picture, far below where a number of this kind rounds.
#[allow(clippy::cast_precision_loss)]
mod tone;
// PLATFORM(mobile): no NVIDIA card there.
#[cfg(any(target_os = "linux", target_os = "windows"))]
mod turn;
// The same. And what is made twice, once for wider registers, has those only
// where it is inlined.
#[allow(clippy::cast_precision_loss, clippy::inline_always)]
pub mod view;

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

/// How many threads there is room for. Asking costs reading files of the
/// system, so it is asked once.
pub(crate) fn threads() -> usize {
    static THREADS: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
    *THREADS.get_or_init(|| std::thread::available_parallelism().map_or(1, std::num::NonZero::get))
}

/// Runs a test again in a process without the folders Cargo names for
/// libraries, with which the system's are not loaded. Whether it did.
#[cfg(test)]
fn alone(test: &str) -> bool {
    const ALONE: &str = "BAYLEE_VIDEO_ALONE";
    if std::env::var_os(ALONE).is_some() {
        return false;
    }
    let status = std::process::Command::new(std::env::current_exe().unwrap())
        .args([test, "--exact", "--nocapture"])
        .env_remove("LD_LIBRARY_PATH")
        .env(ALONE, "1")
        .status();
    assert!(status.unwrap().success());
    true
}

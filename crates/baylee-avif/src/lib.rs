//! Plays AVIF image sequences and HEVC renditions of animated artwork.
//! Profile pictures always use the isolated AVIF-only path.
//!
//! Trust boundaries:
//!
//! | What | Where | Reads outside input |
//! | --- | --- | --- |
//! | The file's boxes and sample tables, every length checked against its parent and the [`Bounds`] before it is used | [`Sequence::read`] | yes, safe Rust only |
//! | The AV1 decoder (rav1d, the owner's choice of 12.11.2026) | [`Player`] over the private `dav1d` module | yes, through rav1d's C interface |
//! | A decoded picture's planes and their conversion to RGBA | [`Frame`] | no |
//! | Hardware loop selection and fallback | [`MotionPlayer`] | trusted backgrounds or the isolated cosmetic helper |
//! | Pictures between players, still and moving, ten bits: written and read with no `unsafe` in the crate or its codecs | [`picture`] | yes, safe Rust only; a desktop client still reads them in a process of their own |
//! | The browser's own decoder, outside the wasm | `browser::Decoder` over [`Packets`] | only films already approved by their digest |
//!
//! A picture from another player reaches this crate only after Central has
//! decoded, bounded and re-encoded it itself (another player chooses pixels,
//! never the AV1 bitstream), but the client still treats the bytes as hostile:
//! a server can be wrong, and a picture crosses the network. So every size the
//! file states is held to [`Bounds`] before memory is reserved for it, the
//! decoder is told the largest frame it may make, and every decoded frame must
//! be exactly the size its track declared.
//!
//! **Security boundary (`Bounds::SHIPPED_LOOP` vs `Bounds::PICTURE`).**
//! `re_rav1d` 0.1.3 fixes the `rav1d_submit_frame` error-path unwrap that
//! aborted `rav1d` 1.1.0 on damaged bitstreams
//! (`tests/real_file.rs::a_damaged_frame_is_an_error_and_never_a_panic`), and
//! enables ARM64 NEON assembly on `aarch64`. As defense in depth, [`Player`]
//! is opened in the client's own process only on embedded assets or loops
//! matching a digest compiled into the client ([`Bounds::SHIPPED_LOOP`]).
//! Untrusted profile pictures from the
//! network ([`Bounds::PICTURE`]) touch only the 100% safe [`Sequence::read`]
//! there; their frames are decoded by [`Player`] in a child process of their
//! own (`baylee-client`'s `portraits::helper`, the PM's decision of
//! 19.11.2026), whose crash, hang or wrong output costs one picture and never
//! the client, and which hands back nothing but RGBA of the size the parent's
//! own reading expects.
//!
//! The crate draws nothing and does no I/O: callers hand in bytes and take
//! planes or RGBA out.

#![deny(unsafe_code)]

#[cfg(any(test, target_os = "android"))]
mod android_video;
#[cfg(any(target_os = "macos", target_os = "ios"))]
mod apple;
mod backend;
mod boxes;
// PLATFORM(browser): the browser's own decoder, off the page's one thread.
#[cfg(target_arch = "wasm32")]
pub mod browser;
mod cosmetics;
#[cfg(not(target_arch = "wasm32"))]
mod dav1d;
mod frame;
mod hevc;
#[cfg(target_os = "linux")]
pub mod linux_library;
#[cfg(target_os = "linux")]
mod linux_video;
#[cfg(not(target_arch = "wasm32"))]
mod motion;
#[cfg(any(
    test,
    target_os = "linux",
    target_os = "macos",
    target_os = "ios",
    target_os = "windows",
    target_os = "android"
))]
mod nv12;
mod packets;
#[cfg(feature = "picture")]
pub mod picture;
#[cfg(not(target_arch = "wasm32"))]
mod player;
mod sequence;
pub mod sticker;
#[cfg(any(target_os = "windows", test))]
mod windows_video;

pub use backend::Backend;
pub use cosmetics::{CosmeticTracks, cosmetic_loop, cosmetic_sequence, cosmetic_tracks};
pub use frame::{AlignedPlanes, Frame, Matrix, ROW_ALIGNMENT};
pub use hevc::Hevc;
#[cfg(not(target_arch = "wasm32"))]
pub use motion::{MotionPlayer, preferred_backend, probe_backend};
pub use packets::Packets;
#[cfg(not(target_arch = "wasm32"))]
pub use player::Player;
pub use sequence::{MIN_FRAME_MS, Sample, Sequence, Track, poster_sample};

/// What a file may ask of the client before it is refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bounds {
    /// The whole file.
    pub max_bytes: usize,
    /// Each side of a frame, in pixels.
    pub max_side: u32,
    /// Limit on decoded frame area, independent of aspect ratio.
    pub pixel_limit: u32,
    /// Frames in one track.
    pub max_samples: u32,
    /// One pass through the sequence, in milliseconds.
    pub max_duration_ms: u32,
    /// When set, a frame of any other size is refused.
    pub exact_side: Option<u32>,
}

impl Bounds {
    /// A profile picture from Central, as Central bounds what it serves
    /// (Central's `central:docs/decisions/picture-animation.md`
    /// §11): 256 × 256, at most 100 frames and 512 KiB. The ten seconds are
    /// Central's bound on the animations it takes in.
    pub const PICTURE: Self = Self {
        max_bytes: 512 * 1024,
        max_side: 256,
        pixel_limit: 256 * 256,
        max_samples: 100,
        max_duration_ms: 10_000,
        exact_side: Some(256),
    };

    /// A separately provisioned sleeve or playmat. Its carrier and its
    /// sequence each have to fit under the same transfer ceiling.
    pub const COSMETIC: Self = Self {
        max_bytes: 16 * 1024 * 1024,
        max_side: 2048,
        pixel_limit: 2_000_000,
        max_samples: 300,
        max_duration_ms: 10_000,
        exact_side: None,
    };

    /// An embedded clip or a loop authenticated against a digest compiled
    /// into the client. A wrong file still has to fail within these bounds.
    pub const SHIPPED_LOOP: Self = Self {
        max_bytes: 32 * 1024 * 1024,
        max_side: 3840,
        pixel_limit: 3840 * 3840,
        max_samples: 2_400,
        max_duration_ms: 30_000,
        exact_side: None,
    };

    /// Validate frame geometry without allocating or trusting a wrapping area.
    #[must_use]
    pub fn contains_frame(&self, width: u32, height: u32) -> bool {
        (1..=self.max_side).contains(&width)
            && (1..=self.max_side).contains(&height)
            && width
                .checked_mul(height)
                .is_some_and(|area| area <= self.max_pixels())
    }

    /// The most pixels one frame may hold, which the decoder is told.
    #[must_use]
    pub fn max_pixels(&self) -> u32 {
        self.max_side
            .saturating_mul(self.max_side)
            .min(self.pixel_limit)
    }
}

/// Why a file was not played. Every refusal is final for that file: the
/// caller shows the still instead.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum Error {
    /// The file is larger than its [`Bounds`] allow.
    #[error("the file is {0} bytes, more than its bounds allow")]
    TooLarge(usize),
    /// A box's length runs past its parent, or a field past its box.
    #[error("a box is cut short: {0}")]
    Truncated(&'static str),
    /// The structure is not an AVIF image sequence this crate plays.
    #[error("not a playable image sequence: {0}")]
    Unsupported(&'static str),
    /// A stated size, count or duration is outside the [`Bounds`].
    #[error("outside the bounds: {0}")]
    OutOfBounds(&'static str),
    /// The decoder refused a sample or made a frame the track did not declare.
    #[error("the decoder failed: {0}")]
    Decode(&'static str),
}

//! A phone's stand-in for `helper`: it starts no second process, and the
//! film of a stranger is decoded nowhere else. So a picture that moves
//! stands still here: its film is never fetched ([`PLAYS`]), and one asked
//! for anyway is refused.

use std::time::Duration;

/// A phone plays no moving picture.
pub const PLAYS: bool = false;

/// There is no helper's process that could step aside.
pub fn step_aside() {}

/// No film is downloaded, so none may hold a byte.
pub const MAX_FILM_BYTES: usize = 0;

/// Nothing is decoded, so nothing is waited for.
pub const DEADLINE: Duration = Duration::ZERO;

/// The frames `helper` would answer.
#[derive(Debug)]
pub struct Frames {
    /// Each frame, straight RGBA.
    pub rgba: Vec<Vec<u8>>,
    /// How long each is shown, in milliseconds.
    pub durations: Vec<u32>,
}

/// The decoder there is none of.
#[derive(Debug)]
pub struct NoDecoder;

/// The decoder's process.
///
/// # Errors
/// Always: a phone starts none.
pub fn command() -> Result<NoDecoder, NoDecoder> {
    Err(NoDecoder)
}

/// A film's frames.
///
/// # Errors
/// Always, as [`command`].
pub fn decode(decoder: NoDecoder, _: &[u8], _: Duration) -> Result<Frames, NoDecoder> {
    Err(decoder)
}

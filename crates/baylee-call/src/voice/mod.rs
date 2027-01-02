//! Voices, one channel at 48 kHz.

mod care;
mod hear;
mod mouth;
mod speak;

pub use care::{Care, Losses};
pub use hear::{Account, Ear, Packet};
pub use mouth::{Mouth, Treatment};
pub use speak::{Plan, Speaker};

/// Samples a second.
pub const RATE: u32 = 48_000;
/// Samples in the 20 ms one packet carries.
pub const FRAME: usize = 960;
/// Samples in the 10 ms the loudspeaker takes at a time.
pub const STEP: usize = 480;

#[cfg(test)]
pub(crate) mod tests;

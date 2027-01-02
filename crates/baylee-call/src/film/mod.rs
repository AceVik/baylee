//! The pictures of a call.
//!
//! | What | Where |
//! | --- | --- |
//! | How large they are, how many come and what they may weigh | [`ladder`] |

// Bits and milliseconds, far below where a number of this kind rounds.
#[allow(clippy::cast_precision_loss)]
pub mod ladder;
#[cfg(test)]
#[allow(clippy::cast_precision_loss)]
mod tests;

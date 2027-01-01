//! Everything a voice goes through between microphone and speaker.
#![allow(
    clippy::cast_precision_loss,
    reason = "what is counted here are samples, bins and steps, far fewer than a float can tell apart"
)]

pub mod denoise;
pub mod echo;

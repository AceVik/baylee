//! Sound for the client: recordings people send each other, the voices of a
//! call, and the files our music comes in.
//!
//! Everything works on one channel at 48 kHz in frames of 10 ms, reads no
//! clock and opens no device.

#![allow(
    clippy::cast_precision_loss,
    reason = "what is counted here are samples, bins and steps, far fewer than a float can tell apart"
)]

// PLATFORM(browser): a browser brings its own suppression of noise and echo.
#[cfg(not(target_arch = "wasm32"))]
pub mod denoise;
// PLATFORM(browser): as above.
#[cfg(not(target_arch = "wasm32"))]
pub mod echo;
// PLATFORM(browser): as above.
#[cfg(not(target_arch = "wasm32"))]
pub mod level;
pub mod loudness;
pub mod ogg;
pub mod recording;
pub mod resample;
pub mod stretch;

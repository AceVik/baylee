//! Calls between two contacts: their voices, their pictures, and the line
//! between them.
//!
//! Nothing here knows the game, opens a device or reads a clock: what comes
//! in says when it came, so that a test runs an hour of a bad line in seconds.

// PLATFORM(browser): a browser brings calls of its own.
#![cfg(not(target_arch = "wasm32"))]
#![forbid(unsafe_code)]

pub mod film;
pub mod ring;
pub mod talk;
pub mod voice;
pub mod wire;

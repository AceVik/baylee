//! Runs calls on this machine.
//!
//! `baylee-call` knows what a call is and nothing of the world. Here are the
//! world's parts: the sockets, the devices, the threads and the clock. The
//! game holds a [`Phone`], tells it what the player wants, and is told what
//! happens.

// PLATFORM(browser): a browser brings a line and devices of its own.
#![cfg(not(target_arch = "wasm32"))]
#![deny(unsafe_code)]

mod desk;
// Sizes, times and weights of pictures, far below where an `f32` rounds.
#[allow(clippy::cast_precision_loss)]
pub mod film;
mod first;
mod net;
pub mod sound;
pub mod tape;
#[cfg(test)]
mod tests;

pub use baylee_audio::denoise::Strength;
pub use baylee_call::ring::{Device, End, Stage};
pub use baylee_call::talk::State;
pub use baylee_call::voice::Treatment;
pub use baylee_call::wire::Coding;
pub use desk::{Look, News, Order, Phone};
pub use net::{Closed, Dig, Door, Enter, Seat, Tunnel};

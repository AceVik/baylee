//! baylee-engine-server — the process a game actually lives in.
//!
//! The program is `main.rs`: it dials the gateway back and runs the clocks.
//! The game itself is [`EngineRunner`], frames in and frames out with no
//! socket in it, and lives in `baylee-engine-runner`, which a LAN party's
//! local engine links as well. This library names it again, so that what
//! drives a hosted game reads it from the server that hosts it.
#![deny(unsafe_code)]
#![warn(missing_docs)]

pub use baylee_engine_runner::*;

mod link;
mod progress;
pub use link::{deliver, send_batch};
pub use progress::Progress;

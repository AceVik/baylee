//! The card cache's passive fill, on this machine: the threads, the disk and
//! what a draw tells it. What it does and why is
//! `baylee_client_core::cachefill`; what a player sees of it is
//! `lobby::card_fill`.
//!
//! The lobby tells this module what it wants ([`steer`]) and reads how it goes
//! ([`read`]), a few times a second at most and through one short lock. The
//! work happens on the workers' own threads: nothing here is on the frame
//! path, and a picture it fetches goes to the cache file and no further. No
//! bytes are decoded and no texture is made until a draw asks for the card.
//!
//! A browser has no disk cache of ours and a phone is not offered the fill, so
//! no worker starts on those, and in a browser every entry point is a no-op.

use baylee_client_core::cachefill::{Fill, Progress, Steering};

pub mod courier;
// PLATFORM(browser, mobile): only a desktop is offered the fill, so only it has the workers.
#[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
pub mod worker;

/// Whether there is a cache of ours to fill.
// PLATFORM(browser): the browser keeps the pictures, and its own cache is its own affair.
const CACHED_HERE: bool = !cfg!(target_arch = "wasm32");

/// Starts the workers. Only a player's client calls this
/// (`standalone::run`), so no test and no bench fetches anything; and never a
/// driven build, because a harness's run has to stay measurable, and an agent
/// driving a client must not start bulk traffic to anybody.
pub fn start() {
    // PLATFORM(browser, mobile): as `worker`.
    #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
    if !cfg!(feature = "dev-control") {
        worker::start(courier::shared(), crate::artreader::art_cache());
    }
}

/// Tells the fill what the client wants now.
pub fn steer(steering: Steering) {
    // A driven client has no workers ([`start`]): left to say it is checking
    // for ever, it would stand the header's mark in every photograph. Nor do
    // the lobby's tests, whose apps would steer one process-wide fill at once.
    if CACHED_HERE && !cfg!(any(test, feature = "test-support", feature = "dev-control")) {
        courier::shared().with(|fill, now| fill.steer(steering, now));
    }
}

/// How the fill stands.
#[must_use]
pub fn read() -> Progress {
    if CACHED_HERE {
        courier::shared().with(Fill::progress)
    } else {
        Progress::default()
    }
}

/// The player said to try again after a stop.
pub fn retry() {
    if CACHED_HERE {
        courier::shared().with(Fill::retry);
    }
}

/// The player asked for the cache to be emptied.
pub fn empty() {
    if CACHED_HERE {
        courier::shared().with(|fill, _| fill.empty());
    }
}

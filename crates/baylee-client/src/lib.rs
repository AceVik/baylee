//! baylee-client — the Bevy duel client: the screens around the table.
//!
//! # Shape
//!
//! The client is two crates, so the compiler builds both halves at once. The
//! duel itself — the table, the HUD, input, the host, the shell kit and every
//! material — is `baylee-client-table`, and this crate re-exports all of it,
//! so `baylee_client::hud` and `crate::hud` still name it. What stands
//! around the table lives here: the lobby, the social window, the deck
//! builder, the settings screens, the report form, the updater, the arrival
//! curtain, music, the Advent duel and the dev-control harness.
//!
//! The edge runs one way. This crate reads and writes the table's state; the
//! table never names a module of this one, and what it needs to know of the
//! screens around it is told to it (`outside`, `journey`, the menu slots,
//! the Tab-order registry). `crates/baylee-client/CLAUDE.md` says how.

#![warn(missing_docs)]
// The client converts small counts (seats, cards in a lane, list indices) to
// floats for layout. All are bounded by what fits on a table.
#![allow(clippy::cast_precision_loss)]
// Bevy's system-param contract takes `Res`, `Query` and friends by value —
// they *are* the parameter, and a reference to one is not a system param at
// all. The lint cannot see that, and firing it on every system would bury the
// cases where it is right.
#![allow(clippy::needless_pass_by_value)]
// macOS's linker says the test binary's `__eh_frame` is past the 16 MB a
// compact unwind entry can point into (45.7 MB in a gate-profile client,
// 16.12.2026). With panic=unwind, rustc's async unwind tables put CFI in
// every epilogue, and LLVM gives compact unwind only to C++'s personality, so
// nearly every function keeps a DWARF entry. That slows a panic's unwinding
// and nothing else. The cure would change every macOS build's codegen
// (`-Cforce-unwind-tables=no`), so the linker is heard everywhere but in this
// crate's unwinding macOS test binary.
#![cfg_attr(
    all(test, target_os = "macos", panic = "unwind"),
    allow(linker_messages)
)]

// The tests look cards up, so their binary holds the pool.
#[cfg(test)]
use baylee_cards_pool as _;

pub use baylee_client_table::*;

pub(crate) mod advent_duel;
mod arrival;
pub mod buildui;
#[cfg(test)]
mod colourcheck;
#[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
pub mod cosmetic_frames;
pub(crate) mod cursor;
// How the player paid for things, sent to the game's gateway for the Mana-AI (#574).
pub(crate) mod account;
// PLATFORM(android): Java calls it.
#[cfg(target_os = "android")]
mod activity;
#[cfg(not(target_os = "android"))]
mod activity {
    // The device back end asks the system when opening its input stream.
    pub(crate) fn microphone(stopped: impl Fn() -> bool) -> Option<()> {
        (!stopped()).then_some(())
    }
    // Nothing else without a window to draw in knows how.
    #[allow(dead_code)]
    pub(crate) fn stay_on(_: bool) {}
}
pub(crate) mod adventure_marks;
/// The dev-control harness. Native dev builds only; see the module docs for
/// why it is a compile-time feature rather than a runtime switch.
#[cfg(all(feature = "dev-control", not(target_arch = "wasm32")))]
pub mod devctl;
pub(crate) mod filepick;
/// `baylee:` links from the website: how they reach the client.
pub mod links;
pub mod lobby;
mod log_assistant;
pub(crate) mod mana_compare_sender;
pub(crate) mod mana_sender;
pub mod music;
pub(crate) mod notices;
// Profile pictures from Baylee Central.
// PLATFORM-TODO(browser): a page starts no process for a moving one, but the browser's own
// decoder is as good a wall; until then a seat shows letters, and no rank badge on arrival.
#[cfg(not(target_arch = "wasm32"))]
pub mod portraits;
pub(crate) mod raise;
pub mod report;
pub(crate) mod reward;
#[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
mod seat_api;
// PLATFORM-TODO(browser): the bridge program `tableseats` starts, which is still left out there.
#[cfg_attr(target_arch = "wasm32", allow(dead_code))]
pub(crate) mod seatbin;
pub mod seatpanel;
pub mod settingsui;
pub mod social;
mod staging;
pub mod standalone;
pub(crate) mod tablellm;
pub(crate) mod tableseats;
pub(crate) mod testversion;
pub mod update;
#[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
pub(crate) mod world;
mod zone_assistant;

pub use lobby::{LobbyPlugin, LobbyState};

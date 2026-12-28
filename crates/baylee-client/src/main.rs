//! Standalone duel client.
//!
//! Everything it does is [`baylee_client::standalone::run`]. The body sits in
//! the library because a phone never calls `main`: Android loads a shared
//! object and calls `android_main`, so the same three steps have to be
//! reachable from somewhere that is not a binary.
//!
//! A Windows release build opens no console beside its window; `--console`
//! asks for one (`baylee_client::console`).
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
// macOS's linker says `__eh_frame` is past the 16 MB a compact unwind entry
// can point into (45.7 MB in a gate-profile client, 16.12.2026). With
// panic=unwind, rustc's async unwind tables put CFI in every epilogue, and
// LLVM gives compact unwind only to C++'s personality, so nearly every
// function keeps a DWARF entry. That slows a panic's unwinding and nothing
// else; `dist` (panic=abort) links without the warning. The cure would change
// every macOS build's codegen (`-Cforce-unwind-tables=no`), so the linker is
// heard everywhere but in this program's unwinding macOS builds.
#![cfg_attr(all(target_os = "macos", panic = "unwind"), allow(linker_messages))]

/// A `dev-control` build counts its allocations for `/perf`
/// (`devctl::perf`); every other build keeps the system allocator untouched.
// Looks cards up, so this program holds the pool (`baylee-cards-pool`).
use baylee_cards_pool as _;
#[cfg(feature = "dev-control")]
#[global_allocator]
static ALLOCATOR: baylee_client::devctl::CountingAlloc = baylee_client::devctl::CountingAlloc;

// PLATFORM(browser, mobile): a page and a phone give a program no arguments, and neither
// starts it again as a helper of its own.
#[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
mod started;

fn main() {
    // PLATFORM(browser, mobile): see `started`.
    #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
    if started::for_something_else() {
        return;
    }
    #[cfg(target_arch = "wasm32")]
    if web_sys::window().is_none() {
        return; // spike: an instance inside a worker draws nothing
    }
    baylee_client::console::open_if_asked();
    baylee_client::standalone::run();
}

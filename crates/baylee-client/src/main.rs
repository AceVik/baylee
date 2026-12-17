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
#[cfg(all(feature = "dev-control", not(target_arch = "wasm32")))]
#[global_allocator]
static ALLOCATOR: baylee_client::devctl::CountingAlloc = baylee_client::devctl::CountingAlloc;

fn main() {
    // "Restart now" leaves this executable behind as a helper that starts
    // the client again once this one has ended; that process is nothing
    // else, so it returns before the client opens anything.
    #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
    {
        if std::env::args_os().skip(1).eq(["--check-local-engine"]) {
            if let Err(error) = baylee_local_host::check_engine() {
                eprintln!("{error}");
                std::process::exit(1);
            }
            return;
        }
        if mcp_if_requested() {
            return;
        }
        // Network AVIFs are decoded by this executable started again as a
        // child. Neither helper opens the client, the updater or a window.
        if baylee_client::portraits::helper_if_asked()
            || baylee_client::cosmetic_frames::helper_if_asked()
        {
            return;
        }
        // What the updater's first check is timed from.
        baylee_client::update::native::mark_start();
        if baylee_client::update::native::helper_if_asked() {
            return;
        }
    }
    baylee_client::console::open_if_asked();
    baylee_client::standalone::run();
}

#[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
fn mcp_if_requested() -> bool {
    let mut args = std::env::args_os().skip(1);
    let flag = args.next();
    let result = match flag.as_deref().and_then(std::ffi::OsStr::to_str) {
        Some("--mcp-seat") => mcp_argument(args).and_then(|id| baylee_client_mcp::seat::serve(&id)),
        #[cfg(feature = "dev-control")]
        Some("--mcp-dev") => mcp_argument(args)
            .and_then(|port| {
                port.parse()
                    .map_err(|_| "Specify a loopback fixture port.".into())
            })
            .and_then(baylee_client_mcp::dev::serve),
        _ => return false,
    };
    if let Err(message) = result {
        eprintln!("{message}");
        std::process::exit(1);
    }
    true
}

#[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
fn mcp_argument(mut args: impl Iterator<Item = std::ffi::OsString>) -> Result<String, String> {
    match (args.next(), args.next()) {
        (Some(arg), None) => arg
            .into_string()
            .map_err(|_| "Invalid MCP argument.".into()),
        _ => Err("Specify exactly one MCP argument.".into()),
    }
}

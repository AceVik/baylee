//! `started` for a page and a phone, where nobody gives a program arguments.

/// Whether this start is not the game's. A page may load this module once more in a
/// worker, to run a table's rules there: that instance opens no window and draws nothing.
#[must_use]
pub fn for_something_else() -> bool {
    // PLATFORM(browser): only a page has workers, and a worker has no window.
    #[cfg(target_arch = "wasm32")]
    return web_sys::window().is_none();
    #[cfg(not(target_arch = "wasm32"))]
    false
}

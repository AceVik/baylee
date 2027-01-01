//! `started` for a page and a phone, where nobody gives a program arguments.

/// Whether this start is not the game's. A page may load this module once more in a
/// worker, to run a table's rules there: that instance opens no window and draws nothing.
#[must_use]
pub fn for_something_else() -> bool {
    // PLATFORM(browser): only a page has workers, and a worker has no window.
    #[cfg(target_arch = "wasm32")]
    {
        let Some(window) = web_sys::window() else {
            return true;
        };
        // The same files serve live's page and staging's: the address decides.
        let origin = window.location().origin().ok();
        let here = baylee_client_core::deployment::of_page(origin.as_deref());
        baylee_client_core::deployment::choose(here);
        false
    }
    #[cfg(not(target_arch = "wasm32"))]
    false
}

//! What kind of device this is, for the few words that depend on it.

/// Whether the device is worked by touch first: a phone or a tablet, as an app
/// and in its browser alike. A laptop with a touch screen is not, and neither
/// is any desktop, whatever the width of its window.
///
/// In a browser that is the primary pointer's accuracy, as CSS has it. Not
/// `any-pointer`, which every laptop with a touch screen answers, and not
/// `hover`, which some phones claim to have.
///
/// The notice that touch play is still a test version asks here, so an app and
/// a browser on the same phone say the same.
#[must_use]
pub fn touch_first() -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        web_sys::window()
            .and_then(|window| window.match_media("(pointer: coarse)").ok().flatten())
            .is_some_and(|query| query.matches())
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        cfg!(any(target_os = "android", target_os = "ios"))
    }
}

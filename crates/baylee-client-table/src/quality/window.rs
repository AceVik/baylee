//! What a window's system says by itself, under the names a page has to find
//! it out by (`page.rs`).

use std::borrow::Cow;

use bevy::prelude::Entity;
use bevy::render::renderer::RenderAdapterInfo;

/// Whether the client stands in a page.
pub(super) const WEB: bool = false;

/// Nothing stands around a window: its own focus counts.
pub(super) const fn has_focus() -> Option<bool> {
    None
}

/// The graphics card's name.
pub(super) fn gpu_name(adapter: &RenderAdapterInfo) -> Cow<'_, str> {
    Cow::Borrowed(&adapter.name)
}

/// Whether multisampling costs its number of samples here. No graphics card
/// does that by itself.
pub(super) const fn shades_every_sample() -> bool {
    false
}

/// Winit knows the monitor or nobody does.
pub(super) const fn refresh_mhz(_now: f64) -> Option<u32> {
    None
}

/// What the system says of a window that was put away.
pub(super) fn minimised(window: Entity) -> bool {
    bevy::winit::WINIT_WINDOWS.with_borrow(|ww| {
        ww.get_window(window)
            .and_then(|win| win.is_minimized())
            .unwrap_or(false)
    })
}

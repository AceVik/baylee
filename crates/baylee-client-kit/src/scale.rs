//! One UI coordinate space, with a minimum desktop canvas and a 4K table step.
//!
//! Below 1280 × 720 desktop layouts keep that minimum area and scale down
//! uniformly. OS DPI stays untouched; event coordinates are converted at
//! UI boundaries. Web/mobile retain their existing responsive layouts.
//!
//! Past 1920 × 1080 the shell draws a step larger (`shellkit::metrics::
//! screen_scale`); the table's HUD takes the same step, but not by
//! multiplying its hundreds of lengths. While a table is open Bevy's
//! [`UiScale`] carries the step, so every `Val::Px`, every font size and the
//! UI's own picking grow together. Back in the lobby only the minimum-canvas
//! fit remains (the shell handles its own big-screen scale). The one thing that must not grow is a position read
//! off the 3D projection: a seat bar is pinned to its seat. So every place
//! the table's HUD reads the window does it through [`space`], the window in
//! UI units (the window over the scale), and a `Lens` built on that size
//! answers in UI units too; drawn at the scale, they land back on the felt.
//! The 3D canvas reads the same space, so the felt makes room for the taller
//! hand zone and the table is framed as it is on a 1080p window.
//!
//! The system that applies the scale (`follow_the_window`) stays with the
//! table in `hud::scale`, which re-exports everything here.

use crate::metrics::screen_scale;
use crate::size::{Platform, TextSize, Viewport};
use bevy::prelude::*;

/// Minimum desktop layout canvas. Smaller windows scale the complete UI,
/// including its picking, instead of entering increasingly cramped layouts.
pub const DESKTOP_MIN: Vec2 = Vec2::new(1280.0, 720.0);

/// Uniform desktop shrink factor; mobile and web retain their own layouts.
/// A minimized/zero-size window keeps a finite, nonzero scale.
#[must_use]
pub fn fit_scale(window: Vec2, platform: Platform) -> f32 {
    if platform != Platform::Desktop || !window.is_finite() || window.min_element() <= 0.0 {
        return 1.0;
    }
    (window / DESKTOP_MIN).min_element().min(1.0)
}

/// Desktop shell canvas before the table's additional big-screen scale.
#[must_use]
pub fn desktop_space(window: &Window, ui: Option<&UiScale>) -> Vec2 {
    // Read the applied scale, including in isolated plugin tests. Without
    // the scaling system installed, layout must match the unscaled UI.
    let size = Vec2::new(window.width(), window.height());
    size / ui.map_or(1.0, |scale| scale.0.clamp(f32::EPSILON, 1.0))
}

/// Dimensions of [`desktop_space`] for shell layout builders.
#[must_use]
pub fn desktop_dimensions(window: &Window, ui: Option<&UiScale>) -> (f32, f32) {
    let size = desktop_space(window, ui);
    (size.x, size.y)
}

/// How much larger the table's HUD draws on a window this size (logical
/// pixels): the shell's big-screen step at the default text step, because the
/// table does not follow the text step. 1 up to 1920 × 1080, 1.25 at
/// 2560 × 1440, 1.75 at 3840 × 2160.
#[must_use]
pub fn table_scale(window: Vec2) -> f32 {
    screen_scale(Viewport::desktop(window.x, window.y), TextSize::M)
}

/// The window in the HUD's units: its logical size over the UI scale.
#[must_use]
pub fn space(window: &Window, ui: Option<&UiScale>) -> Vec2 {
    Vec2::new(window.width(), window.height()) / ui.map_or(1.0, |ui| ui.0.max(f32::EPSILON))
}

/// [`space`] of the window, if there is one.
#[must_use]
pub fn window_space(windows: &Query<&Window>, ui: Option<&UiScale>) -> Option<Vec2> {
    windows.single().ok().map(|window| space(window, ui))
}

/// A cursor (logical window pixels) in the HUD's units.
#[must_use]
pub fn cursor(window: &Window, ui: Option<&UiScale>) -> Option<Vec2> {
    window
        .cursor_position()
        .map(|at| at / ui.map_or(1.0, |ui| ui.0.max(f32::EPSILON)))
}

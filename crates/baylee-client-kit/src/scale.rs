//! One UI coordinate space, with a minimum desktop canvas and a 4K table step.
//!
//! Below 1280 × 720 native layouts keep that minimum area and scale down
//! uniformly. OS DPI stays untouched; event coordinates are converted at
//! UI boundaries. Web retains its existing responsive layout.
//!
//! A phone held sideways is the exception (28.12.2026): squeezed into that
//! canvas its text is eight points high and its targets twenty-four. In the
//! app and on a page alike the shell gives it a canvas of its own
//! ([`PHONE_CANVAS`]), in the `Phone` frame, and `ShellMetrics` sizes what is
//! pressed and read by the points a unit of it is worth.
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
use crate::size::{InputClass, PHONE_HEIGHT, Platform, TextSize, Viewport};
use bevy::prelude::*;

/// Minimum native layout canvas. Smaller windows scale the complete UI,
/// including its picking, instead of entering increasingly cramped layouts.
pub const DESKTOP_MIN: Vec2 = Vec2::new(1280.0, 720.0);

/// Scale the native canvas uniformly, including landscape touch devices.
/// A minimized/zero-size window keeps a finite, nonzero scale.
#[must_use]
pub fn fit_scale(window: Vec2, platform: Platform) -> f32 {
    if platform == Platform::Web || !window.is_finite() || window.min_element() <= 0.0 {
        return 1.0;
    }
    (window / DESKTOP_MIN).min_element().min(1.0)
}

/// The height a phone's shell is laid out in. More of it fits than at the
/// glass's own 360 to 430 points, and body text of 15 units is still 12
/// points high at 390.
pub const PHONE_CANVAS: f32 = 480.0;

/// The least a unit of a phone's canvas is worth, in window points: a low
/// screen gets a lower canvas rather than smaller letters. Every size that
/// has to hold in points on a phone is held to this one.
pub const PHONE_UNIT: f32 = 0.8;

/// Whether this window is a phone's, held sideways and worked by a finger:
/// what [`crate::size::Frame::Phone`] is on a glass. A desktop window as
/// small as that keeps the desktop's canvas while a mouse works it.
#[must_use]
pub fn is_phone(window: Vec2, input: InputClass) -> bool {
    input == InputClass::Touch && window.y > 0.0 && window.y < PHONE_HEIGHT
}

/// The scale the shell draws at in a window: a phone's canvas on a phone,
/// a point for a unit on any larger glass a finger works, so 44 units are 44
/// points there too, else [`fit_scale`]. `usable` is what the camera's cutout
/// leaves of `window`.
#[must_use]
pub fn shell_scale(window: Vec2, usable: Vec2, platform: Platform, input: InputClass) -> f32 {
    if is_phone(window, input) && usable.is_finite() && usable.min_element() > 0.0 {
        return (usable.y / PHONE_CANVAS).clamp(PHONE_UNIT, 1.0);
    }
    if input == InputClass::Touch {
        return 1.0;
    }
    fit_scale(usable, platform)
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

#[cfg(test)]
mod tests {
    use super::*;

    fn shell(w: f32, h: f32, platform: Platform, input: InputClass) -> f32 {
        shell_scale(Vec2::new(w, h), Vec2::new(w, h), platform, input)
    }

    /// The app and the page give one phone one canvas, a lower glass gets a
    /// lower canvas before its letters shrink, and none is ever squeezed
    /// under four fifths.
    #[test]
    fn a_phone_has_a_canvas_of_its_own() {
        for platform in [Platform::Mobile, Platform::Web, Platform::Desktop] {
            for (w, h, want) in [
                (844.0, 390.0, 390.0 / 480.0),
                (915.0, 412.0, 412.0 / 480.0),
                (800.0, 360.0, PHONE_UNIT),
                (640.0, 331.0, PHONE_UNIT),
                (1000.0, 490.0, 1.0),
            ] {
                let scale = shell(w, h, platform, InputClass::Touch);
                assert!((scale - want).abs() < 1e-6, "{w} x {h}: {scale}");
                assert!(
                    h / scale < PHONE_HEIGHT,
                    "{w} x {h} leaves the phone's frame"
                );
            }
        }
        // What the cutout takes comes off the canvas, not off the letters.
        let (window, usable) = (Vec2::new(852.0, 393.0), Vec2::new(734.0, 372.0));
        let scale = shell_scale(window, usable, Platform::Mobile, InputClass::Touch);
        assert!((scale - PHONE_UNIT).abs() < 1e-6);
    }

    /// Under a mouse every window keeps the canvas it had, and a finger on
    /// anything larger than a phone gets a point for a unit: a tablet, a
    /// desktop with a touch screen, a page, a phone held upright.
    #[test]
    fn nothing_but_a_phone_changes_its_canvas() {
        for (w, h) in [
            (1180.0, 820.0),
            (960.0, 600.0),
            (1280.0, 720.0),
            (1920.0, 1080.0),
        ] {
            for platform in [Platform::Mobile, Platform::Web, Platform::Desktop] {
                let was = fit_scale(Vec2::new(w, h), platform);
                for (input, want) in [(InputClass::Pointer, was), (InputClass::Touch, 1.0)] {
                    let is = shell(w, h, platform, input);
                    assert!((is - want).abs() < 1e-6, "{w} x {h} {platform:?} {input:?}");
                }
            }
        }
        let mouse = shell(844.0, 390.0, Platform::Desktop, InputClass::Pointer);
        assert!((mouse - 390.0 / 720.0).abs() < 1e-6);
        let upright = shell(390.0, 844.0, Platform::Web, InputClass::Touch);
        assert!((upright - 1.0).abs() < 1e-6);
        for (w, h) in [
            (0.0, 0.0),
            (f32::NAN, 390.0),
            (844.0, f32::NAN),
            (844.0, 0.0),
        ] {
            let scale = shell(w, h, Platform::Mobile, InputClass::Touch);
            assert!((scale - 1.0).abs() < 1e-6, "{w} x {h}: {scale}");
        }
    }
}

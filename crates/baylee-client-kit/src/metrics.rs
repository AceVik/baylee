//! Every size a shell screen takes, in one place (the shell design, §8).
//!
//! The lobby's `Metrics::of(width)` is also read by table UI (the burger
//! menu, the report form over the table) and stays as it is; shell screens
//! read [`ShellMetrics::of`] instead: today's values multiplied by the text
//! step's factor, with floors where a finger or a small screen needs them.
//! A test holds the 3D table and its felt off it (`lint::the_table_never_reads_the_shell_s_metrics`); the table's HUD may read it.
//!
//! Every length a shell module writes goes through [`ShellMetrics::px`]
//! (scaled) or [`px_fixed`] (hairlines, the focus ring, gutters, the QR
//! module, the 44-px hit area); a bare `px(` with a number in a shell module
//! is a test failure (`lint`).

use super::phone;
use super::scale::{PHONE_UNIT, is_phone, shell_scale};
use super::size::{Frame, InputClass, TextSize, Viewport};
use super::tokens;
use bevy::prelude::*;

/// A length that does not follow the text step.
#[must_use]
pub const fn px_fixed(n: f32) -> Val {
    Val::Px(n)
}

/// The widest window (effective, at the text step) and the tallest one the
/// shell draws at its own sizes; past them it scales up.
pub const SCALE_FROM: (f32, f32) = (1920.0, 1080.0);
/// The most the big-screen scale grows (a 3840-wide window).
pub const SCALE_MAX: f32 = 1.75;

/// How much larger the shell draws on a big window: a 2560 × 1440 window
/// reads 1.25, a 3840 × 2160 one 1.75, anything up to 1920 × 1080 (and
/// every Phone, Compact or Narrow window) 1. Proportional to the smaller of
/// the width (effective, so a large text step does not scale twice) and the
/// height over [`SCALE_FROM`], three quarters of the way, and stepped in
/// eighths so that a resize rebuilds the lobby only when a step is crossed.
#[must_use]
pub fn screen_scale(view: Viewport, step: TextSize) -> f32 {
    if !matches!(Frame::classify(view, step), Frame::Wide | Frame::Vast) {
        return 1.0;
    }
    let wide = view.width / step.factor() / SCALE_FROM.0;
    let tall = view.height / SCALE_FROM.1;
    let over = wide.min(tall) - 1.0;
    let raw = (1.0 + over * 0.75).clamp(1.0, SCALE_MAX);
    (raw * 8.0).round() / 8.0
}

/// The least height, at the default step, with room for two rows of a room's
/// full seat cards over five lines of its chat.
pub const TWO_ROWS_FROM: f32 = 1024.0;

/// What a shell screen is sized by.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct ShellMetrics {
    /// The size class.
    pub frame: Frame,
    /// Finger or pointer.
    pub input: InputClass,
    /// Lower than [`TWO_ROWS_FROM`]: what stands in rows is drawn lower.
    pub low: bool,
    /// The text step.
    pub step: TextSize,
    /// The step's factor times [`Self::scale`]: what every scaled length is
    /// multiplied by.
    pub factor: f32,
    /// The big-screen scale ([`screen_scale`]): 1 up to a 1920 × 1080
    /// window, a step up on the large ones.
    pub scale: f32,
    /// Screen titles.
    pub h1: f32,
    /// Panel headings (`shell.head`).
    pub head: f32,
    /// Body text (`shell.text`).
    pub text: f32,
    /// Captions, meta lines, the artist's credit (`shell.small`).
    pub small: f32,
    /// A control's height: 44, or 36 under a pointer at the small steps.
    pub control: f32,
    /// What stands for a hit area's least side in the layout: 44 points under
    /// Touch whatever the step, else the control's height. A phone draws it
    /// as low as its controls, and a finger's 44 points reach beyond that
    /// (`ui_button::REACH`).
    pub hit: f32,
    /// A one-line text field's height.
    pub field: f32,
    /// The air beside a text field's words.
    pub field_pad: f32,
    /// Padding inside a panel.
    pub pad: f32,
    /// The gap between stacked controls.
    pub gap: f32,
    /// The body's padding and the gap between its panels.
    pub body: f32,
    /// A list row's pitch (`shell.row`).
    pub row: f32,
    /// A deck tile's height.
    pub tile: f32,
    /// The header's height.
    pub header: f32,
    /// The widest a form-like body grows.
    pub body_max: f32,
    /// The widest a collection (tiles, rows) grows.
    pub collection_max: f32,
    /// Which family of colours a kit of these sizes draws in.
    pub hour: crate::look::Hour,
}

impl ShellMetrics {
    /// The same sizes in the blue hour's colours: the advent calendar and what
    /// the kit draws over the game table.
    #[must_use]
    pub const fn at_dusk(mut self) -> Self {
        self.hour = crate::look::Hour::Dusk;
        self
    }

    /// Whether these are a phone's under a finger, whose floors are held in
    /// points of its glass (`scale::PHONE_UNIT`).
    #[must_use]
    pub fn on_a_phones_glass(&self) -> bool {
        self.frame == Frame::Phone && self.touch()
    }

    /// The metrics for a window at a text step.
    #[must_use]
    pub fn of(view: Viewport, step: TextSize) -> Self {
        Self::measured(view, step, 1.0)
    }

    /// The metrics for a window whose UI is already drawn `ui` times larger
    /// (Bevy's `UiScale`, which the table HUD sets: `hud::scale`): the
    /// big-screen step that scale already applies is taken out, so a shell
    /// panel over the table is drawn the size it is in the lobby. `view` is
    /// the window itself, in logical pixels.
    #[must_use]
    pub fn under(view: Viewport, step: TextSize, ui: f32) -> Self {
        let window = Vec2::new(view.width, view.height);
        let fit = if is_phone(window, view.input) {
            // The canvas the lobby has on this phone, whatever the table's.
            shell_scale(window, window, view.platform, view.input)
        } else {
            ui.clamp(f32::EPSILON, 1.0)
        };
        Self::measured(
            Viewport {
                width: view.width / fit,
                height: view.height / fit,
                ..view
            },
            step,
            ui / fit,
        )
    }

    fn measured(view: Viewport, step: TextSize, ui: f32) -> Self {
        let frame = Frame::classify(view, step);
        let scale = screen_scale(view, step) / ui.max(f32::EPSILON);
        let f = step.factor() * scale;
        let touch = view.input == InputClass::Touch;
        // Today's three rows (`lobby::Metrics::of`), as the default step's (M) values.
        let (h1, head, text, small) = match frame {
            // A phone's headings are a step over its text and no more.
            Frame::Phone if touch => (19.0, 17.0, 15.0, 12.5),
            Frame::Phone => (22.0, 18.0, 15.0, 12.5),
            Frame::Compact | Frame::Narrow => (22.0, 18.0, 15.0, 11.5),
            Frame::Wide | Frame::Vast => (26.0, 22.0, 16.0, 12.5),
        };
        let on_a_phone = frame == Frame::Phone;
        // So many window points in the units of a phone's canvas, which are
        // worth less than one each (`scale::PHONE_UNIT`).
        let points = |n: f32| n / PHONE_UNIT * scale;
        // What a phone's finger presses grows with the step and never
        // shrinks with it.
        let pressed = |n: f32| (n * f).max(n * scale);
        let glass = on_a_phone && touch;
        // Floors (§2.3, §8): on a phone's glass body 12 points and small 11;
        // elsewhere body 13 under a finger, small 9 on a desktop, and 12 in a
        // phone's frame under a pointer (N4-5); headings never below body.
        let text_floor = match (glass, on_a_phone || touch) {
            (true, _) => points(12.0),
            (false, true) => 13.0,
            (false, false) => 0.0,
        };
        let small_floor = match (glass, on_a_phone || touch) {
            (true, _) => points(11.0),
            (false, true) => 12.0,
            (false, false) => 9.0,
        };
        let text = (text * f).max(text_floor);
        let small = (small * f).max(small_floor);
        let head = (head * f).max(text + 2.0);
        let h1 = (h1 * f).max(head + 2.0);
        // `tap = max(touch ? 44 : 36, 44 × factor)` (§8), and on a phone's
        // glass what a phone draws a control at.
        let control = match (glass, touch) {
            (true, _) => pressed(phone::CONTROL),
            (false, true) => tokens::HIT.max(tokens::HIT * f),
            (false, false) => 36.0_f32.max(tokens::HIT * f),
        };
        let hit = if touch && !glass {
            control.max(tokens::HIT)
        } else {
            control
        };
        let (pad, body) = match frame {
            Frame::Phone if glass => (phone::PAD, phone::BODY),
            Frame::Phone => (10.0, 8.0),
            Frame::Compact | Frame::Narrow => (14.0, 12.0),
            Frame::Wide if touch => (16.0, 14.0),
            Frame::Wide => (20.0, 20.0),
            Frame::Vast => (24.0, 24.0),
        };
        let gap = match frame {
            Frame::Phone if glass => phone::GAP,
            Frame::Phone => 8.0,
            Frame::Compact | Frame::Narrow | Frame::Wide | Frame::Vast => 12.0,
        };
        let (row, tile) = match (glass, on_a_phone) {
            (true, _) => (pressed(phone::ROW), 190.0),
            (false, true) => (60.0 * f, 190.0),
            (false, false) => (72.0 * f, 206.0),
        };
        let (field, field_pad) = if glass {
            (pressed(phone::FIELD), phone::FIELD_PAD)
        } else {
            (control, 12.0)
        };
        Self {
            frame,
            input: view.input,
            low: view.height < TWO_ROWS_FROM * f,
            step,
            factor: f,
            scale,
            h1,
            head,
            text,
            small,
            control,
            hit,
            field,
            field_pad: field_pad * f,
            pad: pad * f,
            gap: gap * f,
            body: body * f,
            row,
            tile: tile * f,
            header: match (glass, on_a_phone) {
                (true, _) => pressed(phone::HEADER),
                (false, true) => 44.0,
                (false, false) => 56.0_f32.max(44.0 * f),
            },
            body_max: 1480.0 * f,
            collection_max: 2400.0 * f,
            hour: crate::look::Hour::Tavern,
        }
    }

    /// `n` logical pixels at the default step (M), at this step.
    #[must_use]
    pub fn px(self, n: f32) -> Val {
        Val::Px(self.scaled(n))
    }

    /// `n` at this step, as a number.
    #[must_use]
    pub fn scaled(self, n: f32) -> f32 {
        n * self.factor
    }

    /// One of the spacing tokens (§2.2), 0 = 4 px … 6 = 48 px, scaled.
    #[must_use]
    pub fn space(self, index: usize) -> Val {
        self.px(tokens::SPACE[index.min(tokens::SPACE.len() - 1)])
    }

    /// Whether a finger is the input.
    #[must_use]
    pub fn touch(self) -> bool {
        self.input == InputClass::Touch
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn overlays_keep_the_same_metrics_under_a_shrunk_desktop_canvas() {
        for step in TextSize::ALL {
            let normal = ShellMetrics::under(Viewport::desktop(1280.0, 720.0), step, 1.0);
            let small = ShellMetrics::under(Viewport::desktop(960.0, 540.0), step, 0.75);
            assert_eq!(normal, small);
        }
    }

    fn at(w: f32, h: f32, step: TextSize, input: InputClass) -> ShellMetrics {
        ShellMetrics::of(
            Viewport {
                input,
                ..Viewport::desktop(w, h)
            },
            step,
        )
    }

    /// §8's table at the default step (M, 3) is today's desktop: 16 / 22 / 12.5, row 72.
    #[test]
    fn the_default_step_is_today_and_the_rest_scale_with_floors() {
        let wide = at(1920.0, 1080.0, TextSize::M, InputClass::Pointer);
        assert_eq!((wide.text, wide.head, wide.small), (16.0, 22.0, 12.5));
        assert!((wide.row - 72.0).abs() < 1e-3 && (wide.body_max - 1480.0).abs() < 1e-3);
        let small = at(1920.0, 1080.0, TextSize::Xs, InputClass::Pointer);
        assert!((small.text - 12.64).abs() < 0.01, "{}", small.text);
        assert!((small.small - 9.875).abs() < 1e-3, "{}", small.small);
        assert!((small.row - 56.88).abs() < 0.01);
        let large = at(1920.0, 1080.0, TextSize::Xl, InputClass::Pointer);
        assert!((large.text - 20.256).abs() < 1e-3 && (large.head - 27.852).abs() < 1e-3);
        // A phone's frame keeps body 13 and small 12 at the smallest step.
        let phone = at(844.0, 390.0, TextSize::Xs, InputClass::Pointer);
        assert_eq!(phone.frame, Frame::Phone);
        assert!((phone.text - 13.0).abs() < 1e-3 && (phone.small - 12.0).abs() < 1e-3);
        assert!((at(844.0, 390.0, TextSize::M, InputClass::Touch).text - 15.0).abs() < 1e-3);
    }

    /// What a player presses and reads on a phone, measured on its glass and
    /// not in the canvas's units: controls of 34 points, no higher than 41 on
    /// a glass of 390 at the default step, and letters of 11, in the lobby and in a panel over a
    /// table whose own canvas is squeezed further. A finger's 44 points reach
    /// beyond the drawing (`ui_button::REACH`).
    #[test]
    fn a_phone_is_pressed_and_read_in_points() {
        use crate::scale::{fit_scale, shell_scale};
        use crate::size::Platform;
        for (w, h) in [
            (640.0, 360.0),
            (800.0, 360.0),
            (844.0, 390.0),
            (915.0, 412.0),
            (932.0, 430.0),
            (1000.0, 499.0),
        ] {
            for step in TextSize::ALL {
                let window = Vec2::new(w, h);
                let fit = shell_scale(window, window, Platform::Mobile, InputClass::Touch);
                let canvas = window / fit;
                let lobby = at(canvas.x, canvas.y, step, InputClass::Touch);
                let view = Viewport {
                    platform: Platform::Mobile,
                    input: InputClass::Touch,
                    ..Viewport::desktop(w, h)
                };
                let table = fit_scale(window, Platform::Mobile);
                let over = ShellMetrics::under(view, step, table);
                assert_eq!((lobby.frame, over.frame), (Frame::Phone, Frame::Phone));
                for (m, scale) in [(lobby, fit), (over, table)] {
                    let points = |units: f32| units * scale;
                    let at = format!("{w} x {h} at step {}", step.step());
                    for side in [m.hit, m.control, m.field, m.row, m.header] {
                        assert!(points(side) >= 32.0, "{at}: {}", points(side));
                        let most = 41.0 * (h / 390.0_f32).max(1.0);
                        let high = step != TextSize::M || points(side) <= most;
                        assert!(high || h > 480.0, "{at}: {}", points(side));
                    }
                    assert!(points(m.small) >= 11.0 - 1e-3, "{at}: {}", points(m.small));
                    assert!(points(m.text) >= 12.0 - 1e-3, "{at}: {}", points(m.text));
                }
                // A panel over the table is the lobby's own, in other units.
                assert!((over.text * table - lobby.text * fit).abs() < 1e-3);
                assert!((over.pad * table - lobby.pad * fit).abs() < 1e-3);
            }
        }
    }

    /// The big-screen scale: today's sizes up to 1920 × 1080, a step up at
    /// 2560 × 1440, more at 3840 × 2160, never on a short window, and a large
    /// text step does not scale a second time.
    #[test]
    fn a_big_window_draws_the_shell_a_step_larger() {
        let p = InputClass::Pointer;
        for (w, h) in [
            (1280.0, 800.0),
            (1708.0, 1032.0),
            (1920.0, 1080.0),
            (844.0, 390.0),
        ] {
            assert!((at(w, h, TextSize::M, p).scale - 1.0).abs() < 1e-6, "{w}");
        }
        let qhd = at(2560.0, 1440.0, TextSize::M, p);
        assert!((qhd.scale - 1.25).abs() < 1e-6 && (qhd.text - 20.0).abs() < 1e-3);
        assert!((at(2560.0, 1369.0, TextSize::M, p).scale - 1.25).abs() < 1e-6);
        let uhd = at(3840.0, 2160.0, TextSize::M, p);
        assert!((uhd.scale - SCALE_MAX).abs() < 1e-6 && (uhd.text - 28.0).abs() < 1e-3);
        assert!((at(3840.0, 2089.0, TextSize::M, p).scale - 1.75).abs() < 1e-6);
        assert!((at(7680.0, 4320.0, TextSize::M, p).scale - SCALE_MAX).abs() < 1e-6);
        // Wide but short: the height holds it.
        assert!((at(3840.0, 1080.0, TextSize::M, p).scale - 1.0).abs() < 1e-6);
        // XL at 2560 is 2022 effective: hardly larger.
        assert!(at(2560.0, 1440.0, TextSize::Xl, p).scale <= 1.0 + 1e-6);
        // Monotonic in the width.
        let mut last = 0.0;
        for w in (1900..=4000).step_by(20) {
            let s = at(w as f32, 2160.0, TextSize::M, p).scale;
            assert!(s >= last, "{w}");
            last = s;
        }
    }

    /// A full HD window has the height at the default step and at no larger
    /// one; the big-screen scale never makes a large window a low one.
    #[test]
    fn a_window_is_low_by_its_height_and_the_text_step() {
        let low = |w, h, step| at(w, h, step, InputClass::Pointer).low;
        assert!(low(1280.0, 720.0, TextSize::M) && low(1600.0, 900.0, TextSize::M));
        assert!(!low(1920.0, 1080.0, TextSize::M) && low(1920.0, 1080.0, TextSize::Xl));
        for (w, h) in [(2194.0, 1234.0), (2560.0, 1440.0), (3840.0, 2160.0)] {
            assert!(!low(w, h, TextSize::M), "{w}x{h}");
        }
    }

    /// A finger's target never shrinks below 44 (§2.4, S4-2) on anything
    /// larger than a phone, which draws its own small and lets the finger
    /// reach beyond them; a pointer's control may go to 36 at the small steps.
    #[test]
    fn a_touch_target_is_never_under_forty_four() {
        for step in TextSize::ALL {
            for (w, h) in [(1180.0, 820.0), (1920.0, 1080.0)] {
                let touch = at(w, h, step, InputClass::Touch);
                assert!(touch.hit >= 44.0 && touch.control >= 44.0, "{step:?} {w}");
            }
        }
        assert!(
            (at(1920.0, 1080.0, TextSize::Xs, InputClass::Pointer).control - 36.0).abs() < 1e-3
        );
        assert!(
            (at(1920.0, 1080.0, TextSize::Xl, InputClass::Pointer).control - 55.704).abs() < 1e-3
        );
    }
}

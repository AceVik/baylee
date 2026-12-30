//! The lobby's chat surfaces grow with the shell past 1920 × 1080 (the
//! shell's `screen_scale` and text step, `docs/client.md` §"Lobby and
//! rooms"); at the table Bevy's `UiScale` grows the HUD and the chat with
//! it, so there the zoom is 1.
//!
//! Every size the chat's builders write goes through [`zpx`] and every font
//! size through [`z`], which read the zoom the builder set for itself
//! ([`Scope`]): one number, set once per build, instead of a scale threaded
//! through every helper. Under a finger the scope also holds the least side
//! of what is pressed ([`finger`]).

use std::cell::Cell;

use baylee_client_core::Lang;
use bevy::prelude::*;

thread_local! {
    static ZOOM: Cell<Zoom> = const { Cell::new(Zoom::ONE) };
}

/// How much larger the lobby's chat draws on this window, and what presses
/// it.
#[derive(Resource, Clone, Copy, Debug, PartialEq)]
pub struct Zoom(pub f32, pub Hand);

/// What presses the chat.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Hand {
    /// The least side of a control, before the zoom: none under a pointer.
    pub least: f32,
    /// A phone: the open window is a sheet under the header, as wide as the
    /// glass, and neither moved nor resized.
    pub sheet: bool,
}

impl Zoom {
    const ONE: Self = Self(
        1.0,
        Hand {
            least: 0.0,
            sheet: false,
        },
    );

    /// The chat's zoom for the shell's sizes: the kit's own factor, and on a
    /// phone's glass enough more that the chat's letters are read in points.
    #[must_use]
    pub fn of(m: &crate::shellkit::ShellMetrics) -> Self {
        let sheet = m.on_a_phones_glass();
        let zoom = if sheet {
            m.factor.max(1.0) / crate::hud::scale::PHONE_UNIT
        } else {
            m.factor
        };
        let least = if m.touch() { m.hit / zoom } else { 0.0 };
        Self(zoom, Hand { least, sheet })
    }
}

impl Default for Zoom {
    fn default() -> Self {
        Self::ONE
    }
}

/// The shell kit's sizes for the chat's surfaces, so that a head, a close
/// button or an action built by `shellkit` stands in the drawer as it does
/// in a sheet. Its factor is [`Zoom`]: in the lobby the window's own
/// metrics, at a table the default step's on a 1920 × 1080 window, since
/// there Bevy's `UiScale` already grows the chat.
#[derive(Resource, Clone, Copy, Debug, PartialEq)]
pub struct Shell(pub crate::shellkit::ShellMetrics);

impl Shell {
    /// The sizes at a table, and before the first window is measured.
    #[must_use]
    pub fn at_table() -> Self {
        Self(crate::shellkit::ShellMetrics::of(
            crate::shellkit::Viewport::desktop(
                crate::shellkit::metrics::SCALE_FROM.0,
                crate::shellkit::metrics::SCALE_FROM.1,
            ),
            crate::shellkit::TextSize::default(),
        ))
    }

    /// Builds with these sizes, in `lang`, until the scope ends: what
    /// [`kit`] hands a builder's helpers, as [`Scope`] does the zoom.
    pub(crate) fn scope(self, lang: Lang) -> KitScope {
        KitScope(SHELL.with(|s| s.replace(Some((self.0, lang)))))
    }
}

impl Default for Shell {
    fn default() -> Self {
        Self::at_table()
    }
}

thread_local! {
    static SHELL: Cell<Option<(crate::shellkit::ShellMetrics, Lang)>> = const { Cell::new(None) };
}

/// The kit sizes the builder on this thread draws at, until it is dropped.
pub(crate) struct KitScope(Option<(crate::shellkit::ShellMetrics, Lang)>);

impl Drop for KitScope {
    fn drop(&mut self) {
        SHELL.with(|s| s.set(self.0));
    }
}

/// The shell kit for the surface being built: [`Shell`]'s sizes where the
/// builder set them ([`Shell::scope`]), a table's otherwise.
pub(crate) fn kit(fonts: &crate::hud::UiFonts) -> crate::shellkit::controls::Kit<'_> {
    let (m, language) = SHELL
        .with(Cell::get)
        .unwrap_or_else(|| (Shell::at_table().0, Lang::En));
    crate::shellkit::controls::Kit { fonts, m, language }
}

/// The zoom the builder on this thread draws at, until it is dropped.
pub(crate) struct Scope(Zoom);

impl Scope {
    /// Draws at `zoom` until the scope ends.
    pub(crate) fn new(zoom: Zoom) -> Self {
        Self(ZOOM.with(|z| z.replace(zoom)))
    }
}

impl Drop for Scope {
    fn drop(&mut self) {
        ZOOM.with(|z| z.set(self.0));
    }
}

/// A size at the current zoom.
pub(crate) fn z(v: f32) -> f32 {
    v * ZOOM.with(Cell::get).0
}

/// A control's side, before the zoom: `v`, or as much as a finger needs.
pub(crate) fn finger(v: f32) -> f32 {
    v.max(ZOOM.with(Cell::get).1.least)
}

/// The least side of a control that otherwise fits what it holds: a
/// finger's, and none of its own under a pointer. Not for a text node, whose
/// words take a least height for their own (see [`rim`]).
pub(crate) fn least() -> Val {
    let side = finger(0.0);
    if side > 0.0 { zpx(side) } else { Val::Auto }
}

/// The padding over and under one line of letters of `pt`: `v`, or as much
/// as makes a finger's control of the line and keeps it in the middle.
pub(crate) fn rim(pt: f32, v: f32) -> Val {
    if let Some(field) = field_high() {
        // Its border, and the letters as they are set (`hud::tf`).
        let line = pt * crate::hud::UI_SCALE * 1.2 + 2.0 / ZOOM.with(Cell::get).0;
        return zpx(((field - line) * 0.5).max(1.0));
    }
    zpx(((finger(0.0) - pt * 1.2) * 0.5).max(v))
}

/// How high a text field is drawn on a phone, before the zoom; a finger's
/// reach goes beyond it (`ui_button::reach`). Elsewhere it is a control as
/// every other.
pub(crate) fn field_high() -> Option<f32> {
    let zoom = ZOOM.with(Cell::get);
    zoom.1
        .sheet
        .then_some(crate::shellkit::phone::FIELD / zoom.0)
}

/// Whether the open window is a phone's sheet, which nothing moves or
/// resizes.
pub(crate) fn a_sheet() -> bool {
    ZOOM.with(Cell::get).1.sheet
}

/// A control's side in pixels at the current zoom, never under a finger's.
pub(crate) fn fpx(v: f32) -> Val {
    zpx(finger(v))
}

/// A length in pixels at the current zoom.
pub(crate) fn zpx(v: f32) -> Val {
    Val::Px(z(v))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shellkit::metrics::screen_scale;
    use crate::shellkit::{ShellMetrics, TextSize, Viewport};

    /// A kit control in the drawer and the row beside it grow together: the
    /// kit's factor is the zoom the chat's own sizes are multiplied by, on
    /// every window and at every text step, and 1 at a table.
    #[test]
    fn the_kits_factor_is_the_chats_zoom() {
        assert!((Shell::at_table().0.factor - 1.0).abs() < f32::EPSILON);
        for (w, h) in [
            (960.0, 700.0),
            (1280.0, 800.0),
            (1920.0, 1080.0),
            (2560.0, 1440.0),
            (3840.0, 2160.0),
        ] {
            for step in [
                TextSize::Xs,
                TextSize::S,
                TextSize::M,
                TextSize::L,
                TextSize::Xl,
            ] {
                let view = Viewport::desktop(w, h);
                let zoom = screen_scale(view, step) * step.factor();
                let kit = ShellMetrics::of(view, step).factor;
                assert!((kit - zoom).abs() < 1e-6, "{w} × {h} at {step:?}");
            }
        }
    }

    /// On a phone's glass the chat is read and pressed in points like the
    /// shell round it, and its window is a sheet; a tablet keeps the window
    /// and a pointer the sizes it had.
    #[test]
    fn a_phones_chat_is_read_and_pressed_in_points() {
        use crate::hud::scale::PHONE_UNIT;
        use crate::shellkit::{InputClass, phone, tokens::HIT};
        let drawn = phone::CONTROL * PHONE_UNIT - 1e-3;
        let touch = |w: f32, h: f32| Viewport {
            input: InputClass::Touch,
            ..Viewport::desktop(w, h)
        };
        for step in TextSize::ALL {
            let zoom = Zoom::of(&ShellMetrics::of(touch(1038.8, 480.0), step));
            assert!(zoom.1.sheet);
            let _scope = Scope::new(zoom);
            // Its own smallest line is 11 at the zoom of 1.
            assert!(z(11.0) * PHONE_UNIT >= 11.0 - 1e-3, "{step:?}");
            for side in [18.0, 22.0, 28.0] {
                assert!(z(finger(side)) * PHONE_UNIT >= drawn, "{step:?}");
            }
            assert!(a_sheet());
            assert_eq!(least(), zpx(zoom.1.least));
            let (Val::Px(rim), line) = (rim(12.0, 5.0), z(12.0 * 1.2 * crate::hud::UI_SCALE))
            else {
                panic!("a rim in pixels");
            };
            let field = (rim * 2.0 + line + 2.0) * PHONE_UNIT;
            assert!((32.0..=37.0).contains(&field), "{step:?}: {field}");
        }
        // A least height of nothing would let a text node's own words go.
        assert_eq!((least(), rim(12.0, 5.0)), (Val::Auto, Val::Px(5.0)));
        let tablet = Zoom::of(&ShellMetrics::of(touch(1280.0, 889.0), TextSize::M));
        assert!(!tablet.1.sheet && (tablet.0 - 1.0).abs() < 1e-6);
        assert!((tablet.1.least - HIT).abs() < 1e-3);
        let mouse = Zoom::of(&ShellMetrics::of(
            Viewport::desktop(1280.0, 720.0),
            TextSize::M,
        ));
        assert_eq!(mouse, Zoom::default());
    }

    /// A helper outside a builder's scope draws at a table's sizes, and a
    /// scope ends where it began.
    #[test]
    fn a_kit_scope_ends_where_it_began() {
        let fonts = crate::hud::UiFonts::default();
        let table = Shell::at_table().0;
        assert_eq!(kit(&fonts).m, table);
        let big = Shell(ShellMetrics::of(
            Viewport::desktop(3840.0, 2160.0),
            TextSize::M,
        ));
        {
            let _scope = big.scope(Lang::De);
            assert_eq!(kit(&fonts).m, big.0);
            assert_eq!(kit(&fonts).lang(), Lang::De);
            for lang in Lang::SUPPORTED {
                let _nested = big.scope(lang);
                assert_eq!(kit(&fonts).lang(), lang);
            }
            assert_eq!(kit(&fonts).lang(), Lang::De);
        }
        assert_eq!(kit(&fonts).m, table);
        assert_eq!(kit(&fonts).lang(), Lang::En);
    }
}

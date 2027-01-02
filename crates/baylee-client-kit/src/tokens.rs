//! The shell's tokens (the shell design, §2.2), measured rather than chosen.
//!
//! **Measured on the client's own pixels, the panel needs α .97.** The
//! design's table (11.5 : 1 for ink at α .88) composited in sRGB; the
//! renderer blends in linear light, where `SANCTUARY_PANEL` at .88 over the
//! painting's white leaves a ground of about (96, 96, 96): ink 5.1 : 1 and
//! muted 2.3 : 1, both under the floors (7 and 4.5), as the gallery's
//! contrast check read off its screenshots (WP0b-1, 07.10.2026). In linear
//! light the walnut's muted ink is 4.9 : 1 at α .97 (ink 9.4) and ink alone
//! 7.5 : 1 on a mist plate at .95; so the panel is .97 and the plate .95.
//! Sheets, menus and popovers are opaque. **No text stands on the painting
//! without a mist plate**, and muted ink is never used on one: small text
//! there is `INK`.

use crate::palette;
use bevy::prelude::*;

/// The panel ground: walnut at α .97 (see above).
pub const PANEL: Color = Color::srgba(0.106, 0.076, 0.050, 0.97);
/// Sheets, menus, popovers: the same ground, opaque.
pub const OPAQUE: Color = Color::srgb(0.106, 0.076, 0.050);
/// A selected row: walnut where the lamp falls on it (5.4 : 1 for muted ink).
pub const SELECTED: Color = Color::srgba(0.235, 0.170, 0.098, 0.94);
/// A panel's border: worn brass at .4.
pub const BORDER: Color = Color::srgba(0.62, 0.48, 0.28, 0.4);
/// The plate under every line that would otherwise stand on the painting:
/// α .95, where ink reads 7.5 : 1 over the painting's white in linear light.
pub const MIST: Color = Color::srgba(0.130, 0.092, 0.060, 0.95);
/// The scrim behind a sheet.
pub const SCRIM: Color = Color::srgba(0.0, 0.0, 0.0, 0.55);
/// Primary text: 9.4 : 1 on a panel against the painting's whitest pixel.
pub const INK: Color = palette::DIALOG_INK;
/// Secondary text: 4.9 : 1 on a panel. Never on a mist plate.
pub const MUTED: Color = Color::srgb(0.69, 0.64, 0.54);
/// Disabled text: decoration only, always with a reason line.
pub const DISABLED: Color = Color::srgba(0.925, 0.890, 0.816, 0.40);
/// Focus, selection, and what the pointer wakes: a candle's gold.
pub const ACCENT: Color = palette::CANDLE;
/// What stands well: online, ready, legal, a free seat, done. The one teal
/// left in the shell, because it says something [`GOLD`] and [`ACCENT`] do
/// not; never a decoration and never a selection.
pub const READY: Color = palette::ACCENT;
/// The fill behind selected text in a field: [`ACCENT`] at a quarter, since
/// the same candle rings the field that has the caret.
pub const SELECTION: Color = Color::srgba(0.878, 0.604, 0.227, 0.25);
/// Ink on a light face: a gold or danger button's words, a light colour's
/// disc, a count on a pale bar.
pub const INK_ON_LIGHT: Color = Color::srgb(0.06, 0.05, 0.04);
/// The favourite star, and the one gold face: Return to your game.
pub const GOLD: Color = palette::ACTIVE;
/// A rise: rating won, a step up. [`DANGER`] says the fall beside it.
pub const GAIN: Color = palette::HEAL;
/// The second place of a ranking: a cool silver beside [`GOLD`].
pub const SILVER: Color = Color::srgb(0.78, 0.82, 0.88);
/// The third place of a ranking: a warm bronze beside [`GOLD`].
pub const BRONZE: Color = Color::srgb(0.84, 0.55, 0.33);
/// Delete, and Leave while hosting.
pub const DANGER: Color = palette::DANGER;
/// The frame and sign on the picture of a card no game takes yet: redder than
/// [`DANGER`], which is an ink for words on a dark ground.
pub const MISSING: Color = Color::srgb(0.76, 0.16, 0.15);
/// The band with the words over such a picture.
pub const MISSING_GROUND: Color = Color::srgba(0.36, 0.05, 0.06, 0.93);
/// What is written on either.
pub const MISSING_INK: Color = Color::srgb(1.0, 0.93, 0.90);
/// The primary face: aged brass, dark enough for light words (ink 8.1 : 1).
/// The bright brass stays with [`GOLD`], the one gold face.
pub const PRIMARY: Color = Color::srgb(0.34, 0.228, 0.088);
/// The primary face's rim.
pub const PRIMARY_EDGE: Color = Color::srgb(0.80, 0.62, 0.30);
/// The rim of a sheet and of every window that floats as one (the chat
/// window, the contacts drawer): [`PRIMARY_EDGE`] at .38.
pub const SHEET_EDGE: Color = Color::srgba(0.80, 0.62, 0.30, 0.38);
/// The rim of a menu, a popover and a person's card: [`PRIMARY_EDGE`] at
/// .55, a little brighter since they stand over a sheet as well as a page.
pub const POPOVER_EDGE: Color = Color::srgba(0.80, 0.62, 0.30, 0.55);
/// A secondary control's ground: walnut a shade lighter than the panel.
pub const CONTROL: Color = Color::srgb(0.150, 0.108, 0.068);
/// What a control with no ground of its own (a ghost button, a tab, an
/// unchosen segment) lights to under the pointer.
pub const HOVER: Color = Color::srgba(0.925, 0.890, 0.816, 0.10);
/// A toggle's track while off: visible on a panel, where the control ground
/// was not (a white knob floating on nothing, owner 09.10.2026).
pub const TRACK_OFF: Color = Color::srgba(0.925, 0.890, 0.816, 0.22);
/// A skeleton row's bars.
pub const SKELETON: Color = Color::srgba(0.925, 0.890, 0.816, 0.08);

/// Spacing, before the text step's factor: 4 · 8 · 12 · 16 · 24 · 32 · 48.
pub const SPACE: [f32; 7] = [4.0, 8.0, 12.0, 16.0, 24.0, 32.0, 48.0];

/// Radii: controls, panels, pills.
pub const RADIUS_CONTROL: f32 = 8.0;
/// See [`RADIUS_CONTROL`].
pub const RADIUS_PANEL: f32 = 14.0;
/// See [`RADIUS_CONTROL`].
pub const RADIUS_PILL: f32 = 999.0;

/// The focus ring: `ACCENT`, 2 px, 2 px off the control (never scaled).
pub const RING_WIDTH: f32 = 2.0;
/// See [`RING_WIDTH`].
pub const RING_OFFSET: f32 = 2.0;

/// The smallest target a finger hits reliably, never scaled down (§2.4).
pub const HIT: f32 = 44.0;

/// `GlobalZIndex` bands (N-3): a popover over the page, a sheet over a
/// popover, a toast over a sheet, the loading veil over everything.
pub mod z {
    /// The page itself.
    pub const PAGE: i32 = 0;
    /// Popovers and menus.
    pub const POPOVER: i32 = 10;
    /// Sheets.
    pub const SHEET: i32 = 20;
    /// Toasts.
    pub const TOAST: i32 = 30;
    /// The loading veil.
    pub const VEIL: i32 = 40;
    /// Floating tooltips, above every sheet, modal, and report surface.
    pub const TOOLTIP: i32 = 1200;
}

/// How many characters a label may take before its component must give it an
/// icon and a tooltip or move it into a menu (§2.3, C3-28). German runs
/// about 30 % longer, so it gets its own budget where the design gives one.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Budget {
    /// English.
    pub en: usize,
    /// German.
    pub de: usize,
}

impl Budget {
    /// The budget for `lang` (an ISO code; anything not German reads as
    /// English).
    #[must_use]
    pub const fn of(self, german: bool) -> usize {
        if german { self.de } else { self.en }
    }
}

/// Buttons: 18, German 20 (with 10 px side padding instead of 12).
pub const BUTTON_BUDGET: Budget = Budget { en: 18, de: 20 };
/// Chips: 14.
pub const CHIP_BUDGET: Budget = Budget { en: 14, de: 14 };
/// Tabs: 16.
pub const TAB_BUDGET: Budget = Budget { en: 16, de: 16 };
/// Navigation pills: 12, German 13 — the approved German mock's own nav says
/// "Einstellungen" (`mocks/v3/src/decks-de.html`), thirteen letters, and
/// there is no shorter word for it that a German player reads at a glance.
pub const NAV_BUDGET: Budget = Budget { en: 12, de: 13 };

/// The blue hour: navy glass, steel blue and teal, the shell's colours until
/// 23.12.2026 and still those of the advent calendar and the game table. The
/// same names as the shell's own, so a file changes sides with one import;
/// whatever is no colour of the family is the shell's.
pub mod dusk {
    use crate::palette;
    use bevy::prelude::*;

    pub use super::{
        BRONZE, DANGER, GAIN, GOLD, HIT, INK_ON_LIGHT, RADIUS_CONTROL, RADIUS_PANEL, RADIUS_PILL,
        RING_OFFSET, RING_WIDTH, SCRIM, SILVER, SPACE, z,
    };

    /// The panel ground, α .97: ink 10.3 : 1 and muted ink 4.7 : 1 over white.
    pub const PANEL: Color = Color::srgba(0.035, 0.075, 0.105, 0.97);
    /// The same ground, opaque.
    pub const OPAQUE: Color = Color::srgb(0.035, 0.075, 0.105);
    /// A selected row (5.6 : 1 for muted ink).
    pub const SELECTED: Color = palette::PANEL_HOT;
    /// A panel's border: `DOCK_EDGE` at .4.
    pub const BORDER: Color = Color::srgba(0.48, 0.43, 0.33, 0.4);
    /// The plate under words on the painting (ink 8.2 : 1 over white).
    pub const MIST: Color = Color::srgba(0.045, 0.095, 0.13, 0.95);
    /// Primary text.
    pub const INK: Color = palette::INK;
    /// Secondary text.
    pub const MUTED: Color = palette::MUTED;
    /// Disabled text.
    pub const DISABLED: Color = Color::srgba(0.90, 0.93, 0.94, 0.40);
    /// Focus and selection, and all else the teal says here.
    pub const ACCENT: Color = palette::ACCENT;
    /// The fill behind selected text.
    pub const SELECTION: Color = palette::SELECTION;
    /// The primary face.
    pub const PRIMARY: Color = Color::srgb(0.14, 0.24, 0.33);
    /// The primary face's rim.
    pub const PRIMARY_EDGE: Color = Color::srgb(0.40, 0.54, 0.62);
    /// A secondary control's ground.
    pub const CONTROL: Color = palette::DOCK_GROUND;
    /// What a control with no ground lights to under the pointer.
    pub const HOVER: Color = Color::srgba(0.90, 0.93, 0.94, 0.10);
    /// A toggle's track while off.
    pub const TRACK_OFF: Color = Color::srgba(0.90, 0.93, 0.94, 0.22);
    /// A skeleton row's bars.
    pub const SKELETON: Color = Color::srgba(0.90, 0.93, 0.94, 0.08);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// How bright `over` is on `under`, blended in linear light as the
    /// renderer does it.
    fn lit(over: Color, under: f32) -> f32 {
        let c = over.to_linear();
        let own = 0.2126 * c.red + 0.7152 * c.green + 0.0722 * c.blue;
        own * c.alpha + under * (1.0 - c.alpha)
    }

    fn ratio(ink: Color, ground: f32) -> f32 {
        (lit(ink, ground) + 0.05) / (ground + 0.05)
    }

    /// Ink 7 : 1 and muted ink 4.5 : 1, on every ground words stand on, over
    /// the painting's white where a ground lets it through. The numbers are
    /// the ones this file's comments give.
    #[test]
    fn the_walnut_holds_the_floors_over_white() {
        let panel = lit(PANEL, 1.0);
        let on = |ground: f32| (ratio(INK, ground), ratio(MUTED, ground));
        let near = |measured: f32, said: f32| (measured - said).abs() < 0.1;
        assert!(near(on(panel).0, 9.4), "ink on a panel: {:?}", on(panel));
        assert!(near(on(panel).1, 4.9), "muted on a panel: {:?}", on(panel));
        let mist = on(lit(MIST, 1.0)).0;
        assert!(near(mist, 7.5), "ink on a mist plate: {mist}");
        let chosen = on(lit(SELECTED, panel));
        assert!(near(chosen.1, 5.4), "muted on a selected row: {chosen:?}");
        let face = ratio(INK, lit(PRIMARY, 0.0));
        assert!(near(face, 8.1), "ink on the primary face: {face}");
        for (name, ground) in [
            ("panel", panel),
            ("opaque", lit(OPAQUE, 0.0)),
            ("selected", lit(SELECTED, panel)),
            ("control", lit(CONTROL, 0.0)),
        ] {
            let (ink, muted) = on(ground);
            assert!(ink >= 7.0 && muted >= 4.5, "{name}: {ink} {muted}");
        }
    }

    /// The accent is no state's colour: what stands well is told from what
    /// waits, and from what is chosen, by its hue.
    #[test]
    fn ready_is_told_from_gold_and_from_the_accent() {
        let hue = |c: Color| Hsla::from(c).hue;
        for other in [GOLD, ACCENT] {
            assert!((hue(READY) - hue(other)).abs() > 90.0);
        }
    }
}

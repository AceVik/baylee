//! Everything a phone's layout is measured by, in one place.
//!
//! A phone has little glass and thick fingers: what is drawn there is small
//! and stands close, and a finger's 44 points reach beyond the drawing
//! (`ui_button::REACH`). These sizes belong to the phone alone. Nothing a
//! desk or a tablet draws reads them, so either can change without the other.
//!
//! All are units of a phone's canvas, whose least worth is
//! [`PHONE_UNIT`] of a point.

use crate::scale::PHONE_UNIT;

/// How high a phone's canvas is, whatever phone it is.
pub use crate::scale::PHONE_CANVAS as HEIGHT;

/// So many points of the glass, in units of the canvas.
#[must_use]
pub const fn units(points: f32) -> f32 {
    points / PHONE_UNIT
}

/// A control as it is drawn, high and least wide.
pub const CONTROL: f32 = units(35.0);
/// A text field, drawn.
pub const FIELD: f32 = units(33.0);
/// The air beside a text field's words and beside its marks.
pub const FIELD_PAD: f32 = units(7.0);
/// A row of a list that is pressed whole.
pub const ROW: f32 = units(36.0);
/// The window's edge to what stands along it.
pub const EDGE: f32 = units(5.0);
/// Between controls side by side or in a column.
pub const GAP: f32 = units(4.0);
/// A panel's edge to what is in it.
pub const PAD: f32 = units(6.0);
/// A page's edge to its panels, and between them.
pub const BODY: f32 = units(5.0);
/// The shell's header over every page.
pub const HEADER: f32 = units(39.0);

/// The bar under the table with the question on it.
pub const BAR: f32 = units(38.0);
/// How much of a card of the hand stands under the bar while the hand rests.
pub const HAND: f32 = units(45.0);
/// The air over those cards, and how much of it a card that can be played now
/// takes.
pub const HAND_AIR: f32 = units(6.0);
/// A player's plate over the table.
pub const PLATE_W: f32 = units(94.0);
/// See [`PLATE_W`].
pub const PLATE_H: f32 = units(30.0);
/// Where what stands at the glass's top begins: over it is the system's.
pub const TOP: f32 = units(8.0);

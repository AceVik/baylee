//! The retained HUD tree: the prompt slip, the stack, the tray, and the one
//! system that rebuilds all of it.
//!
//! Rebuilt only when [`HudRevision`] says something it draws has changed —
//! a rebuild per frame would cost more than the whole table does.
//!
//! What a seat *is* — its name, its life, its zones, the turn it is taking —
//! is no longer drawn here. That is [`super::seatbar`], written on each
//! seat's own mat, and the tab strip and the phase rail this module used to
//! open with are gone with it.

#[allow(clippy::wildcard_imports)] // the HUD's own vocabulary
use super::*;

/// The gap between two answers on the prompt slip, in logical pixels.
///
/// Small, and it has to be: the answers divide the sheet between them, so
/// every pixel here is a pixel off each button. Wide enough that two brass
/// edges never touch, narrow enough that the row still reads as one control
/// with parts rather than as scattered buttons.
pub(super) const BUTTON_GAP: f32 = 8.0;

/// The label on an answer, in logical pixels.
pub(super) const ANSWER_PT: f32 = 13.0;

/// The caption over the card underneath a copy, one line of nine-pixel type.
///
/// Named because it is the difference between bottom-aligning the *pair* with
/// the preview and bottom-aligning the card alone, which would leave the two
/// feet a caption apart.
const CAPTION_H: f32 = 13.0;

mod answers;
mod mana;
mod pop;
mod preview;
mod surfaces;
mod sync;

pub use answers::*;
pub use pop::*;
pub use preview::*;
pub use surfaces::*;
pub use sync::*;

#[cfg(test)]
pub(super) mod tests;

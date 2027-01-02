//! baylee-client-kit — the bottom of the client's interface: what the table's
//! HUD and the lobby's shell both draw with, and nothing that knows either.
//!
//! - [`palette`] and [`glyph`]: the colours, shadows and marks of the table's
//!   interface, which the shell borrows.
//! - [`fonts`]: the faces and the text fonts at a size; [`children`]: building
//!   under a retained node that may already be gone.
//! - [`tokens`], [`size`], [`metrics`], [`role`]: the shell's design tokens,
//!   the device's size class and text step, and the lengths that follow it.
//! - [`hands`]: what the player has in hand, and how both follow the input.
//! - [`prompt`]: a hint for what to press, drawn for what is in hand.
//! - [`retain`]: moving a kept subtree into a freshly built tree.
//! - [`qr`]: a QR code as an image.
//!
//! `baylee-client` re-exports each module at its old path (`hud::palette`,
//! `shellkit::tokens` …), so nothing above had to move.

// Lengths and scales from small counts and pixel sizes, bounded by a screen.
#![allow(clippy::cast_precision_loss)]
// Bevy's system parameters are taken by value; they are the parameter.
#![allow(clippy::needless_pass_by_value)]

pub mod children;
pub mod controls;
pub mod elevation;
pub mod elide;
pub mod feel;
pub mod focus;
pub mod fonts;
pub mod glass;
pub mod glide;
/// The interface's marks from the shipped icon font, one `char` each.
pub mod glyph;
pub mod hands;
pub mod hint;
pub mod keyed;
pub mod look;
pub mod manaui;
pub mod metrics;
pub mod motion;
/// The table interface's colours and shadows, which the shell borrows.
pub mod palette;
pub mod phone;
pub mod prompt;
pub mod qr;
pub mod retain;
pub mod role;
pub mod scale;
pub mod scroll;
pub mod scrollbars;
pub mod sheen;
pub mod size;
pub mod states;
pub mod surfaces;
pub mod text;
pub mod tokens;
pub mod tooltip;
pub mod waiting;

#[cfg(test)]
mod testing;

pub use hands::Hands;
pub use metrics::{ShellMetrics, px_fixed};
pub use role::Role;
pub use size::{Frame, InputClass, Platform, TextSize, Viewport};

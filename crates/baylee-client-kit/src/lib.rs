//! baylee-client-kit — the bottom of the client's interface: what the table's
//! HUD and the lobby's shell both draw with, and nothing that knows either.
//!
//! - [`palette`] and [`glyph`]: the colours, shadows and marks of the table's
//!   interface, which the shell borrows.
//! - [`tokens`], [`size`], [`metrics`], [`role`]: the shell's design tokens,
//!   the device's size class and text step, and the lengths that follow it.
//! - [`retain`]: moving a kept subtree into a freshly built tree.
//! - [`qr`]: a QR code as an image.
//!
//! `baylee-client` re-exports each module at its old path (`hud::palette`,
//! `shellkit::tokens` …), so nothing above had to move.

// Lengths and scales from small counts and pixel sizes, bounded by a screen.
#![allow(clippy::cast_precision_loss)]
// Bevy's system parameters are taken by value; they are the parameter.
#![allow(clippy::needless_pass_by_value)]

/// The interface's marks from the shipped icon font, one `char` each.
pub mod glyph;
pub mod metrics;
/// The table interface's colours and shadows, which the shell borrows.
pub mod palette;
pub mod qr;
pub mod retain;
pub mod role;
pub mod size;
pub mod tokens;

pub use metrics::{ShellMetrics, px_fixed};
pub use role::Role;
pub use size::{Frame, InputClass, Platform, TextSize, Viewport};

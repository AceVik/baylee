//! The pointer's shape (owner, 09.10.2026): a hand over everything a click
//! acts on, a text bar over a field, the arrow everywhere else.
//!
//! The words of it live here, below the table and the lobby alike: the
//! [`Shape`]s and the [`Clickable`] mark for what carries none of the
//! client's other marks. The system that reads what lies under the mouse
//! knows every screen's buttons, so it stands above them (`crate::cursor`).

use bevy::prelude::*;
use bevy::window::{CursorIcon, SystemCursorIcon};

/// Something a click acts on that carries none of the client's other marks.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Clickable;

/// The three shapes the pointer takes.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Shape {
    /// Nothing to click.
    Arrow,
    /// A click acts here.
    Hand,
    /// A text field.
    Text,
}

impl Shape {
    /// The window's cursor for this shape.
    #[must_use]
    pub fn icon(self) -> CursorIcon {
        CursorIcon::System(match self {
            Self::Arrow => SystemCursorIcon::Default,
            Self::Hand => SystemCursorIcon::Pointer,
            Self::Text => SystemCursorIcon::Text,
        })
    }
}

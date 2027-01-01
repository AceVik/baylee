//! The pointer's shape (owner, 09.10.2026): a hand over everything a click
//! acts on, a text bar over a field, an open hand over what can be carried
//! and a closed one while it is, the arrow everywhere else. What only tells
//! more when it is pointed at is a hand too (owner, 01.01.2027).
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

/// A box a keyboard writes into once it has the caret, of those without a role
/// or a press that says so. A phone's keyboard comes for nothing else.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Writable;

/// Something the pointer takes hold of and carries.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Grabbable {
    /// It is in the player's hand now, wherever the pointer has got to.
    pub held: bool,
}

/// Something the pointer takes by an edge or a corner and pulls.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub struct Pullable {
    /// Which way it gives.
    pub way: SystemCursorIcon,
    /// It is being pulled now, wherever the pointer has got to.
    pub held: bool,
}

/// The shapes the pointer takes.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Shape {
    /// Nothing to click.
    Arrow,
    /// A click acts here.
    Hand,
    /// A text field.
    Text,
    /// Something to take hold of.
    Grab,
    /// Something held.
    Grabbing,
    /// An edge or a corner, and the way it gives.
    Pull(SystemCursorIcon),
}

impl Shape {
    /// The window's cursor for this shape.
    #[must_use]
    pub fn icon(self) -> CursorIcon {
        CursorIcon::System(match self {
            Self::Arrow => SystemCursorIcon::Default,
            Self::Hand => SystemCursorIcon::Pointer,
            Self::Text => SystemCursorIcon::Text,
            Self::Grab => SystemCursorIcon::Grab,
            Self::Grabbing => SystemCursorIcon::Grabbing,
            Self::Pull(way) => way,
        })
    }
}

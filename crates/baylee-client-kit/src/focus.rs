//! A focusable control's place: its table, its name in the table and, for a
//! composite, which item. The tables and the walker that moves between stops
//! are the shell's (`shellkit::focus`, which re-exports [`Stop`]); a stop is
//! here because the controls' pointer feel keys on it too.

use bevy::prelude::*;

/// A focusable control: its table, its name in the table, and — for a
/// composite — which of its items this is.
#[derive(Component, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Stop {
    /// The tab order (`shellkit::focus::TabOrder`) it belongs to.
    pub table: &'static str,
    /// Its name in that table.
    pub id: &'static str,
    /// The item within a composite (0 for a plain control).
    pub item: u8,
}

impl Stop {
    /// A plain stop.
    #[must_use]
    pub const fn new(table: &'static str, id: &'static str) -> Self {
        Self { table, id, item: 0 }
    }

    /// Item `item` of the composite `id`.
    #[must_use]
    pub const fn item(table: &'static str, id: &'static str, item: u8) -> Self {
        Self { table, id, item }
    }
}

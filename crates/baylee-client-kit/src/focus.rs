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
    pub item: u16,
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
        Self {
            table,
            id,
            item: item as u16,
        }
    }

    /// As [`Self::item`], for a list that may be longer than 256.
    #[must_use]
    pub const fn nth(table: &'static str, id: &'static str, item: u16) -> Self {
        Self { table, id, item }
    }
}

/// A one-line text field the kit edits itself (the gallery's, the `?`
/// overlay's search). The lobby's fields keep their own editor until their
/// screens move onto the kit.
#[derive(Component, Clone, PartialEq, Eq, Debug, Default)]
pub struct ShellField {
    /// What is typed.
    pub value: String,
    /// Shown while nothing is.
    pub hint: String,
}

impl ShellField {
    /// A field holding `value`, showing `hint` while empty.
    #[must_use]
    pub fn new(value: &str, hint: &str) -> Self {
        Self {
            value: value.to_string(),
            hint: hint.to_string(),
        }
    }
}

/// The label inside a field that shows its text (or its hint).
#[derive(Component)]
pub struct FieldWords;

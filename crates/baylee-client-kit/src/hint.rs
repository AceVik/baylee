//! The sentence a mark explains itself with, beside the pointer.
//!
//! The kit's controls give their marks one; the lobby draws it
//! (`lobby::hint`, which re-exports [`HoverHint`]).

use bevy::prelude::*;

/// The sentence a mark explains itself with.
#[derive(Component, Clone, PartialEq, Eq)]
pub struct HoverHint(pub String);

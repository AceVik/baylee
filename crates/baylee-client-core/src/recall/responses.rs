//! Whether an opponent has answered something of the player's, also where the
//! answer has resolved and is off the stack again.

use crate::decision::opposes;
use baylee_core::ids::PlayerId;
use baylee_view::{PlayerView, PublicObject, Step};

/// What the views have shown since the stack was last empty: read off every
/// view, because the one a question comes with no longer has what resolved.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct Responses {
    at: Option<(u32, Step)>,
    heard: bool,
}

impl Responses {
    /// Reads the next view. An answer is an opponent's object above one of
    /// the player's side: what an opponent began themselves answers nothing.
    /// A step ends only with an empty stack (CR 500.2), so a new one is a new
    /// beginning.
    pub fn see(&mut self, view: &PlayerView, same_side: impl Fn(PlayerId, PlayerId) -> bool) {
        let at = Some((view.turn, view.step));
        if self.at != at {
            *self = Self { at, heard: false };
        }
        let theirs = |object: &PublicObject| opposes(view, object, view.seat, &same_side);
        self.heard |= view
            .stack
            .iter()
            .skip_while(|object| theirs(object))
            .any(theirs);
    }

    /// The player has priority over an empty stack: everything that was
    /// answered, and every trigger that came of it, is done.
    pub const fn settle(&mut self) {
        self.heard = false;
    }

    /// Whether an opponent has answered.
    #[must_use]
    pub const fn heard(&self) -> bool {
        self.heard
    }
}

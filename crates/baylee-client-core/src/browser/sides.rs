//! Two piles side by side, each in a list of its own.

use super::{BrowseZone, Browser};

impl Browser {
    /// The two piles that can stand side by side: exactly two are ticked, or
    /// another one is looked at beside the pile a question is about. The
    /// question's own is on the left.
    #[must_use]
    pub fn two_piles(&self) -> Option<[BrowseZone; 2]> {
        if self.narrow {
            return None;
        }
        if let Some(asked) = self.locked {
            return self.peek.map(|other| [asked, other]);
        }
        let mut ticked = self.tabs.iter().copied();
        match (ticked.next(), ticked.next(), ticked.next()) {
            (Some(one), Some(other), None) => Some([one, other]),
            _ => None,
        }
    }

    /// Those two, while the player has them side by side.
    #[must_use]
    pub fn sides(&self) -> Option<[BrowseZone; 2]> {
        self.two_piles().filter(|_| !self.joined)
    }

    /// Puts two piles side by side, or runs them together again.
    pub fn toggle_sides(&mut self) {
        if self.two_piles().is_some() {
            self.joined = !self.joined;
        }
    }

    /// The counts and rules beside two lists follow the card pointed at.
    #[must_use]
    pub fn pointed_pile(&self, view: &super::PlayerView) -> Option<BrowseZone> {
        let Some([left, right]) = self.sides() else {
            return self.alone();
        };
        Some(
            if self
                .pointed_out()
                .is_some_and(|id| in_pile(view, right, id))
            {
                right
            } else {
                left
            },
        )
    }

    /// The pile looked at in place of the question's own. Side by side with
    /// it the question's cards are there too, and are answered with.
    #[must_use]
    pub(super) fn looks_away(&self) -> bool {
        self.peek.is_some() && self.sides().is_none()
    }
}

pub(super) fn in_pile(view: &super::PlayerView, pile: BrowseZone, id: super::ObjectId) -> bool {
    if let BrowseZone::ShownHand(player) = pile {
        return view
            .shared_hands
            .iter()
            .any(|hand| hand.player == player && hand.cards.iter().any(|card| card.id == id));
    }
    super::zone::objects_in(view, pile)
        .iter()
        .any(|object| object.id == id)
}

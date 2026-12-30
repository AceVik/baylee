//! The list of the deck this seat plays, for the table: what its library
//! still holds is counted from it.
//!
//! A game this client hosts knows it. For any other the deck is read once as
//! the seat sits down, by the request the builder opens a deck with, and what
//! comes back goes here and not into the builder.

use super::{Lobby, LobbyRequest};
use baylee_core::ids::CardIndex;

/// What was asked for, and what came.
#[derive(Clone, Default)]
pub(super) struct OwnList {
    /// The deck asked for, and whether its answer is still out.
    asked: Option<(String, bool)>,
    cards: Vec<CardIndex>,
}

impl OwnList {
    /// Keeps the rows of the deck that was asked for. Whether it was.
    pub(super) fn takes(&mut self, id: &str, cards: &[String], commanders: &[String]) -> bool {
        let waited = |(asked, out): &(String, bool)| *out && asked == id;
        if !self.asked.as_ref().is_some_and(waited) {
            return false;
        }
        self.gives_up();
        // A deck with a card this client does not know is not counted at all:
        // every chance would be a little wrong.
        self.cards = crate::deckcheck::saved_deck(cards, &[], commanders)
            .map(|deck| {
                let all = deck.main.iter().chain(&deck.commanders);
                all.map(|card| card.index).collect()
            })
            .unwrap_or_default();
        true
    }

    /// Some request failed. If it was this one, the next deck loaded is the
    /// builder's again.
    pub(super) const fn gives_up(&mut self) {
        if let Some((_, out)) = self.asked.as_mut() {
            *out = false;
        }
    }
}

impl Lobby {
    /// Whether the list of the deck this seat plays is still to be asked for:
    /// once for each deck, and only where it is certain which one that is.
    #[must_use]
    pub fn wants_the_own_list(&self) -> bool {
        let known = |id: &str| {
            let asked = self.own_list.asked.as_ref();
            asked.is_some_and(|(asked, _)| asked == id)
        };
        !self.busy
            && !self.offline()
            && !self.opening_deck
            && self.certain_deck().is_some_and(|deck| !known(&deck.id))
    }

    /// Asks for it.
    pub fn own_list_for_the_table(&mut self) -> Option<LobbyRequest> {
        if !self.wants_the_own_list() {
            return None;
        }
        let deck_id = self.certain_deck()?.id.clone();
        self.own_list = OwnList {
            asked: Some((deck_id.clone(), true)),
            cards: Vec::new(),
        };
        Some(LobbyRequest::LoadDeck { deck_id })
    }

    /// The list of the deck this seat plays, one entry a card; empty while it
    /// is not known.
    #[must_use]
    pub fn own_list(&self) -> &[CardIndex] {
        let Some((asked, false)) = self.own_list.asked.as_ref() else {
            return &[];
        };
        match self.certain_deck() {
            Some(deck) if deck.id == *asked => &self.own_list.cards,
            _ => &[],
        }
    }
}

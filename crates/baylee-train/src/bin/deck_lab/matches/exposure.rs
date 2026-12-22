//! For small, equal-size edits record the first pre-answer snapshot in
//! which a changed name was visible. A snapshot can miss a transient card.
//! Any copy of the name counts, even before a mulligan. These observations
//! identify neither a particular changed copy nor the cause of the result.

use baylee_cards::decks::LoadedDeck;
use baylee_core::ids::CardIndex;
use baylee_view::{PlayerView, PublicObject};
use serde::Serialize;
use std::collections::BTreeMap;

#[derive(Clone, Serialize)]
pub(super) struct Sighting {
    #[serde(skip)]
    index: CardIndex,
    name: String,
    extra_copies: u16,
    first_hand_turn: Option<u32>,
    first_battlefield_turn: Option<u32>,
    first_stack_turn: Option<u32>,
}

/// Names with more copies in this arm than in the comparison deck.
pub(super) fn excess(deck: &LoadedDeck, other: &LoadedDeck) -> Vec<Sighting> {
    if deck.main.len() != other.main.len() {
        return vec![];
    }
    let mut delta = BTreeMap::<CardIndex, u16>::new();
    for card in &deck.main {
        *delta.entry(card.index).or_default() += 1;
    }
    for card in &other.main {
        if let Some(n) = delta.get_mut(&card.index) {
            *n = n.saturating_sub(1);
        }
    }
    if delta.values().sum::<u16>() > 3 {
        return vec![];
    }
    delta
        .into_iter()
        .filter(|(_, n)| *n > 0)
        .map(|(index, extra_copies)| Sighting {
            index,
            name: baylee_seat::deckbuild::check::name_of(index),
            extra_copies,
            first_hand_turn: None,
            first_battlefield_turn: None,
            first_stack_turn: None,
        })
        .collect()
}

pub(super) fn note(changed: &mut [Sighting], view: &PlayerView) {
    for card in changed {
        let index = card.index;
        let ours = |obj: &PublicObject| {
            obj.owner == view.seat
                && obj.controller == view.seat
                && obj.card.is_some_and(|id| id.index == index)
        };
        if view.hand.iter().any(|c| c.card.index == index) {
            card.first_hand_turn.get_or_insert(view.turn);
        }
        if view.battlefield.iter().any(ours) {
            card.first_battlefield_turn.get_or_insert(view.turn);
        }
        if view.stack.iter().any(ours) {
            card.first_stack_turn.get_or_insert(view.turn);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn changed_names_are_counted_once_in_their_own_arm() {
        let deck = |forests, islands| {
            baylee_cards::ranked::registration(
                "standard",
                &[format!("{forests} Forest"), format!("{islands} Island")],
                &[],
                &[],
            )
            .unwrap()
            .deck
        };
        let base = deck(40, 20);
        let child = deck(38, 22);
        let removed = excess(&base, &child);
        assert_eq!(removed.len(), 1);
        assert_eq!(removed[0].name, "Forest");
        assert_eq!(removed[0].extra_copies, 2);
        assert_eq!(excess(&child, &base)[0].name, "Island");
        assert!(excess(&base, &deck(36, 24)).is_empty());
        assert!(excess(&base, &deck(40, 21)).is_empty());
    }
}

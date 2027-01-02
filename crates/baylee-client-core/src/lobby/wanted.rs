//! Which cards the decks at Baylee Central wait for, as the gateway is told
//! (`PUT /cards/wanted`, `docs/protocol/orders.md` §"Wanted cards").
//!
//! Central keeps those decks encrypted, so nobody can see what is missing in
//! them, and a card nobody knows of is not written first. The client says the
//! cards, all decks together, and nothing else of them.

use std::collections::BTreeSet;

use super::DeckSummary;

/// The cards a gateway keeps for one account.
pub const MOST: usize = 200;

/// Between two lists, in seconds: a deck that is being built changes its cards
/// by the minute, and only what it comes to is worth saying.
const APART: f64 = 180.0;

/// The cards these decks wait for, each once. `None` while that is not known:
/// a list takes the place of the one before, so half of one would take cards
/// away. `unread` says of a deck that it was tried and cannot be read; those are
/// left out, and with nothing known beside them nothing is said.
pub fn cards(decks: &[DeckSummary], unread: impl Fn(&DeckSummary) -> bool) -> Option<Vec<u32>> {
    let mut known = BTreeSet::new();
    let mut whole = true;
    for deck in decks {
        // The cards come with everything else that is read of a deck.
        if deck.style.is_some() {
            known.extend(&deck.missing);
        } else if unread(deck) {
            whole = false;
        } else {
            return None;
        }
    }
    (whole || !known.is_empty()).then(|| known.into_iter().take(MOST).collect())
}

/// What was said in this session, and when.
#[derive(Debug, Default)]
pub struct Said<S> {
    session: Option<S>,
    last: Option<(Vec<u32>, f64)>,
}

impl<S: PartialEq> Said<S> {
    /// The list to send now, `now` in seconds: once in each session, so that a
    /// gateway sees it is still true, and then only another one. It counts as
    /// said whatever comes of it: a gateway from before this cannot take it, and
    /// the next session says it again.
    pub fn due(&mut self, session: S, cards: Vec<u32>, now: f64) -> Option<Vec<u32>> {
        if self.session.as_ref() != Some(&session) {
            self.session = Some(session);
            self.last = None;
        }
        if let Some((last, at)) = &self.last
            && (*last == cards || now - at < APART)
        {
            return None;
        }
        self.last = Some((cards.clone(), now));
        Some(cards)
    }

    /// Whether another list than the last one is still to be said, when its time
    /// comes.
    #[must_use]
    pub fn waits(&self, cards: &[u32]) -> bool {
        matches!(&self.last, Some((last, _)) if last != cards)
    }
}

#[cfg(test)]
mod tests {
    use super::super::shelf::portrait::Style;
    use super::*;

    fn deck(missing: &[u32], read: bool) -> DeckSummary {
        DeckSummary {
            missing: missing.to_vec(),
            style: read.then_some(Style::Unclear),
            ..DeckSummary::default()
        }
    }

    #[test]
    fn all_decks_together_say_their_cards_once() {
        let decks = [deck(&[9, 4], true), deck(&[], true), deck(&[4, 7], true)];
        assert_eq!(cards(&decks, |_| false), Some(vec![4, 7, 9]));
        assert_eq!(cards(&[], |_| false), Some(vec![]), "no deck, no card");
        let many: Vec<u32> = (0..300).collect();
        assert_eq!(
            cards(&[deck(&many, true)], |_| false).map(|cards| cards.len()),
            Some(MOST)
        );
    }

    #[test]
    fn nothing_is_said_before_every_deck_is_read() {
        let decks = [deck(&[9], true), deck(&[], false)];
        assert_eq!(cards(&decks, |_| false), None);
        assert_eq!(cards(&decks, |_| true), Some(vec![9]));
        let none = [deck(&[], true), deck(&[], false)];
        assert_eq!(cards(&none, |_| true), None, "it would take a list away");
    }

    #[test]
    fn a_list_is_said_once_a_session_and_when_it_changes() {
        let mut said = Said::default();
        assert_eq!(said.due(1, vec![4], 10.0), Some(vec![4]));
        assert_eq!(said.due(1, vec![4], 900.0), None);
        assert!(!said.waits(&[4]), "nothing is left to say");
        assert_eq!(said.due(1, vec![4, 7], 901.0), Some(vec![4, 7]));
        // A deck that is being built is not followed card by card.
        assert_eq!(said.due(1, vec![4, 7, 8], 905.0), None);
        assert_eq!(said.due(1, vec![4, 9], 1_080.0), None);
        assert!(said.waits(&[4, 9]), "its time comes without a change");
        assert_eq!(said.due(1, vec![4, 9], 1_081.0), Some(vec![4, 9]));
        // The next session says it again, and an empty list too.
        assert_eq!(said.due(2, vec![4, 9], 1_082.0), Some(vec![4, 9]));
        assert_eq!(said.due(3, vec![], 1_083.0), Some(vec![]));
        assert_eq!(said.due(3, vec![], 9_999.0), None);
    }
}

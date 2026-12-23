//! "Whenever a creature dies, create a token that's a copy of that creature"
//! copies the creature as it died (CR 608.2h). Below rules revision 6 these
//! cards copied its card in the graveyard.
//!
//! A Clone is the case: what died was the creature it had copied, and what
//! lies in the graveyard is a Clone.

use super::kit::{AFTER, Answers, BEFORE, cast, play_out, walk};
#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_cards_dsl::counters;
use baylee_core::generated::index;
use lk::{P0, P1};

/// A card, the creature the Clone copies, and how many tokens its death
/// makes. A card that copies itself is what the Clone copies.
type Case = (CardIndex, CardIndex, usize);

/// Every card the change reached.
const CARDS: &[Case] = &[
    (index::CHRONOZOA, index::CHRONOZOA, 2),
    (index::GENESTEALER_PATRIARCH, index::UNIVERSAL_AUTOMATON, 1),
    (
        index::RATADRABIK_OF_URBORG,
        index::ISAMARU_HOUND_OF_KONDA,
        1,
    ),
    (index::UUGGUU_THE_OMNIPLASM, index::UNIVERSAL_AUTOMATON, 2),
    (index::VAULTBORN_TYRANT, index::VAULTBORN_TYRANT, 1),
];

/// The names of player 0's tokens after their Clone of `copied` has died.
fn tokens(revision: u16, card: CardIndex, copied: CardIndex) -> Vec<String> {
    let board: &[CardIndex] = if card == copied { &[] } else { &[card] };
    let mut e = lk::game_at(revision, SEED, board, &[copied], &[index::CLONE], &[]);
    let original = lk::obj(&e, P1, copied);
    cast(&mut e, index::CLONE, Answers::yes(&[original]));
    let clone = lk::obj(&e, P0, index::CLONE);
    // Nothing is left for the token to enter as a copy of.
    e.dev_state_mut(P0)
        .unwrap()
        .move_object(
            original,
            ZoneLocation::Exile(P1),
            baylee_engine::zone::ZonePosition::Top,
            baylee_engine::event::Cause::Setup,
        )
        .unwrap();
    lk::set_counters(&mut e, clone, CounterKind::Time, 0);
    lk::set_counters(&mut e, clone, counters::INFECTION, 1);
    baylee_engine::sba::destroy(e.dev_state_mut(P0).unwrap(), clone);
    e.apply(P0, PlayerAction::PassPriority).unwrap();
    play_out(&mut e, Answers::yes(&[]));
    lk::token_names(&e, P0)
}

/// Every card of the list, by both rules.
#[test]
fn a_copy_of_what_died_is_what_it_was() {
    let card = |case: &Case| case.0;
    walk(CARDS, card, |&(card, copied, amount)| {
        let name = baylee_cards::by_index(copied).unwrap().faces[0].name;
        assert_eq!(tokens(AFTER, card, copied), vec![name; amount], "after");
        let before = tokens(BEFORE, card, copied);
        assert!(!before.iter().any(|it| it == name), "before: {before:?}");
    });
}

//! "Whenever a creature dies, create a token that's a copy of that creature"
//! copies the creature as it died (CR 608.2h). Below rules revision 6 these
//! cards copied its card in the graveyard.
//!
//! A Clone is the case: what died was the creature it had copied, and what
//! lies in the graveyard is a Clone. A Glorious Anthem keeps a Clone alive
//! that copies nothing.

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

/// Player 0 with a Clone of player 1's `copied` beside `board` and the Anthem;
/// the original is gone, so nothing is left for a token to enter as a copy of
/// but what is on `board`.
fn with_a_clone(
    revision: u16,
    board: &[CardIndex],
    hand: &[CardIndex],
    copied: CardIndex,
) -> (Engine<RegistryLookup>, ObjectId) {
    let board = [board, &[index::GLORIOUS_ANTHEM]].concat();
    let hand = [hand, &[index::CLONE]].concat();
    let mut e = lk::game_at(revision, SEED, &board, &[copied], &hand, &[]);
    let original = lk::obj(&e, P1, copied);
    cast(&mut e, index::CLONE, Answers::yes(&[original]));
    let clone = lk::obj(&e, P0, index::CLONE);
    e.dev_state_mut(P0)
        .unwrap()
        .move_object(
            original,
            ZoneLocation::Exile(P1),
            baylee_engine::zone::ZonePosition::Top,
            baylee_engine::event::Cause::Setup,
        )
        .unwrap();
    e.refresh_offer();
    (e, clone)
}

/// Destroys `dying` at once and plays out what triggers.
fn die(e: &mut Engine<RegistryLookup>, dying: ObjectId) {
    baylee_engine::sba::destroy(e.dev_state_mut(P0).unwrap(), dying);
    e.apply(P0, PlayerAction::PassPriority).unwrap();
    play_out(e, Answers::yes(&[]));
}

/// The names of player 0's tokens after their Clone of `copied` has died.
fn tokens(revision: u16, card: CardIndex, copied: CardIndex) -> Vec<String> {
    let board: &[CardIndex] = if card == copied { &[] } else { &[card] };
    let (mut e, clone) = with_a_clone(revision, board, &[], copied);
    lk::set_counters(&mut e, clone, CounterKind::Time, 0);
    lk::set_counters(&mut e, clone, counters::INFECTION, 1);
    die(&mut e, clone);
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
        assert_eq!(before, vec!["Clone"; amount], "before");
    });
}

/// Genestealer Patriarch asks for no controller: a creature of player 1 dies,
/// and the copy is player 0's.
#[test]
fn what_another_player_controlled_is_copied_for_you() {
    let theirs = [index::UNIVERSAL_AUTOMATON];
    let mine = [index::GENESTEALER_PATRIARCH];
    let mut e = lk::game_at(AFTER, SEED, &mine, &theirs, &[], &[]);
    let dying = lk::obj(&e, P1, index::UNIVERSAL_AUTOMATON);
    lk::set_counters(&mut e, dying, counters::INFECTION, 1);
    die(&mut e, dying);
    assert_eq!(lk::token_names(&e, P0), ["Universal Automaton"]);
    assert!(lk::token_names(&e, P1).is_empty());
}

/// Wrath of God takes the Clone, another Ooze and Uugguu itself at once: each
/// of the two others is copied twice, Uugguu is not.
#[test]
fn each_of_several_that_died_at_once_is_copied() {
    for (revision, copied) in [(AFTER, "Universal Automaton"), (BEFORE, "Clone")] {
        let board = [index::UUGGUU_THE_OMNIPLASM, index::SCAVENGING_OOZE];
        let hand = [index::WRATH_OF_GOD];
        let (mut e, _) = with_a_clone(revision, &board, &hand, index::UNIVERSAL_AUTOMATON);
        cast(&mut e, index::WRATH_OF_GOD, Answers::yes(&[]));
        let mut names = lk::token_names(&e, P0);
        names.sort();
        let mut expected = [[copied; 2], ["Scavenging Ooze"; 2]].concat();
        expected.sort_unstable();
        assert_eq!(names, expected, "revision {revision}");
    }
}

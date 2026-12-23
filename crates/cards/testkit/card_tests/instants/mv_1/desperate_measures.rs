//! Desperate Measures: two cards for a creature that dies under your control.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("f1f3df1c-5c51-445a-b66d-eee4aab23691")
}

/// "Target creature gets +1/-1 until end of turn. When it dies under your
/// control this turn, draw two cards."
#[test]
fn your_creature_dies_and_two_cards_come() {
    let elves = index::LLANOWAR_ELVES;
    let mut e = kit::game_now(SEED, &[elves], &[], &[card()], &[]);
    let mine = kit::obj(&e, P0, elves);
    kit::float(&mut e, P0, &[(ManaColor::Black, 1)]);
    kit::cast_at(&mut e, P0, card(), &[mine], &[]);
    assert_eq!(kit::zone_of(&e, mine), Zone::Graveyard);
    assert_eq!(kit::cards_in_hand(&e, P0), 2);
}

/// Under another player's control it dies for nothing.
#[test]
fn their_creature_brings_no_cards() {
    let elves = index::LLANOWAR_ELVES;
    let mut e = kit::game_now(SEED, &[], &[elves], &[card()], &[]);
    let theirs = kit::obj(&e, P1, elves);
    let before = kit::cards_in_hand(&e, P1);
    kit::float(&mut e, P0, &[(ManaColor::Black, 1)]);
    kit::cast_at(&mut e, P0, card(), &[theirs], &[]);
    assert_eq!(kit::zone_of(&e, theirs), Zone::Graveyard);
    assert_eq!(kit::cards_in_hand(&e, P0), 0);
    assert_eq!(kit::cards_in_hand(&e, P1), before);
}

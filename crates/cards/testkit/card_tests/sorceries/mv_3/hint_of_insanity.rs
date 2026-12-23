//! Hint of Insanity: both of a pair, and neither of two lands.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("4db59824-6bcb-4707-977b-0ff699d8662b")
}

/// "Discards all nonland cards with the same name as another card in their
/// hand."
#[test]
fn both_of_a_pair_go_and_lands_stay() {
    let (bears, giant, forest) = (index::GRIZZLY_BEARS, index::HILL_GIANT, index::FOREST);
    let hand = [bears, giant, forest, bears, forest];
    let mut e = kit::game_now(SEED, &[], &[], &[card()], &hand);
    cast_with_floating(&mut e, P0, card());
    kit::aim_player(&mut e, P1);
    kit::settle(&mut e);
    assert_eq!(kit::cards_in_hand(&e, P1), 3);
    assert!(in_hand(&e, P1, bears).is_none());
    assert!(in_hand(&e, P1, giant).is_some() && in_hand(&e, P1, forest).is_some());
}

//! Heightened Awareness: the hand goes, then two cards a turn.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("a69a0720-35fb-450d-8d48-8e51a14ffa49")
}

/// Both cards in hand are in the graveyard before it is there, and the next
/// draw step brings the turn's card and one more.
#[test]
fn it_costs_the_hand_and_draws_two() {
    let hand = [card(), index::GRIZZLY_BEARS, index::HILL_GIANT];
    let mut e = kit::game_now(SEED, &[], &[], &hand, &[]);
    cast_with_floating(&mut e, P0, card());
    kit::settle(&mut e);
    assert!(on_battlefield(&e, P0, card()).is_some());
    assert_eq!(kit::cards_in_hand(&e, P0), 0);
    let grave = e.state().zones.list(ZoneLocation::Graveyard(P0)).len();
    assert_eq!(grave, 2);
    kit::next_main(&mut e, P0);
    assert_eq!(kit::cards_in_hand(&e, P0), 2);
}

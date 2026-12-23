//! Mary Read and Anne Bonny: a Treasure for an Island thrown overboard.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::P0;

fn card() -> CardIndex {
    card_index("5182de2d-aceb-450e-bd20-8bc7db124334")
}

/// The Treasures made by discarding this card.
#[track_caller]
fn treasures(discard: CardIndex) -> usize {
    let mut e = kit::game_now(SEED, &[card()], &[], &[discard], &[]);
    let gone = in_hand(&e, P0, discard).unwrap();
    activate(&mut e, P0, card(), 0);
    kit::resolve_with(&mut e, &[gone]);
    assert_eq!(kit::zone_of(&e, gone), Zone::Graveyard);
    let made = tokens_of(&e, P0);
    assert!(made.iter().all(|id| kit::tapped(&e, *id)));
    made.len()
}

/// "Whenever you discard an Island, Pirate, or Vehicle card, create a tapped
/// Treasure token."
#[test]
fn an_island_is_treasure_and_a_forest_is_not() {
    assert_eq!(treasures(index::ISLAND), 1);
    assert_eq!(treasures(index::FOREST), 0);
}

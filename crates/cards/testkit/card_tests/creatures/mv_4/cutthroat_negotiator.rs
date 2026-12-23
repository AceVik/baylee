//! Cutthroat Negotiator: a parley that pays in tapped Treasure.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("af14101a-9cc0-4bd3-a9f9-2726353e40ff")
}

/// "Whenever this creature attacks, each player reveals the top card of their
/// library. For each nonland card revealed this way, you create a tapped
/// Treasure token. Then each player draws a card."
#[test]
fn each_nonland_card_revealed_is_a_tapped_treasure() {
    let bears = index::GRIZZLY_BEARS;
    let mut e = kit::game_now(SEED, &[card()], &[], &[bears], &[]);
    let revealed = kit::put_on_top(&mut e, P0, bears);
    let attacker = kit::obj(&e, P0, card());
    let held = [P0, P1].map(|seat| kit::cards_in_hand(&e, seat));
    kit::attack(&mut e, &[attacker]);
    let treasures: Vec<ObjectId> = e
        .state()
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .copied()
        .filter(|id| e.state().object(*id).is_some_and(|o| !o.is_card()))
        .collect();
    assert_eq!(treasures.len(), 1, "a Forest lay on the other library");
    assert_eq!(e.state().object(treasures[0]).unwrap().controller, P0);
    assert!(kit::tapped(&e, treasures[0]));
    assert_eq!(in_hand(&e, P0, bears), Some(revealed));
    let now = [P0, P1].map(|seat| kit::cards_in_hand(&e, seat));
    assert_eq!(now, held.map(|n| n + 1));
}

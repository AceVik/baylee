//! Hidden Herd, played: an opponent's nonbasic land wakes the Beasts, a basic one does not.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("8e7c5649-41c2-4a0c-b873-e6f6c5908567")
}

#[test]
fn a_nonbasic_land_played_by_an_opponent_wakes_it() {
    let mut e = kit::game_now(
        SEED,
        &[card()],
        &[],
        &[index::PAINTED_BLUFFS],
        &[forest(), index::PAINTED_BLUFFS],
    );
    let herd = kit::obj(&e, P0, card());
    let creature = baylee_cards_dsl::TypeSet::CREATURE;
    play_land(&mut e, P0, index::PAINTED_BLUFFS);
    kit::settle(&mut e);
    assert!(!types(&e, herd).contains(creature), "your own land");
    kit::next_main(&mut e, P1);
    play_land(&mut e, P1, forest());
    kit::settle(&mut e);
    assert!(!types(&e, herd).contains(creature), "a basic land");
    kit::next_main(&mut e, P1);
    play_land(&mut e, P1, index::PAINTED_BLUFFS);
    kit::settle(&mut e);
    assert!(types(&e, herd).contains(creature));
    assert_eq!(pt(&e, herd), (3, 3));
    assert!(!types(&e, herd).contains(baylee_cards_dsl::TypeSet::ENCHANTMENT));
}

//! Autumn Willow: shroud, and {G} for one player to aim at it all the same
//! this turn.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("c8c868f8-19a5-4cc5-b769-aa382f7b97ad")
}

/// The green mana opens the Willow for player 0 alone.
#[test]
fn only_the_target_player_may_aim_at_it() {
    let hand = [index::GIANT_GROWTH];
    let mut e = kit::game_now(SEED, &[card()], &[], &hand, &[index::SWORDS_TO_PLOWSHARES]);
    let willow = kit::obj(&e, P0, card());
    kit::float(&mut e, P0, &[(ManaColor::Green, 2)]);
    assert!(!kit::castable(&e, P0, index::GIANT_GROWTH), "shroud");
    kit::use_ability(&mut e, P0, card(), 0, &[], &[P0]);
    assert!(kit::castable(&e, P0, index::GIANT_GROWTH));
    kit::pass_once(&mut e);
    kit::float(&mut e, P1, &[(ManaColor::White, 1)]);
    assert!(
        !kit::castable(&e, P1, index::SWORDS_TO_PLOWSHARES),
        "not player 1"
    );
    kit::next_main(&mut e, P0);
    kit::float(&mut e, P0, &[(ManaColor::Green, 1)]);
    assert!(
        !kit::castable(&e, P0, index::GIANT_GROWTH),
        "until end of turn"
    );
    assert_eq!(pt(&e, willow), (4, 4));
}

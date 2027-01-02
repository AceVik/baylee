//! `hope_of_ghirapur.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0, P1};
use baylee_core::generated::index;

/// "Target player who was dealt combat damage by Hope of Ghirapur this turn",
/// and what that player may not cast until your next turn.
#[test]
fn only_the_player_it_hit_is_kept_from_noncreature_spells() {
    let hope = card_index("1a20e805-c80b-4710-917b-706d29ec395e");
    let (bolt, bears) = (index::LIGHTNING_BOLT, index::GRIZZLY_BEARS);
    let mut e = lk::game_now(SEED, &[hope], &[], &[], &[bolt, bears]);
    assert!(!lk::offered(&e, hope, P0, 0));
    let id = lk::obj(&e, P0, hope);
    lk::attack(&mut e, &[id]);
    pass_until(&mut e, |e| {
        lk::life(e, P1) < 20
            && matches!(e.pending(), Pending::Priority { player, .. } if *player == P0)
    });
    activate(&mut e, P0, hope, 0);
    lk::aim(&mut e, &[], &[P1]);
    lk::settle(&mut e);
    lk::next_main(&mut e, P1);
    lk::float(&mut e, P1, &[(ManaColor::Red, 1), (ManaColor::Green, 2)]);
    assert!(!lk::castable(&e, P1, bolt));
    assert!(lk::castable(&e, P1, bears));
}

//! `river_kelpie.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0, P1};
use baylee_core::generated::index;

/// What enters from a graveyard and what is cast from one each draw a card,
/// whoever does it; what enters from a hand does not.
#[test]
fn it_draws_for_what_leaves_a_graveyard() {
    let kelpie = card_index("ef5c93ae-91e0-4edb-b8a3-1171a3694bb8");
    let (bears, reanimate, twice) = (index::GRIZZLY_BEARS, index::REANIMATE, index::THINK_TWICE);
    let mut e = lk::game_now(SEED, &[kelpie], &[], &[bears, reanimate, twice], &[bears]);
    lk::float(&mut e, P0, &[(ManaColor::Green, 2)]);
    cast_with_floating(&mut e, P0, bears);
    lk::settle(&mut e);
    assert_eq!(lk::cards_in_hand(&e, P0), 2);
    let dead = lk::into_graveyard(&mut e, P1, bears);
    lk::float(&mut e, P0, &[(ManaColor::Black, 1)]);
    lk::cast_at(&mut e, P0, reanimate, &[dead], &[]);
    assert_eq!(lk::cards_in_hand(&e, P0), 2);
    let spell = lk::into_graveyard(&mut e, P0, twice);
    lk::float(&mut e, P0, &[(ManaColor::Blue, 3)]);
    lk::cast_card(&mut e, P0, spell, &[], &[], &[]);
    lk::settle(&mut e);
    assert_eq!(lk::cards_in_hand(&e, P0), 3);
}

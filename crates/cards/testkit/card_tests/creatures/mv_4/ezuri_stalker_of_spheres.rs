//! `ezuri_stalker_of_spheres.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0};

/// "You may pay {3}. If you do, proliferate twice": two cards, also where
/// there is no counter to add to.
#[test]
fn proliferating_twice_draws_two() {
    let ezuri = card_index("cffec16f-373b-43e7-a04c-4452987d7e02");
    let mut e = lk::game_now(SEED, &[], &[], &[ezuri], &[]);
    lk::float(&mut e, P0, &[(ManaColor::Green, 4), (ManaColor::Blue, 3)]);
    cast_with_floating(&mut e, P0, ezuri);
    lk::resolve_with(&mut e, &[]);
    assert_eq!(lk::cards_in_hand(&e, P0), 2);
}

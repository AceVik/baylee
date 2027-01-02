//! `orysa_tide_choreographer.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0};
use baylee_core::generated::index;

/// "{3} less to cast if creatures you control have total toughness 10 or
/// greater": yours alone count.
#[test]
fn ten_toughness_make_it_cheaper() {
    let orysa = card_index("cf56a5b4-48fa-4d53-a4b9-14afe079c1d3");
    let (wall, bears) = (index::WALL_OF_STONE, index::GRIZZLY_BEARS);
    let mut e = lk::game_now(SEED, &[wall], &[bears], &[orysa], &[]);
    lk::float(&mut e, P0, &[(ManaColor::Blue, 2)]);
    assert!(!lk::castable(&e, P0, orysa));
    let mut e = lk::game_now(SEED, &[wall, bears], &[], &[orysa], &[]);
    lk::float(&mut e, P0, &[(ManaColor::Blue, 2)]);
    cast_with_floating(&mut e, P0, orysa);
    lk::settle(&mut e);
    assert_eq!(lk::cards_in_hand(&e, P0), 2);
}

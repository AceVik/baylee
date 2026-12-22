//! `cards/creatures/mv_1/studious_first_year.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

#[test]
fn it_enters_prepared_to_grow_a_land() {
    let card = index::STUDIOUS_FIRST_YEAR;
    let mut e = kit::game_now(SEED, &[], &[], &[card, index::ISLAND], &[]);
    let id = in_hand(&e, P0, card).unwrap();
    let island = kit::put_on_top(&mut e, P0, index::ISLAND);
    kit::float(&mut e, P0, &[(ManaColor::Green, 1)]);
    cast_with_floating(&mut e, P0, card);
    kit::settle(&mut e);
    assert!(kit::is_prepared(&e, id));
    kit::float(&mut e, P0, &[(ManaColor::Green, 2)]);
    kit::cast_prepared(&mut e, P0, id);
    kit::resolve_with(&mut e, &[island]);
    assert_eq!(kit::zone_of(&e, island), Zone::Battlefield);
    assert!(is_tapped(&e, island));
}

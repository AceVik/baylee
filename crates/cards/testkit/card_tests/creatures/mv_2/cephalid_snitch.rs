//! Cephalid Snitch: its sacrifice takes protection from black, and only from
//! black, for the turn.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("15093579-8258-41d2-9738-aaa7e3824c40")
}

#[test]
fn the_creature_loses_protection_from_black() {
    let theirs = [index::WHITE_KNIGHT];
    let mut e = kit::game_now(SEED, &[card()], &theirs, &[index::TERROR], &[]);
    let knight = kit::obj(&e, P1, index::WHITE_KNIGHT);
    kit::float(&mut e, P0, &[(ManaColor::Black, 2)]);
    kit::use_ability(&mut e, P0, card(), 0, &[knight], &[]);
    kit::cast_at(&mut e, P0, index::TERROR, &[knight], &[]);
    assert_eq!(kit::zone_of(&e, knight), Zone::Graveyard);
}

/// Akroma has protection from black and from red: red is still kept out.
#[test]
fn another_color_stays_protected_from() {
    let theirs = [index::AKROMA_ANGEL_OF_WRATH];
    let hand = [index::VENDETTA, index::THREATEN];
    let mut e = kit::game_now(SEED, &[card()], &theirs, &hand, &[]);
    let akroma = kit::obj(&e, P1, index::AKROMA_ANGEL_OF_WRATH);
    kit::float(&mut e, P0, &[(ManaColor::Black, 1), (ManaColor::Red, 3)]);
    kit::use_ability(&mut e, P0, card(), 0, &[akroma], &[]);
    assert!(kit::castable(&e, P0, index::VENDETTA), "black may");
    assert!(!kit::castable(&e, P0, index::THREATEN), "red may not");
    kit::next_main(&mut e, P0);
    kit::float(&mut e, P0, &[(ManaColor::Black, 1)]);
    assert!(!kit::castable(&e, P0, index::VENDETTA), "until end of turn");
}

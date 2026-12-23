//! Standstill, played: whoever breaks it pays all of their opponents.

use super::*;
use baylee_card_testkit::card_tests::{legends_kit as kit, seats_kit as seats};
use baylee_core::generated::index;
use kit::{P0, P1};
use seats::P2;

fn card() -> CardIndex {
    card_index("fea4cb32-0329-4199-9abe-bff0cc45882a")
}

#[test]
fn the_breakers_opponents_draw_three_each_and_only_once() {
    let bolts = [index::LIGHTNING_BOLT, index::LIGHTNING_BOLT];
    let mut e = seats::table(SEED, &[(&[card()], &[]), (&[], &bolts), (&[], &[])]);
    let standstill = kit::obj(&e, P0, card());
    seats::main_of(&mut e, P1);
    let before = seats::hands(&e);
    kit::float(&mut e, P1, &[(ManaColor::Red, 2)]);
    // Both spells are cast before the first of the two triggers resolves.
    cast_with_floating(&mut e, P1, index::LIGHTNING_BOLT);
    kit::aim(&mut e, &[], &[P1]);
    cast_with_floating(&mut e, P1, index::LIGHTNING_BOLT);
    kit::aim(&mut e, &[], &[P1]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, standstill), Zone::Graveyard);
    assert_eq!(
        seats::hands(&e),
        [before[0] + 3, before[1] - 2, before[2] + 3],
        "the second trigger sacrifices nothing"
    );
}

#[test]
fn breaking_your_own_leaves_you_out() {
    let mut e = seats::table(
        SEED,
        &[(&[card()], &[index::GRIZZLY_BEARS]), (&[], &[]), (&[], &[])],
    );
    let before = seats::hands(&e);
    kit::float(&mut e, P0, &[(ManaColor::Green, 2)]);
    kit::cast_at(&mut e, P0, index::GRIZZLY_BEARS, &[], &[]);
    assert_eq!(
        seats::hands(&e),
        [before[0] - 1, before[1] + 3, before[2] + 3]
    );
    assert!(on_battlefield(&e, P2, card()).is_none());
}

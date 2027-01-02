//! `rosie_cotton_of_south_lane.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0};
use baylee_core::generated::index;

/// "Whenever you create a token, put a +1/+1 counter on target creature you
/// control other than Rosie Cotton", beginning with her own Food.
#[test]
fn her_food_feeds_another() {
    let rosie = card_index("168d5711-4459-440f-8de4-aabffd47c44d");
    let bears = index::GRIZZLY_BEARS;
    let mut e = lk::game_now(SEED, &[bears], &[], &[rosie], &[]);
    let other = lk::obj(&e, P0, bears);
    lk::float(&mut e, P0, &[(ManaColor::White, 3)]);
    cast_with_floating(&mut e, P0, rosie);
    lk::go_on(&mut e);
    let Pending::ChooseTargets { options, .. } = e.pending() else {
        panic!("who gets the counter, got {:?}", e.pending());
    };
    assert_eq!(*options, [other]);
    lk::aim(&mut e, &[other], &[]);
    lk::settle(&mut e);
    assert_eq!(pt(&e, other), (3, 3));
    assert_eq!(lk::token_names(&e, P0), ["Food"]);
}

//! `mirkwood_bats.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0, P1};
use baylee_core::generated::index;

/// "Whenever you create or sacrifice a token, each opponent loses 1 life":
/// once for each of two Soldiers, and not for a token somebody else makes.
#[test]
fn each_token_costs_a_life() {
    let bats = card_index("0636b6c3-0662-420a-b30d-f0a14e7c512d");
    let alarm = index::RAISE_THE_ALARM;
    let mut e = lk::game_now(SEED, &[bats], &[], &[alarm], &[alarm]);
    lk::float(&mut e, P0, &[(ManaColor::White, 2)]);
    cast_with_floating(&mut e, P0, alarm);
    lk::settle(&mut e);
    assert_eq!(lk::life(&e, P1), 18);
    lk::next_main(&mut e, P1);
    lk::float(&mut e, P1, &[(ManaColor::White, 2)]);
    cast_with_floating(&mut e, P1, alarm);
    lk::settle(&mut e);
    assert_eq!((lk::life(&e, P0), lk::life(&e, P1)), (20, 18));
}

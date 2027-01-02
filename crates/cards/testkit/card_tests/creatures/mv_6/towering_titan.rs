//! `towering_titan.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0};
use baylee_core::generated::index;

/// "Enters with X +1/+1 counters on it, where X is the total toughness of
/// other creatures you control."
#[test]
fn it_is_as_large_as_the_others_are_tough() {
    let titan = card_index("a95309ac-f920-474d-81b5-0f68c8a54f34");
    let mine = [index::WALL_OF_STONE, index::CRAW_WURM];
    let mut e = lk::game_now(SEED, &mine, &[index::CRAW_WURM], &[titan], &[]);
    lk::float(&mut e, P0, &[(ManaColor::Green, 6)]);
    cast_with_floating(&mut e, P0, titan);
    lk::settle(&mut e);
    assert_eq!(pt(&e, lk::obj(&e, P0, titan)), (12, 12));
}

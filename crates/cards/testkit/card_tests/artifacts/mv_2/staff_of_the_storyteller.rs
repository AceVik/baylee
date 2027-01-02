//! `staff_of_the_storyteller.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0};
use baylee_core::generated::index;

/// "Whenever you create one or more creature tokens": once for two Soldiers.
/// A counter is a card later.
#[test]
fn stories_are_told_of_tokens() {
    let staff = card_index("0c4e2c90-c17b-42cc-b4d7-cf75970fbe90");
    let mut e = lk::game_now(SEED, &[], &[], &[staff, index::RAISE_THE_ALARM], &[]);
    lk::float(&mut e, P0, &[(ManaColor::White, 5)]);
    cast_with_floating(&mut e, P0, staff);
    lk::settle(&mut e);
    let id = lk::obj(&e, P0, staff);
    let story = baylee_cards_dsl::counters::STORY;
    assert_eq!(counters_on(&e, id, story), 1, "its own Spirit");
    cast_with_floating(&mut e, P0, index::RAISE_THE_ALARM);
    lk::settle(&mut e);
    assert_eq!(counters_on(&e, id, story), 2);
    activate(&mut e, P0, staff, 2);
    lk::settle(&mut e);
    assert_eq!(
        (counters_on(&e, id, story), lk::cards_in_hand(&e, P0)),
        (1, 1)
    );
}

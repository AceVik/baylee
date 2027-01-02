//! `wildborn_preserver.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0};
use baylee_core::generated::index;

/// What is paid as X comes back as counters.
#[test]
fn another_creature_may_make_it_grow() {
    let preserver = card_index("55cec4bc-3de6-4c0d-a4cc-c5a30849fbda");
    let bears = index::GRIZZLY_BEARS;
    let mut e = lk::game_now(SEED, &[preserver], &[], &[bears], &[]);
    lk::float(&mut e, P0, &[(ManaColor::Green, 5)]);
    cast_with_floating(&mut e, P0, bears);
    lk::resolve_with(&mut e, &[]);
    let elf = lk::obj(&e, P0, preserver);
    assert_eq!(counters_on(&e, elf, CounterKind::P1P1), 3);
}

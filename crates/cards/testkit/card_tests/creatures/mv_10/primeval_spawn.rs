//! `primeval_spawn.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0};
use baylee_core::generated::index;

/// Put onto the battlefield without being cast, it is exiled instead.
#[test]
fn it_is_exiled_unless_it_was_cast() {
    let spawn = card_index("a11c6601-7e91-4def-bfea-bb34023ef3c6");
    let piper = index::ELVISH_PIPER;
    let mut e = lk::game_now(SEED, &[piper], &[], &[spawn], &[]);
    let card = in_hand(&e, P0, spawn).unwrap();
    lk::float(&mut e, P0, &[(ManaColor::Green, 1)]);
    activate(&mut e, P0, piper, 0);
    lk::resolve_with(&mut e, &[card]);
    assert_eq!(lk::zone_of(&e, card), Zone::Exile);
}

//! `esix_fractal_bloom.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0, P1};
use baylee_core::generated::index;

/// "The first time you would create one or more tokens during each of your
/// turns": two Soldiers become two copies of the chosen creature, and the next
/// two stay Soldiers.
#[test]
fn only_the_first_tokens_of_the_turn_become_copies() {
    let esix = card_index("9d22960b-babc-4cf3-b228-d32e13bc6014");
    let alarm = index::RAISE_THE_ALARM;
    let mut e = lk::game_now(
        SEED,
        &[esix, index::GRIZZLY_BEARS],
        &[],
        &[alarm, alarm],
        &[],
    );
    let bears = lk::obj(&e, P0, index::GRIZZLY_BEARS);
    lk::float(&mut e, P0, &[(ManaColor::White, 4)]);
    lk::cast_until_asked(&mut e, P0, alarm);
    lk::resolve_with(&mut e, &[bears]);
    assert_eq!(lk::token_names(&e, P0), ["Grizzly Bears", "Grizzly Bears"]);
    lk::cast_until_asked(&mut e, P0, alarm);
    assert!(
        matches!(e.pending(), Pending::Priority { .. }),
        "nothing is asked"
    );
    assert_eq!(
        lk::token_names(&e, P0),
        ["Grizzly Bears", "Grizzly Bears", "Soldier", "Soldier"]
    );
}

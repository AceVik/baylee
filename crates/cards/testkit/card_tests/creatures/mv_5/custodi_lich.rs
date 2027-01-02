//! `custodi_lich.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0, P1};
use baylee_core::generated::index;

/// "Whenever you become the monarch, target player sacrifices a creature of
/// their choice."
#[test]
fn the_new_monarch_takes_a_creature() {
    let lich = card_index("0d95ee14-9ff0-4d7f-be56-361a500ce36f");
    let bears = index::GRIZZLY_BEARS;
    let mut e = lk::game_now(SEED, &[], &[bears], &[lich], &[]);
    let theirs = lk::obj(&e, P1, bears);
    lk::float(&mut e, P0, &[(ManaColor::Black, 5)]);
    cast_with_floating(&mut e, P0, lich);
    lk::go_on(&mut e);
    assert_eq!(e.state().monarch, Some(P0));
    lk::aim(&mut e, &[], &[P1]);
    lk::resolve_with(&mut e, &[theirs]);
    assert_eq!(lk::zone_of(&e, theirs), Zone::Graveyard);
}

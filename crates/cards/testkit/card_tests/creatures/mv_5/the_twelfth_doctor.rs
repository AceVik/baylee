//! `the_twelfth_doctor.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0, P1};
use baylee_core::generated::index;

/// The first spell from anywhere but the hand has demonstrate; each copy you
/// make puts a counter on the Doctor, and the opponent's copy is not yours.
#[test]
fn a_spell_from_the_graveyard_is_demonstrated() {
    let doctor = card_index("9ecf19ba-754e-4bb3-b526-fe9df87a0f08");
    let twice = index::THINK_TWICE;
    let mut e = lk::game_now(SEED, &[doctor], &[], &[twice, twice], &[]);
    let id = lk::obj(&e, P0, doctor);
    lk::float(&mut e, P0, &[(ManaColor::Blue, 2)]);
    cast_with_floating(&mut e, P0, twice);
    lk::settle(&mut e);
    assert_eq!((pt(&e, id), lk::cards_in_hand(&e, P0)), ((4, 4), 2));
    let theirs = lk::cards_in_hand(&e, P1);
    let spell = lk::into_graveyard(&mut e, P0, twice);
    lk::float(&mut e, P0, &[(ManaColor::Blue, 3)]);
    lk::cast_card(&mut e, P0, spell, &[], &[], &[]);
    lk::resolve_with(&mut e, &[]);
    assert_eq!((pt(&e, id), lk::cards_in_hand(&e, P0)), ((5, 5), 3));
    assert_eq!(lk::cards_in_hand(&e, P1), theirs + 1);
}

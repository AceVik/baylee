//! `the_lord_of_pain.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0, P1};
use baylee_core::generated::index;

/// "Choose another target player": another than the one who cast the spell,
/// whoever controls the Lord.
#[test]
fn a_first_spell_hurts_somebody_else() {
    let lord = card_index("b194f277-5045-4391-8b48-d555a6d657a7");
    let (bears, lions) = (index::GRIZZLY_BEARS, index::SAVANNAH_LIONS);
    let mut e = lk::game_now(SEED, &[lord], &[], &[bears, lions], &[bears]);
    lk::float(&mut e, P0, &[(ManaColor::Green, 2)]);
    cast_with_floating(&mut e, P0, bears);
    lk::resolve_with(&mut e, &[]);
    assert_eq!((lk::life(&e, P0), lk::life(&e, P1)), (20, 18));
    // The second spell of the turn does nothing.
    lk::float(&mut e, P0, &[(ManaColor::White, 1)]);
    cast_with_floating(&mut e, P0, lions);
    lk::settle(&mut e);
    assert_eq!((lk::life(&e, P0), lk::life(&e, P1)), (20, 18));
    lk::next_main(&mut e, P1);
    lk::float(&mut e, P1, &[(ManaColor::Green, 2)]);
    cast_with_floating(&mut e, P1, bears);
    lk::resolve_with(&mut e, &[]);
    assert_eq!((lk::life(&e, P0), lk::life(&e, P1)), (18, 18));
}

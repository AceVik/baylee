//! `ancient_cellarspawn.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0, P1};
use baylee_core::generated::index;

/// It makes a Demon cheaper by one, which is one mana less than its mana
/// value, and so the opponent loses 1 life.
#[test]
fn a_spell_cast_for_less_costs_the_opponent_life() {
    let horror = card_index("b8510b34-0e5f-4639-9db1-1ba40d84b800");
    let demon = index::LORD_OF_THE_PIT;
    let mut e = lk::game_now(SEED, &[horror], &[], &[demon, index::GRIZZLY_BEARS], &[]);
    let life = lk::life(&e, P1);
    lk::float(&mut e, P0, &[(ManaColor::Green, 2)]);
    lk::cast_at(&mut e, P0, index::GRIZZLY_BEARS, &[], &[]);
    assert_eq!(lk::life(&e, P1), life, "paid in full");
    lk::float(&mut e, P0, &[(ManaColor::Black, 6)]);
    cast_with_floating(&mut e, P0, demon);
    lk::resolve_with(&mut e, &[]);
    assert_eq!(lk::life(&e, P1), life - 1);
}

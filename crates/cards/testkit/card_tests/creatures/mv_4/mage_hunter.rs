//! `mage_hunter.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0, P1};
use baylee_core::generated::index;

/// "Whenever an opponent casts or copies an instant or sorcery spell, they
/// lose 1 life": the spell and its copy, and nothing for your own.
#[test]
fn an_opponents_spell_and_its_copy_cost_them_life() {
    let hunter = card_index("e3d2df4d-8c79-4391-bc4e-69325958a5be");
    let (bolt, twincast) = (index::LIGHTNING_BOLT, index::TWINCAST);
    let mut e = lk::game_now(SEED, &[], &[hunter], &[bolt, twincast], &[bolt]);
    lk::float(&mut e, P0, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut e, P0, bolt);
    lk::aim(&mut e, &[], &[P1]);
    let spell = e.state().zones.list(ZoneLocation::Stack)[0];
    lk::float(&mut e, P0, &[(ManaColor::Blue, 2)]);
    cast_with_floating(&mut e, P0, twincast);
    lk::aim(&mut e, &[spell], &[]);
    lk::resolve_with(&mut e, &[]);
    assert_eq!((lk::life(&e, P0), lk::life(&e, P1)), (17, 14));
    lk::next_main(&mut e, P1);
    lk::float(&mut e, P1, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut e, P1, bolt, &[], &[P0]);
    assert_eq!((lk::life(&e, P0), lk::life(&e, P1)), (14, 14));
}

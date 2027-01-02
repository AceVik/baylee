//! `crag_saurian.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0, P1};
use baylee_core::generated::index;

/// "That source's controller gains control of this creature": whoever bolts
/// it has it.
#[test]
fn whoever_hurts_it_keeps_it() {
    let saurian = card_index("7779e3be-5c3d-454f-88c1-9c0a97ebff09");
    let bolt = index::LIGHTNING_BOLT;
    let mut e = lk::game_now(SEED, &[], &[saurian], &[bolt], &[]);
    let id = lk::obj(&e, P1, saurian);
    lk::float(&mut e, P0, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut e, P0, bolt, &[id], &[]);
    assert_eq!(e.state().object(id).unwrap().controller, P0);
    lk::next_main(&mut e, P1);
    assert_eq!(e.state().object(id).unwrap().controller, P0);
}

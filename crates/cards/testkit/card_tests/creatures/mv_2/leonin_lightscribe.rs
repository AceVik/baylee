//! `leonin_lightscribe.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0, P1};
use baylee_core::generated::index;

/// "Whenever you cast or copy an instant or sorcery spell": the bolt, the
/// spell that copies it and the copy are three.
#[test]
fn casting_and_copying_both_count() {
    let scribe = card_index("14079b33-cf68-4d16-962c-5c40518c4163");
    let (bolt, twincast) = (index::LIGHTNING_BOLT, index::TWINCAST);
    let mut e = lk::game_now(SEED, &[scribe], &[], &[bolt, twincast], &[]);
    let id = lk::obj(&e, P0, scribe);
    lk::float(&mut e, P0, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut e, P0, bolt);
    lk::aim(&mut e, &[], &[P1]);
    let spell = e.state().zones.list(ZoneLocation::Stack)[0];
    lk::float(&mut e, P0, &[(ManaColor::Blue, 2)]);
    cast_with_floating(&mut e, P0, twincast);
    lk::aim(&mut e, &[spell], &[]);
    lk::resolve_with(&mut e, &[]);
    assert_eq!(pt(&e, id), (5, 5));
    assert_eq!(lk::life(&e, P1), 14);
}

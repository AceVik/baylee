//! `adrenaline_jockey.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0, P1};
use baylee_core::generated::index;

/// One exhaust ability is heard by three: a counter here, a card for Rangers'
/// Refueler and Afterburner Expert out of the graveyard. And a spell on
/// somebody else's turn costs its caster 4 life.
#[test]
fn an_exhaust_ability_is_heard() {
    let jockey = card_index("c3dc6b0e-8790-4bd3-b166-63b2dc77488f");
    let refueler = card_index("8e7ac64d-42c3-4e3b-9a20-9f09ee9d8a7a");
    let expert = card_index("b4d19e3a-c2f8-4503-bcfa-1b46bde972e5");
    let bolt = index::LIGHTNING_BOLT;
    let mut e = lk::game_now(SEED, &[jockey, refueler], &[], &[expert, bolt], &[]);
    let waiting = lk::into_graveyard(&mut e, P0, expert);
    let (id, vehicle) = (lk::obj(&e, P0, jockey), lk::obj(&e, P0, refueler));
    lk::float(&mut e, P0, &[(ManaColor::Colorless, 4)]);
    activate(&mut e, P0, refueler, 2);
    lk::settle(&mut e);
    assert_eq!(counters_on(&e, id, CounterKind::P1P1), 1);
    assert_eq!(counters_on(&e, vehicle, CounterKind::P1P1), 1);
    assert_eq!(lk::cards_in_hand(&e, P0), 2);
    assert_eq!(lk::zone_of(&e, waiting), Zone::Battlefield);
    lk::next_main(&mut e, P1);
    lk::pass_once(&mut e);
    lk::float(&mut e, P0, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut e, P0, bolt, &[], &[P1]);
    assert_eq!((lk::life(&e, P0), lk::life(&e, P1)), (16, 17));
}

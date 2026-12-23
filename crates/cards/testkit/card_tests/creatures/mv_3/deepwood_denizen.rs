//! `cards/creatures/mv_3/deepwood_denizen.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

#[test]
fn every_counter_takes_one_off_the_draw() {
    let card = index::DEEPWOOD_DENIZEN;
    let mut e = kit::game_now(SEED, &[card, index::GRIZZLY_BEARS], &[], &[], &[]);
    let bears = kit::obj(&e, P0, index::GRIZZLY_BEARS);
    kit::float(&mut e, P0, &[(ManaColor::Green, 2)]);
    assert!(!kit::offered(&e, card, P0, 0));
    kit::set_counters(&mut e, bears, CounterKind::P1P1, 4);
    assert!(kit::offered(&e, card, P0, 0));
    kit::use_ability(&mut e, P0, card, 0, &[], &[]);
    assert_eq!(kit::pool_total(&e, P0), 0);
    assert_eq!(e.state().zones.list(ZoneLocation::Hand(P0)).len(), 1);
}

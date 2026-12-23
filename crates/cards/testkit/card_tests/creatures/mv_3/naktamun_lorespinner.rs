//! `cards/creatures/mv_3/naktamun_lorespinner.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

#[test]
fn an_empty_hand_prepares_it_and_the_wheel_deals_seven() {
    let card = index::NAKTAMUN_LORESPINNER;
    let mut e = kit::game_now(SEED, &[card], &[], &[], &[]);
    let id = kit::obj(&e, P0, card);
    kit::next_main(&mut e, P0);
    assert!(kit::is_prepared(&e, id));
    kit::float(&mut e, P0, &[(ManaColor::Red, 3)]);
    kit::cast_prepared(&mut e, P0, id);
    kit::settle(&mut e);
    for seat in [P0, P1] {
        assert_eq!(e.state().zones.list(ZoneLocation::Hand(seat)).len(), 7);
    }
}

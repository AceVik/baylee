//! `cards/creatures/mv_3/arni_brokenbrow.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

#[test]
fn boasting_sets_its_power_to_one_more_than_the_strongest_other() {
    let card = index::ARNI_BROKENBROW;
    let mut e = kit::game_now(SEED, &[card, index::SHIVAN_DRAGON], &[], &[], &[]);
    let id = kit::obj(&e, P0, card);
    kit::float(&mut e, P0, &[(ManaColor::Red, 1)]);
    assert!(!kit::offered(&e, card, P0, 0), "it has not attacked");
    kit::attack(&mut e, &[id]);
    kit::block(&mut e, &[]);
    kit::float(&mut e, P0, &[(ManaColor::Red, 1)]);
    activate(&mut e, P0, card, 0);
    kit::resolve_with(&mut e, &[]);
    assert_eq!(pt(&e, id), (6, 3));
    pass_until(&mut e, |e| e.state().turn.active == P1);
    assert_eq!(pt(&e, id), (3, 3));
}

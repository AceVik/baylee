//! `cards/creatures/mv_3/dirgur_focusmage.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

#[test]
fn a_five_mana_sorcery_prepares_it_and_costs_one_less() {
    let card = index::DIRGUR_FOCUSMAGE;
    let spell = index::MAKE_YOUR_OWN_LUCK;
    let mut e = kit::game_now(SEED, &[card], &[], &[spell], &[]);
    let id = kit::obj(&e, P0, card);
    kit::float(&mut e, P0, &[(ManaColor::Green, 3), (ManaColor::Blue, 1)]);
    cast_with_floating(&mut e, P0, spell);
    kit::resolve_with(&mut e, &[]);
    assert_eq!(kit::pool_total(&e, P0), 0);
    assert!(kit::is_prepared(&e, id));
    let hand = e.state().zones.list(ZoneLocation::Hand(P0)).len();
    kit::float(&mut e, P0, &[(ManaColor::Blue, 4)]);
    kit::cast_prepared(&mut e, P0, id);
    kit::resolve_with(&mut e, &[]);
    assert_eq!(
        e.state().zones.list(ZoneLocation::Hand(P0)).len(),
        hand + 3,
        "X is three with the first mana off"
    );
}

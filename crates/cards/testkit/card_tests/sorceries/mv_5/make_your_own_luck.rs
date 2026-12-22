//! `cards/sorceries/mv_5/make_your_own_luck.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

#[test]
fn one_card_is_plotted_and_the_others_go_to_hand() {
    let card = index::MAKE_YOUR_OWN_LUCK;
    let bears = index::GRIZZLY_BEARS;
    let mut e = kit::game_now(SEED, &[], &[], &[card, bears], &[]);
    let plotted = kit::put_on_top(&mut e, P0, bears);
    kit::float(&mut e, P0, &[(ManaColor::Green, 4), (ManaColor::Blue, 1)]);
    cast_with_floating(&mut e, P0, card);
    kit::resolve_with(&mut e, &[plotted]);
    assert_eq!(kit::zone_of(&e, plotted), Zone::Exile);
    assert_eq!(e.state().zones.list(ZoneLocation::Hand(P0)).len(), 2);
    kit::next_main(&mut e, P0);
    e.apply(P0, PlayerAction::CastSpell { card: plotted })
        .unwrap();
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, plotted), Zone::Battlefield);
}

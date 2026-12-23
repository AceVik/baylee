//! `cards/enchantments/mv_3/kellan_joins_up.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

/// The plotted card waits in exile for a later turn and is then free; a
/// legendary creature that enters grows everyone.
#[test]
fn the_exiled_card_is_plotted_and_free_on_a_later_turn() {
    let kellan = index::KELLAN_JOINS_UP;
    let bears = index::GRIZZLY_BEARS;
    let mut e = kit::game_now(SEED, &[], &[], &[kellan, bears], &[]);
    let card = in_hand(&e, P0, bears).unwrap();
    kit::float(
        &mut e,
        P0,
        &[
            (ManaColor::Green, 1),
            (ManaColor::White, 1),
            (ManaColor::Blue, 1),
        ],
    );
    cast_with_floating(&mut e, P0, kellan);
    kit::resolve_with(&mut e, &[card]);
    assert_eq!(kit::zone_of(&e, card), Zone::Exile);
    assert!(
        e.apply(P0, PlayerAction::CastSpell { card }).is_err(),
        "on a later turn"
    );
    pass_until(&mut e, |e| e.state().turn.active == P1);
    pass_until(&mut e, |e| {
        e.state().turn.active == P0 && e.state().turn.phase == Phase::FirstMain
    });
    e.apply(P0, PlayerAction::CastSpell { card }).unwrap();
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, card), Zone::Battlefield);
    assert_eq!(counters_on(&e, card, CounterKind::P1P1), 0, "not legendary");
}

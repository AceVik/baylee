//! `cards/creatures/mv_3/rikala_homarid_king.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

/// The tide comes in without asking and goes out at the fourth counter; at
/// three an Island gives one more {U}.
#[test]
fn the_tide_rises_to_three_and_the_fourth_counter_takes_it_away() {
    let rikala = index::RIKALA_HOMARID_KING;
    let mut e = kit::game_now(SEED, &[rikala, index::ISLAND], &[], &[], &[]);
    let source = kit::obj(&e, P0, rikala);
    let tide = baylee_cards_dsl::counters::TIDE;
    let at = |e: &Engine<RegistryLookup>| counters_on(e, source, tide);
    let start = at(&e);
    e.dev_state_mut(P0)
        .unwrap()
        .object_mut(source)
        .unwrap()
        .counters
        .set(tide, 2);
    let next = |e: &mut Engine<RegistryLookup>| {
        pass_until(e, |e| e.state().turn.active == P1);
        pass_until(e, |e| {
            e.state().turn.active == P0 && e.state().turn.phase == Phase::FirstMain
        });
    };
    next(&mut e);
    assert_eq!((start <= 1, at(&e)), (true, 3));
    assert_eq!(pt(&e, source), (3, 4));
    let island = kit::obj(&e, P0, index::ISLAND);
    e.apply(P0, PlayerAction::ActivateManaAbility { source: island })
        .unwrap();
    kit::settle(&mut e);
    assert_eq!(kit::pool_of(&e, P0, ManaColor::Blue), 2);
    next(&mut e);
    assert_eq!(at(&e), 0);
    assert_eq!(pt(&e, source), (0, 4));
}

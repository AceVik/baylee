//! `cards/artifacts/mv_2/the_moment.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

/// The creature stays phased out past its untap step, and comes back once
/// The Moment has sacrificed itself.
#[test]
fn the_creature_waits_out_the_moment() {
    let moment = index::THE_MOMENT;
    let bears = index::GRIZZLY_BEARS;
    let mut e = kit::game_now(SEED, &[moment, bears], &[index::HILL_GIANT], &[], &[]);
    let source = kit::obj(&e, P0, moment);
    let safe = kit::obj(&e, P0, bears);
    let giant = kit::obj(&e, P1, index::HILL_GIANT);
    let out = |e: &Engine<RegistryLookup>| !e.state().battlefield_seen().any(|id| id == safe);
    kit::float(&mut e, P0, &[(ManaColor::Blue, 2)]);
    kit::use_ability(&mut e, P0, moment, 1, &[safe], &[]);
    assert!(out(&e));
    for _ in 0..2 {
        pass_until(&mut e, |e| e.state().turn.active == P1);
        pass_until(&mut e, |e| {
            e.state().turn.active == P0 && e.state().turn.phase == Phase::FirstMain
        });
    }
    assert!(out(&e), "until The Moment leaves");
    e.dev_state_mut(P0)
        .unwrap()
        .object_mut(source)
        .unwrap()
        .counters
        .set(CounterKind::Time, 4);
    kit::float(&mut e, P0, &[(ManaColor::Blue, 3)]);
    kit::use_ability(&mut e, P0, moment, 2, &[], &[]);
    assert_eq!(kit::zone_of(&e, giant), Zone::Graveyard);
    assert_eq!(kit::zone_of(&e, source), Zone::Graveyard);
    assert!(!out(&e), "back, and never destroyed");
}

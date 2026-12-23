//! `cards/creatures/mv_5/ascendant_acolyte.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

/// It enters with the counters of your other creatures, and doubles its own
/// at your upkeep.
#[test]
fn it_counts_the_others_on_entry_and_doubles_at_upkeep() {
    let acolyte = index::ASCENDANT_ACOLYTE;
    let mut e = kit::game_now(
        SEED,
        &[index::GRIZZLY_BEARS],
        &[index::HILL_GIANT],
        &[acolyte],
        &[],
    );
    for (seat, card, n) in [(P0, index::GRIZZLY_BEARS, 2), (P1, index::HILL_GIANT, 3)] {
        let id = kit::obj(&e, seat, card);
        e.dev_state_mut(P0)
            .unwrap()
            .object_mut(id)
            .unwrap()
            .counters
            .set(CounterKind::P1P1, n);
    }
    kit::float(&mut e, P0, &[(ManaColor::Green, 5)]);
    cast_with_floating(&mut e, P0, acolyte);
    kit::settle(&mut e);
    let id = kit::obj(&e, P0, acolyte);
    assert_eq!(counters_on(&e, id, CounterKind::P1P1), 2);
    pass_until(&mut e, |e| e.state().turn.active == P1);
    pass_until(&mut e, |e| {
        e.state().turn.active == P0 && e.state().turn.phase == Phase::FirstMain
    });
    assert_eq!(counters_on(&e, id, CounterKind::P1P1), 4);
}

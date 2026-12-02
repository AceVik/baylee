//! Behavioral tests for Wake Thrasher.

#[allow(clippy::wildcard_imports)]
use super::*;

fn wake_thrasher() -> CardIndex {
    card_index("f2d1e991-e13a-43c7-85aa-d53dd14822e6")
}

#[test]
fn wake_thrasher_pumps_once_for_each_permanent_you_untap() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, island())
        .battlefield(0, &[wake_thrasher(), island(), island(), island()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let thrasher = on_battlefield(&engine, p0, wake_thrasher()).expect("thrasher on board");
    assert_eq!(pt(&engine, thrasher), (1, 1));

    // Tap all 3 Islands on Turn 1; on Turn 3 Untap step, all 3 untap -> three +1/+1 triggers.
    tap_all_mana(&mut engine, p0);
    pass_until(&mut engine, |e| {
        e.state().turn.number >= 3
            && e.state().turn.phase == Phase::FirstMain
            && e.state().turn.active == p0
            && matches!(e.pending(), Pending::Priority { .. })
            && stack_is_empty(e)
    });
    assert_eq!(pt(&engine, thrasher), (4, 4));

    // Reverts to 1/1 at end of turn.
    pass_until(&mut engine, |e| e.state().turn.number >= 4);
    assert_eq!(pt(&engine, thrasher), (1, 1));
}

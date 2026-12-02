//! Tests for `Biting Tether` (`1ea20ecb-1919-4be7-b0bb-d79d2dec98fd`).
use super::*;

fn biting_tether() -> CardIndex {
    card_index("1ea20ecb-1919-4be7-b0bb-d79d2dec98fd")
}

#[test]
fn biting_tether_takes_control_and_adds_minus_one_counters_on_upkeep() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(508, island())
        .battlefield(0, &[island(), island(), island(), island(), island()])
        .battlefield(1, &[coral_commando()])
        .hand(0, &[biting_tether()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let commando = on_battlefield(&engine, p1, coral_commando()).unwrap();
    w5_cast_aura(&mut engine, p0, biting_tether(), commando);
    assert_eq!(engine.state().object(commando).unwrap().controller, p0);

    w5_advance_to_turn_main(&mut engine, 3, p0);
    assert_eq!(counters_on(&engine, commando, CounterKind::M1M1), 1);
    assert_eq!(pt(&engine, commando), (2, 1));

    w5_advance_to_turn_main(&mut engine, 5, p0);
    assert!(on_battlefield(&engine, p0, coral_commando()).is_none());
    assert!(in_graveyard(&engine, p1, coral_commando()).is_some());
}

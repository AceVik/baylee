#[allow(clippy::wildcard_imports)]
use super::*;

fn arcbound_reclaimer() -> CardIndex {
    card_index("c6424a3e-dbc7-403f-867f-a81cccd17ab8")
}

#[test]
fn arcbound_reclaimer_puts_own_graveyard_artifact_on_top_and_modulars_two() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[forest(), forest(), forest(), forest()])
        .hand(0, &[arcbound_reclaimer(), ornithopter(), llanowar_elves()])
        .hand(1, &[ornithopter()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let p0_thopter = hand_to_graveyard(&mut engine, p0, ornithopter());
    let p0_elves = hand_to_graveyard(&mut engine, p0, llanowar_elves());
    let p1_thopter = hand_to_graveyard(&mut engine, p1, ornithopter());

    cast_from_hand(&mut engine, p0, arcbound_reclaimer());
    pass_until(&mut engine, stack_is_empty);
    let reclaimer = on_battlefield(&engine, p0, arcbound_reclaimer()).unwrap();
    assert_eq!(counters_on(&engine, reclaimer, CounterKind::P1P1), 2);

    // Remove 1 +1/+1 counter to put P0's Ornithopter on top of P0's library;
    // own non-artifact creature and opponent's graveyard artifact are excluded.
    activate(&mut engine, p0, arcbound_reclaimer(), 0);
    let options = aim_at(&mut engine, p0, p0_thopter);
    assert!(!options.contains(&p0_elves));
    assert!(!options.contains(&p1_thopter));
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(counters_on(&engine, reclaimer, CounterKind::P1P1), 1);
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Library(p0)).last(),
        Some(&p0_thopter),
        "returned artifact sits on top of controller's library"
    );
}

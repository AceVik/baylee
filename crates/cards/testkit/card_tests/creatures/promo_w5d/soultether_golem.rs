#[allow(clippy::wildcard_imports)]
use super::*;

fn soultether_golem() -> CardIndex {
    card_index("0544de10-b409-469b-ae96-b88e9452f26f")
}

#[test]
fn soultether_golem_gains_time_counter_from_creature_etb_and_vanishes() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[forest(), forest(), forest()])
        .hand(0, &[soultether_golem(), llanowar_elves()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    cast_from_hand(&mut engine, p0, soultether_golem());
    pass_until(&mut engine, stack_is_empty);
    let golem = on_battlefield(&engine, p0, soultether_golem()).expect("Soultether Golem out");
    assert_eq!(counters_on(&engine, golem, CounterKind::Time), 1);

    cast_with_floating(&mut engine, p0, llanowar_elves());
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(counters_on(&engine, golem, CounterKind::Time), 2);

    pass_until(&mut engine, |e| {
        e.state().turn.number >= 3 && e.state().turn.phase == Phase::FirstMain && stack_is_empty(e)
    });
    assert!(on_battlefield(&engine, p0, soultether_golem()).is_some());
    assert_eq!(counters_on(&engine, golem, CounterKind::Time), 1);

    pass_until(&mut engine, |e| {
        e.state().turn.number >= 5 && e.state().turn.phase == Phase::FirstMain && stack_is_empty(e)
    });
    assert!(in_graveyard(&engine, p0, soultether_golem()).is_some());
}

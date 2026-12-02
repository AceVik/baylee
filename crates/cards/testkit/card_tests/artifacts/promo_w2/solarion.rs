#[allow(clippy::wildcard_imports)]
use super::*;

fn solarion() -> CardIndex {
    card_index("4022e540-8fa0-4eee-bcf1-df5046289f2b")
}

#[test]
fn solarion_sunbursts_and_doubles_p1p1_counters() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(
            0,
            &[
                plains(),
                island(),
                mountain(),
                mountain(),
                mountain(),
                mountain(),
                mountain(),
            ],
        )
        .hand(0, &[solarion()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    cast_from_hand(&mut engine, p0, solarion());
    pass_until(&mut engine, stack_is_empty);

    let sol = on_battlefield(&engine, p0, solarion()).unwrap();
    assert_eq!(counters_on(&engine, sol, CounterKind::P1P1), 3);
    assert_eq!(pt(&engine, sol), (3, 3));

    assert!(walk_to_own_main(&mut engine, p0));
    activate(&mut engine, p0, solarion(), 0);
    pass_until(&mut engine, stack_is_empty);
    assert!(is_tapped(&engine, sol));
    assert_eq!(counters_on(&engine, sol, CounterKind::P1P1), 6);
    assert_eq!(pt(&engine, sol), (6, 6));

    assert!(walk_to_own_main(&mut engine, p0));
    activate(&mut engine, p0, solarion(), 0);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(counters_on(&engine, sol, CounterKind::P1P1), 12);
    assert_eq!(pt(&engine, sol), (12, 12));
}

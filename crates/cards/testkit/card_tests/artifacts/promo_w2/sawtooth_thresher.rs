#[allow(clippy::wildcard_imports)]
use super::*;

fn sawtooth_thresher() -> CardIndex {
    card_index("3a8f382e-0bc6-4e79-87e2-9f99d907d234")
}

#[test]
fn sawtooth_thresher_sunbursts_and_removes_two_counters_for_plus_four_until_eot() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(
            0,
            &[
                plains(),
                island(),
                swamp(),
                mountain(),
                mountain(),
                mountain(),
            ],
        )
        .hand(0, &[sawtooth_thresher()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    cast_from_hand(&mut engine, p0, sawtooth_thresher());
    pass_until(&mut engine, stack_is_empty);

    let thresher = on_battlefield(&engine, p0, sawtooth_thresher()).unwrap();
    assert_eq!(counters_on(&engine, thresher, CounterKind::P1P1), 4);
    assert_eq!(pt(&engine, thresher), (5, 5));

    // Remove two +1/+1 counters -> drops to 3/3 base plus +4/+4 until EOT = 7/7.
    activate(&mut engine, p0, sawtooth_thresher(), 0);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(counters_on(&engine, thresher, CounterKind::P1P1), 2);
    assert_eq!(pt(&engine, thresher), (7, 7));

    // After EOT, +4/+4 expires, leaving 3/3 (1/1 base + 2 remaining counters).
    assert!(walk_to_own_main(&mut engine, PlayerId::new(1)));
    assert_eq!(pt(&engine, thresher), (3, 3));
}

#[test]
fn sawtooth_thresher_with_one_color_cannot_pay_two_counter_cost() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[forest(); 6])
        .hand(0, &[sawtooth_thresher()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    cast_from_hand(&mut engine, p0, sawtooth_thresher());
    pass_until(&mut engine, stack_is_empty);

    let thresher = on_battlefield(&engine, p0, sawtooth_thresher()).unwrap();
    assert_eq!(counters_on(&engine, thresher, CounterKind::P1P1), 1);
    assert!(!ability_offered(&engine, thresher, 0));
}

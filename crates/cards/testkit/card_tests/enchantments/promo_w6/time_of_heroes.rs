//! Tests for `Time of Heroes` (`fcfb96d7-9b3b-4f60-8714-eebe4d9c002b`).
use super::*;

fn time_of_heroes() -> CardIndex {
    card_index("fcfb96d7-9b3b-4f60-8714-eebe4d9c002b")
}

#[test]
fn time_of_heroes_pumps_your_creatures_with_level_counters() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(648, plains())
        .battlefield(0, &[time_of_heroes(), hexdrinker(), plains()])
        .battlefield(1, &[hexdrinker(), plains()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let my_snake = on_battlefield(&engine, p0, hexdrinker()).unwrap();
    let opp_snake = on_battlefield(&engine, p1, hexdrinker()).unwrap();
    assert_eq!(pt(&engine, my_snake), (2, 1));

    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, hexdrinker(), 0);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(counters_on(&engine, my_snake, CounterKind::Level), 1);
    assert_eq!(pt(&engine, my_snake), (4, 3));

    reach_their_main_phase(&mut engine, p1);
    tap_all_mana(&mut engine, p1);
    activate(&mut engine, p1, hexdrinker(), 0);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(pt(&engine, opp_snake), (2, 1));
}

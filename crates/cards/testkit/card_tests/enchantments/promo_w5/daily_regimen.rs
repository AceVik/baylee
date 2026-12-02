//! Tests for `Daily Regimen` (`3a869ec0-c3ea-49a8-8586-d7e54e62a734`).
use super::*;

fn daily_regimen() -> CardIndex {
    card_index("3a869ec0-c3ea-49a8-8586-d7e54e62a734")
}

#[test]
fn daily_regimen_adds_plus_one_counters_to_enchanted_creature() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(516, plains())
        .battlefield(
            0,
            &[
                plains(),
                plains(),
                plains(),
                plains(),
                plains(),
                grizzly_bears(),
            ],
        )
        .hand(0, &[daily_regimen()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bears = on_battlefield(&engine, p0, grizzly_bears()).unwrap();
    w5_cast_aura(&mut engine, p0, daily_regimen(), bears);

    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, daily_regimen(), 1);
    pass_until(&mut engine, stack_is_empty);
    activate(&mut engine, p0, daily_regimen(), 1);
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(counters_on(&engine, bears, CounterKind::P1P1), 2);
    assert_eq!(pt(&engine, bears), (4, 4));
}

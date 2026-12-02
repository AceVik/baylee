//! Tests for `Cradle of Vitality` (`956250da-532a-4457-8696-73915be56943`).
use super::*;

fn cradle_of_vitality() -> CardIndex {
    card_index("956250da-532a-4457-8696-73915be56943")
}

#[test]
fn cradle_of_vitality_adds_counters_equal_to_life_gained_when_paid() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(512, plains())
        .battlefield(
            0,
            &[
                cradle_of_vitality(),
                plains(),
                plains(),
                plains(),
                plains(),
                grizzly_bears(),
            ],
        )
        .hand(0, &[soothing_balm()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bears = on_battlefield(&engine, p0, grizzly_bears()).unwrap();
    tap_all_mana(&mut engine, p0);
    cast_with_floating(&mut engine, p0, soothing_balm());
    w5_aim_player(&mut engine, p0, p0);

    aim_at(&mut engine, p0, bears);
    w5_answer_may(&mut engine, p0, true);
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(life_of(&engine, p0), 25);
    assert_eq!(counters_on(&engine, bears, CounterKind::P1P1), 5);
    assert_eq!(pt(&engine, bears), (7, 7));
}

#[test]
fn cradle_of_vitality_can_decline_payment() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(513, plains())
        .battlefield(
            0,
            &[cradle_of_vitality(), plains(), plains(), grizzly_bears()],
        )
        .hand(0, &[soothing_balm()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bears = on_battlefield(&engine, p0, grizzly_bears()).unwrap();
    cast_from_hand(&mut engine, p0, soothing_balm());
    w5_aim_player(&mut engine, p0, p0);

    aim_at(&mut engine, p0, bears);
    w5_answer_may(&mut engine, p0, false);
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(life_of(&engine, p0), 25);
    assert_eq!(counters_on(&engine, bears, CounterKind::P1P1), 0);
}

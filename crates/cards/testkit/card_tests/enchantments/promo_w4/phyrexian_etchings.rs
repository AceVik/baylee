//! Behavioral test for `cards/enchantments/mv_3/phyrexian_etchings.rs`.

#[allow(clippy::wildcard_imports)]
use super::*;

fn phyrexian_etchings() -> CardIndex {
    card_index("cf938a60-23ec-4834-a3cf-391a7b04747e")
}

#[test]
fn phyrexian_etchings_draws_per_age_at_end_step_and_drains_twice_age_when_sacrificed() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, swamp())
        .battlefield(0, &[phyrexian_etchings(), swamp(), swamp(), swamp()])
        .hand(0, &[])
        .start();
    keep_mulligans(&mut engine);
    let etchings = on_battlefield(&engine, p0, phyrexian_etchings()).unwrap();

    // 1st CU (Turn 1 upkeep): add 1st age counter, pay {B}; Turn 1 end step draws 1 (no draw step on T1).
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::YesNo { .. })
    });
    answer_may_pay(&mut engine, p0, true);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(age_counters(&engine, etchings), 1);
    next_turn_main(&mut engine, p1);
    assert_eq!(
        hand_count(&engine, p0),
        1,
        "1 from 1 age counter at T1 end step"
    );

    // 2nd CU (Turn 3 upkeep): add 2nd age counter, pay {B}{B}; Turn 3 draw + end step draws 2 more.
    pass_until(&mut engine, |e| {
        e.state().turn.number >= 3 && matches!(e.pending(), Pending::YesNo { .. })
    });
    answer_may_pay(&mut engine, p0, true);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(age_counters(&engine, etchings), 2);
    next_turn_main(&mut engine, p1);
    assert_eq!(
        hand_count(&engine, p0),
        4,
        "prev 1 + 1 draw step + 2 from 2 age counters"
    );

    // 3rd CU (Turn 5 upkeep): adds 3rd age counter, declines {B}{B}{B} -> sacrificed, loses 6 life.
    pass_until(&mut engine, |e| {
        e.state().turn.number >= 5 && matches!(e.pending(), Pending::YesNo { .. })
    });
    answer_may_pay(&mut engine, p0, false);
    pass_until(&mut engine, stack_is_empty);
    assert!(in_graveyard(&engine, p0, phyrexian_etchings()).is_some());
    assert_eq!(
        life_of(&engine, p0),
        14,
        "lost 2 * 3 = 6 life using LKI age counters"
    );
}

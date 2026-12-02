#[allow(clippy::wildcard_imports)]
use super::*;

fn suntouched_myr() -> CardIndex {
    card_index("75d4f61a-8276-43ad-99e6-0d756a597e4b")
}

#[test]
fn suntouched_myr_sunbursts_one_counter_per_color_spent() {
    let p0 = PlayerId::new(0);
    let mut three_color = Duel::new(SEED, forest())
        .battlefield(0, &[plains(), island(), mountain()])
        .hand(0, &[suntouched_myr()])
        .start();
    keep_mulligans(&mut three_color);
    reach_main_phase(&mut three_color, p0);

    cast_from_hand(&mut three_color, p0, suntouched_myr());
    pass_until(&mut three_color, stack_is_empty);

    let myr = on_battlefield(&three_color, p0, suntouched_myr()).unwrap();
    assert_eq!(counters_on(&three_color, myr, CounterKind::P1P1), 3);
    assert_eq!(pt(&three_color, myr), (3, 3));
    let ty = types(&three_color, myr);
    assert!(ty.contains(TypeSet::ARTIFACT));
    assert!(ty.contains(TypeSet::CREATURE));

    let mut mono_color = Duel::new(SEED, forest())
        .battlefield(0, &[forest(), forest(), forest()])
        .hand(0, &[suntouched_myr()])
        .start();
    keep_mulligans(&mut mono_color);
    reach_main_phase(&mut mono_color, p0);

    cast_from_hand(&mut mono_color, p0, suntouched_myr());
    pass_until(&mut mono_color, stack_is_empty);

    let mono_myr = on_battlefield(&mono_color, p0, suntouched_myr()).unwrap();
    assert_eq!(counters_on(&mono_color, mono_myr, CounterKind::P1P1), 1);
    assert_eq!(pt(&mono_color, mono_myr), (1, 1));
}

#[test]
fn suntouched_myr_with_zero_colors_dies_immediately_as_0_0() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[basalt_monolith()])
        .hand(0, &[suntouched_myr()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let monolith = on_battlefield(&engine, p0, basalt_monolith()).unwrap();
    engine
        .apply(p0, PlayerAction::ActivateManaAbility { source: monolith })
        .unwrap();
    cast_with_floating(&mut engine, p0, suntouched_myr());
    pass_until(&mut engine, stack_is_empty);

    assert!(on_battlefield(&engine, p0, suntouched_myr()).is_none());
    assert!(in_graveyard(&engine, p0, suntouched_myr()).is_some());
}

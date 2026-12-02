//! crates/cards/sets/2018/src/prix/angrath_the_flame_chained.rs, played.
#[allow(clippy::wildcard_imports)]
use super::*;

fn card() -> CardIndex {
    card_index("092ceffb-1ee4-452c-b15e-5b79267d42a6")
}

#[test]
fn angrath_the_flame_chained_plus_and_ultimate() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest()).battlefield(0, &[card()]).start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let opp_before = engine.state().zones.list(ZoneLocation::Hand(p1)).len();
    activate(&mut engine, p0, card(), 0);
    settle_with_answers(&mut engine);
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(p1)).len(),
        opp_before - 1
    );
    assert_eq!(engine.state().players[1].life, 18);

    cross_into_the_next_own_main(&mut engine, p0);
    seed_graveyard(&mut engine, p1, 3);
    let gy_count = i32::try_from(
        engine
            .state()
            .zones
            .list(ZoneLocation::Graveyard(p1))
            .len(),
    )
    .unwrap();
    let life_before = engine.state().players[1].life;
    let angrath = on_battlefield(&engine, p0, card()).expect("Angrath");
    add_loyalty(&mut engine, p0, angrath, 4);
    activate(&mut engine, p0, card(), 2);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(engine.state().players[1].life, life_before - gy_count);
}

#[test]
fn angrath_the_flame_chained_threatens_and_sacrifices_mv_at_most_3() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[card()])
        .battlefield(1, &[llanowar_elves(), serra_angel()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let elf = on_battlefield(&engine, p1, llanowar_elves()).expect("opp elf");
    engine.dev_state_mut(p0).unwrap().set_tapped(elf, true);
    activate(&mut engine, p0, card(), 1);
    target_objects(&mut engine, p0, &[elf]);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(engine.state().object(elf).unwrap().controller, p0);
    assert!(!is_tapped(&engine, elf));
    assert!(keywords(&engine, elf).contains(KeywordSet::HASTE));

    cross_into_the_next_own_main(&mut engine, p0);
    assert_eq!(
        engine.state().object(elf).unwrap().zone,
        Zone::Graveyard
    );

    let angrath = on_battlefield(&engine, p0, card()).expect("Angrath");
    add_loyalty(&mut engine, p0, angrath, 3);
    let angel = on_battlefield(&engine, p1, serra_angel()).expect("opp angel");
    activate(&mut engine, p0, card(), 1);
    target_objects(&mut engine, p0, &[angel]);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(engine.state().object(angel).unwrap().controller, p0);

    cross_into_the_next_own_main(&mut engine, p0);
    assert_eq!(engine.state().object(angel).unwrap().zone, Zone::Battlefield);
    assert_eq!(engine.state().object(angel).unwrap().controller, p1);
}

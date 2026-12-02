//! Behavioral test for `cards/enchantments/mv_4/leyline_of_lightning.rs`.

#[allow(clippy::wildcard_imports)]
use super::*;

fn leyline_of_lightning() -> CardIndex {
    card_index("bb87ec08-bb1b-43d8-8809-92904cbba685")
}

#[test]
fn leyline_of_lightning_damages_planeswalker_when_paid_and_skips_when_declined() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, mountain())
        .hand(0, &[leyline_of_lightning(), shock(), shock()])
        .battlefield(0, &[mountain(), mountain(), mountain()])
        .battlefield(1, &[jace_the_mind_sculptor()])
        .start();
    settle_leyline_start(&mut engine, p0, true);
    reach_main_phase(&mut engine, p0);

    let jace = on_battlefield(&engine, p1, jace_the_mind_sculptor()).unwrap();
    // Cast 1st Shock targeting P1 -> Leyline triggers, offers P0/P1/Jace -> hit Jace for {1}.
    cast_from_hand(&mut engine, p0, shock());
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p1],
            },
        )
        .unwrap();
    let Pending::ChooseTargets {
        options,
        player_options,
        ..
    } = engine.pending().clone()
    else {
        panic!("expected Leyline target prompt");
    };
    assert!(player_options.contains(&p1) && options.contains(&jace));
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![jace],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::YesNo { .. })
    });
    answer_may_pay(&mut engine, p0, true);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(counters_on(&engine, jace, CounterKind::Loyalty), 2);
    assert_eq!(life_of(&engine, p1), 18);

    // Cast 2nd Shock targeting P1; aim Leyline at P1 and decline {1} -> P1 takes only Shock (2).
    cast_from_hand(&mut engine, p0, shock());
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p1],
            },
        )
        .unwrap();
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p1],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::YesNo { .. })
    });
    answer_may_pay(&mut engine, p0, false);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(life_of(&engine, p1), 16);
}

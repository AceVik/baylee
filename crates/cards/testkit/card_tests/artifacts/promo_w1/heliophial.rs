#[allow(clippy::wildcard_imports)]
use super::*;

fn heliophial() -> CardIndex {
    card_index("6c3be36d-2461-4e38-9ab4-4394cd4996e7")
}

#[test]
fn heliophial_sunbursts_five_colors_and_sacrifices_for_five_damage() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[plains(), island(), swamp(), mountain(), forest()])
        .hand(0, &[heliophial()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    cast_from_hand(&mut engine, p0, heliophial());
    pass_until(&mut engine, stack_is_empty);

    let phial = on_battlefield(&engine, p0, heliophial()).unwrap();
    assert_eq!(counters_on(&engine, phial, CounterKind::Charge), 5);

    assert!(walk_to_own_main(&mut engine, p0));
    for card in [plains(), island()] {
        let land = on_battlefield(&engine, p0, card).unwrap();
        engine
            .apply(p0, PlayerAction::ActivateManaAbility { source: land })
            .unwrap();
    }
    activate(&mut engine, p0, heliophial(), 0);
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p1],
            },
        )
        .unwrap();
    assert!(in_graveyard(&engine, p0, heliophial()).is_some());
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(legends_kit::life(&engine, p1), 15);
}

#[test]
fn heliophial_can_target_creatures_with_lki_counter_damage() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[plains(), island(), island(), island(), island()])
        .hand(0, &[heliophial()])
        .battlefield(1, &[gray_ogre()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    cast_from_hand(&mut engine, p0, heliophial());
    pass_until(&mut engine, stack_is_empty);
    let phial = on_battlefield(&engine, p0, heliophial()).unwrap();
    assert_eq!(counters_on(&engine, phial, CounterKind::Charge), 2);

    assert!(walk_to_own_main(&mut engine, p0));
    let ogre = on_battlefield(&engine, p1, gray_ogre()).unwrap();
    for card in [plains(), island()] {
        let land = on_battlefield(&engine, p0, card).unwrap();
        engine
            .apply(p0, PlayerAction::ActivateManaAbility { source: land })
            .unwrap();
    }
    activate(&mut engine, p0, heliophial(), 0);
    let _ = aim_at(&mut engine, p0, ogre);
    pass_until(&mut engine, stack_is_empty);

    assert!(in_graveyard(&engine, p1, gray_ogre()).is_some());
}

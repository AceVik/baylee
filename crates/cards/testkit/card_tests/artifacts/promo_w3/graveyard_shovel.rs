#[allow(clippy::wildcard_imports)]
use super::*;

fn graveyard_shovel() -> CardIndex {
    card_index("868b5315-da38-4918-b8e4-70762811605b")
}

#[test]
fn graveyard_shovel_exiles_chosen_graveyard_card_and_gains_life_only_for_creature() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[graveyard_shovel(), forest(), forest()])
        .hand(1, &[gray_ogre(), forest()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let p1_ogre = hand_to_graveyard(&mut engine, p1, gray_ogre());
    let p1_forest = hand_to_graveyard(&mut engine, p1, forest());

    // Activation 1: P1 exiles creature card Gray Ogre -> P0 gains 2 life.
    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, graveyard_shovel(), 0);
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p1],
            },
        )
        .unwrap();
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseCards { player, .. } if *player == p1),
    );
    engine
        .apply(
            p1,
            PlayerAction::ChooseObjects {
                objects: vec![p1_ogre],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(
        engine
            .state()
            .zones
            .list(ZoneLocation::Exile(p1))
            .contains(&p1_ogre)
    );
    assert_eq!(legends_kit::life(&engine, p0), 22);

    // Next turn Activation 2: P1 exiles noncreature Forest -> P0 gains 0 additional life.
    next_own_main(&mut engine, p0);
    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, graveyard_shovel(), 0);
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p1],
            },
        )
        .unwrap();
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseCards { player, .. } if *player == p1),
    );
    engine
        .apply(
            p1,
            PlayerAction::ChooseObjects {
                objects: vec![p1_forest],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(
        engine
            .state()
            .zones
            .list(ZoneLocation::Exile(p1))
            .contains(&p1_forest)
    );
    assert_eq!(legends_kit::life(&engine, p0), 22);
}

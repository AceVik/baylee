//! Wand of Vertebrae behavioral tests.

#[allow(clippy::wildcard_imports)]
use super::*;

fn wand_of_vertebrae() -> CardIndex {
    card_index("dbf7d799-98c9-4dc6-a58c-258bd9c19425")
}

#[test]
fn wand_of_vertebrae_mills_1_and_shuffles_up_to_5_graveyard_cards_into_library() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, island())
        .battlefield(0, &[wand_of_vertebrae(), island(), island()])
        .hand(0, &[ornithopter(), mountain()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let lib_before = library_size(&engine, p0);
    activate(&mut engine, p0, wand_of_vertebrae(), 0);
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(library_size(&engine, p0), lib_before - 1);
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Graveyard(p0)).len(),
        1
    );

    let gy_thopter = hand_to_graveyard(&mut engine, p0, ornithopter());
    let gy_mountain = hand_to_graveyard(&mut engine, p0, mountain());
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Graveyard(p0)).len(),
        3
    );

    // Next own turn: {2}, {T}, Exile this: Shuffle up to 5 target cards from graveyard into library.
    assert!(walk_to_own_main(&mut engine, p0));
    let lib_before_shuffle = library_size(&engine, p0);
    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, wand_of_vertebrae(), 1);
    let Pending::ChooseTargets { min, max, .. } = engine.pending().clone() else {
        panic!("expected ChooseTargets, got {:?}", engine.pending());
    };
    assert_eq!((min, max), (0, 5));

    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![gy_thopter, gy_mountain],
                players: Vec::new(),
            },
        )
        .expect("choose 2 of 3 graveyard cards");
    assert!(on_battlefield(&engine, p0, wand_of_vertebrae()).is_none());
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(
        engine.state().zones.list(ZoneLocation::Library(p0)).len(),
        lib_before_shuffle + 2
    );
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Graveyard(p0)).len(),
        1
    );
}

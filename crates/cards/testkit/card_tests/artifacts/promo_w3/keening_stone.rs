#[allow(clippy::wildcard_imports)]
use super::*;

fn keening_stone() -> CardIndex {
    card_index("d0f06250-25a5-4003-8f3a-6d85ef32ea10")
}

#[test]
fn keening_stone_mills_equal_to_target_players_graveyard_count() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(
            0,
            &[
                keening_stone(),
                forest(),
                forest(),
                forest(),
                forest(),
                forest(),
            ],
        )
        .hand(1, &[plains(), island(), swamp()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let _ = hand_to_graveyard(&mut engine, p1, plains());
    let _ = hand_to_graveyard(&mut engine, p1, island());
    let _ = hand_to_graveyard(&mut engine, p1, swamp());
    let lib_before = library_size(&engine, p1);

    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, keening_stone(), 0);
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p1],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(library_size(&engine, p1), lib_before - 3);
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Graveyard(p1)).len(),
        6
    );
}

#[allow(clippy::wildcard_imports)]
use super::*;

fn legacy_weapon() -> CardIndex {
    card_index("aa1a248d-2f76-4f15-b065-08f299af07b9")
}

#[test]
fn legacy_weapon_exiles_target_permanent_with_wubrg() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(
            0,
            &[
                legacy_weapon(),
                plains(),
                island(),
                swamp(),
                mountain(),
                forest(),
            ],
        )
        .battlefield(1, &[darksteel_gargoyle()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let gargoyle = on_battlefield(&engine, p1, darksteel_gargoyle()).unwrap();
    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, legacy_weapon(), 0);
    let _ = aim_at(&mut engine, p0, gargoyle);
    pass_until(&mut engine, stack_is_empty);

    assert!(
        engine
            .state()
            .zones
            .list(ZoneLocation::Exile(p1))
            .contains(&gargoyle),
        "indestructible permanent is exiled by Legacy Weapon"
    );
}

#[test]
fn legacy_weapon_shuffles_into_library_instead_of_graveyard_on_destroy_and_discard() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let skull_fracture = card_index("3384606b-7724-4584-89fa-fbe006d5de1f");

    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[legacy_weapon(), plains(), forest()])
        .hand(0, &[disenchant(), legacy_weapon()])
        .battlefield(1, &[swamp()])
        .hand(1, &[skull_fracture])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bf_lw = on_battlefield(&engine, p0, legacy_weapon()).unwrap();
    let lib_before = library_size(&engine, p0);

    // Destroying Legacy Weapon on battlefield reveals and shuffles it into library instead.
    cast_from_hand(&mut engine, p0, disenchant());
    let _ = aim_at(&mut engine, p0, bf_lw);
    pass_until(&mut engine, stack_is_empty);

    assert!(in_graveyard(&engine, p0, legacy_weapon()).is_none());
    assert!(
        engine
            .state()
            .zones
            .list(ZoneLocation::Library(p0))
            .contains(&bf_lw)
    );
    assert_eq!(library_size(&engine, p0), lib_before + 1);

    // Discarding a Legacy Weapon from hand also replaces graveyard with shuffle into library.
    reach_their_main_phase(&mut engine, p1);
    let hand_lw = in_hand(&engine, p0, legacy_weapon()).unwrap();
    let lib_before_discard = library_size(&engine, p0);
    cast_from_hand(&mut engine, p1, skull_fracture);
    engine.apply(p1, PlayerAction::ChoosePlayer(p0)).unwrap();
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseCards { player, .. } if *player == p0),
    );
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![hand_lw],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(in_graveyard(&engine, p0, legacy_weapon()).is_none());
    assert!(
        engine
            .state()
            .zones
            .list(ZoneLocation::Library(p0))
            .contains(&hand_lw)
    );
    assert_eq!(library_size(&engine, p0), lib_before_discard + 1);
}

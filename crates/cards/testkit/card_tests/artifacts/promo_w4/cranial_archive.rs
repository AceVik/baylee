//! `cards/artifacts/.../cranial_archive.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn cranial_archive() -> CardIndex {
    card_index("260f95c5-4058-4627-981f-98b9eafc2265")
}

/// `{2}`, Exile Cranial Archive: target player shuffles their graveyard into
/// their library, and you draw a card (works targeting either player).
#[test]
fn cranial_archive_shuffles_target_graveyard_and_draws_one() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[cranial_archive(), plains(), plains()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    seed_graveyard(&mut engine, p1, 3);
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Graveyard(p1)).len(),
        3
    );
    let p0_hand_before = engine.state().zones.list(ZoneLocation::Hand(p0)).len();
    let p1_lib_before = library_size(&engine, p1);
    let archive = on_battlefield(&engine, p0, cranial_archive()).expect("Archive on board");

    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, cranial_archive(), 0);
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

    assert_eq!(engine.state().object(archive).unwrap().zone, Zone::Exile);
    assert!(
        engine
            .state()
            .zones
            .list(ZoneLocation::Graveyard(p1))
            .is_empty()
    );
    assert_eq!(library_size(&engine, p1), p1_lib_before + 3);
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(p0)).len(),
        p0_hand_before + 1
    );
}

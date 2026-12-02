#[allow(clippy::wildcard_imports)]
use super::*;

fn darksteel_colossus() -> CardIndex {
    card_index("1b09d0cf-403c-4a15-aeee-602a1bdaf0c1")
}

#[test]
fn darksteel_colossus_survives_destruction_tramples_and_shuffles_instead_of_graveyard() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let skull_fracture = card_index("3384606b-7724-4584-89fa-fbe006d5de1f");
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[darksteel_colossus(), plains(), forest()])
        .hand(0, &[disenchant(), darksteel_colossus()])
        .battlefield(1, &[earth_elemental(), swamp()])
        .hand(1, &[skull_fracture])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let colossus = on_battlefield(&engine, p0, darksteel_colossus()).unwrap();
    let elemental = on_battlefield(&engine, p1, earth_elemental()).unwrap();
    let kw = keywords(&engine, colossus);
    assert!(kw.contains(KeywordSet::TRAMPLE) && kw.contains(KeywordSet::INDESTRUCTIBLE));

    // Indestructible survives Disenchant on the battlefield.
    cast_from_hand(&mut engine, p0, disenchant());
    let _ = aim_at(&mut engine, p0, colossus);
    pass_until(&mut engine, stack_is_empty);
    assert!(on_battlefield(&engine, p0, darksteel_colossus()).is_some());

    // 11/11 Trample survives blocking 4/5 Earth Elemental and tramples for 6.
    let _ = attack_and_collect_blocks(&mut engine, colossus, p1);
    legends_kit::block(&mut engine, &[(elemental, colossus)]);
    legends_kit::through_combat(&mut engine);
    assert!(in_graveyard(&engine, p1, earth_elemental()).is_some());
    assert!(on_battlefield(&engine, p0, darksteel_colossus()).is_some());
    assert_eq!(legends_kit::life(&engine, p1), 14);

    // Discarding another Colossus from hand reveals and shuffles it into owner's library instead.
    reach_their_main_phase(&mut engine, p1);
    let hand_colossus = in_hand(&engine, p0, darksteel_colossus()).unwrap();
    let lib_before = library_size(&engine, p0);
    cast_from_hand(&mut engine, p1, skull_fracture);
    match engine.pending() {
        Pending::ChoosePlayer { .. } => {
            engine.apply(p1, PlayerAction::ChoosePlayer(p0)).unwrap();
        }
        Pending::ChooseTargets { .. } => {
            engine
                .apply(
                    p1,
                    PlayerAction::ChooseTargets {
                        objects: vec![],
                        players: vec![p0],
                    },
                )
                .unwrap();
        }
        other => panic!("expected player target prompt, got {other:?}"),
    }
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseCards { player, .. } if *player == p0),
    );
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![hand_colossus],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(in_graveyard(&engine, p0, darksteel_colossus()).is_none());
    assert!(
        engine
            .state()
            .zones
            .list(ZoneLocation::Library(p0))
            .contains(&hand_colossus)
    );
    assert_eq!(library_size(&engine, p0), lib_before + 1);
}

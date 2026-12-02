#[allow(clippy::wildcard_imports)]
use super::*;

fn muse_vessel() -> CardIndex {
    card_index("f7dcb605-c48e-4e21-86e2-0d0bd4bd2ec7")
}

#[test]
fn muse_vessel_exiles_hand_card_at_sorcery_speed_and_allows_playing_it_this_turn() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(
            0,
            &[
                muse_vessel(),
                mountain(),
                mountain(),
                mountain(),
                mountain(),
                mountain(),
                mountain(),
            ],
        )
        .hand(1, &[gray_ogre()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let vessel = on_battlefield(&engine, p0, muse_vessel()).unwrap();
    let p1_ogre = in_hand(&engine, p1, gray_ogre()).unwrap();
    let mountains = all_on_battlefield(&engine, p0, mountain());

    // Activate {3}, {T}: P1 exiles Gray Ogre linked to Muse Vessel.
    for m in &mountains[..3] {
        engine
            .apply(p0, PlayerAction::ActivateManaAbility { source: *m })
            .unwrap();
    }
    activate(&mut engine, p0, muse_vessel(), 0);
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

    // Sorcery-speed restriction: ability 0 cannot be activated during P1's main phase.
    reach_their_main_phase(&mut engine, p1);
    assert!(!priority_offer(&engine).abilities.contains(&(vessel, 0)));

    // Back on P0's turn: activate {1} choosing exiled Ogre, then cast it paying {2}{R}.
    reach_their_main_phase(&mut engine, p0);
    let mountains = all_on_battlefield(&engine, p0, mountain());
    engine
        .apply(
            p0,
            PlayerAction::ActivateManaAbility {
                source: mountains[0],
            },
        )
        .unwrap();
    activate(&mut engine, p0, muse_vessel(), 1);
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseCards { player, .. } if *player == p0),
    );
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![p1_ogre],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    for m in &mountains[1..4] {
        engine
            .apply(p0, PlayerAction::ActivateManaAbility { source: *m })
            .unwrap();
    }
    assert!(priority_offer(&engine).castable.contains(&p1_ogre));
    engine
        .apply(p0, PlayerAction::CastSpell { card: p1_ogre })
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(on_battlefield(&engine, p0, gray_ogre()), Some(p1_ogre));
}

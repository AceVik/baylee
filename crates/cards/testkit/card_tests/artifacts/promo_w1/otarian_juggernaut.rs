#[allow(clippy::wildcard_imports)]
use super::*;

fn otarian_juggernaut() -> CardIndex {
    card_index("c19f79bb-a608-4455-98ef-aac129cea8c5")
}

fn steel_wall() -> CardIndex {
    card_index("5ccb57e1-ca94-4b5a-8e5f-b8b5e692cfb9")
}

#[test]
fn otarian_juggernaut_threshold_grants_power_and_must_attack_while_evading_walls() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[otarian_juggernaut()])
        .hand(0, &[forest()])
        .battlefield(1, &[steel_wall(), llanowar_elves()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    seed_graveyard(&mut engine, p0, 6);
    let jugg = on_battlefield(&engine, p0, otarian_juggernaut()).unwrap();
    let wall = on_battlefield(&engine, p1, steel_wall()).unwrap();
    let elves = on_battlefield(&engine, p1, llanowar_elves()).unwrap();

    // At 6 cards in graveyard: 2/3, and NOT forced to attack.
    assert_eq!(pt(&engine, jugg), (2, 3));
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == p0)
    });
    engine
        .apply(
            p0,
            PlayerAction::DeclareAttackers {
                attackers: vec![],
            },
        )
        .expect("under threshold, passing combat with zero attackers is legal");

    // Put a 7th card into P0's graveyard -> Threshold active: 5/3 and attacks if able.
    assert!(walk_to_own_main(&mut engine, p0));
    let _ = hand_to_graveyard(&mut engine, p0, forest());
    assert_eq!(pt(&engine, jugg), (5, 3));

    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == p0)
    });
    assert!(
        engine
            .apply(
                p0,
                PlayerAction::DeclareAttackers {
                    attackers: vec![],
                }
            )
            .is_err(),
        "Threshold forces Otarian Juggernaut to attack if able"
    );

    engine
        .apply(
            p0,
            PlayerAction::DeclareAttackers {
                attackers: vec![jugg],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
    });
    let Pending::ChooseBlockers { options, .. } = engine.pending().clone() else {
        unreachable!();
    };
    assert!(
        !legends_kit::may_block(&options, wall, jugg),
        "Otarian Juggernaut can't be blocked by Walls"
    );
    assert!(legends_kit::may_block(&options, elves, jugg));
    legends_kit::block(&mut engine, &[]);
    legends_kit::through_combat(&mut engine);
    assert_eq!(legends_kit::life(&engine, p1), 15);
}

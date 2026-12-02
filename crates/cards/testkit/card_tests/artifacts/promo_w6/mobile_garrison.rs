//! Mobile Garrison behavioral tests.

#[allow(clippy::wildcard_imports)]
use super::*;

fn mobile_garrison() -> CardIndex {
    card_index("14ef5aa4-5f61-4fbd-9a8d-35920c40ec25")
}

fn venerable_knight() -> CardIndex {
    card_index("ef027846-be81-4959-a6b5-56bd01b1e68a")
}

#[test]
fn mobile_garrison_crews_2_and_untaps_another_artifact_or_creature_on_attack() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[mobile_garrison(), venerable_knight()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let garrison = on_battlefield(&engine, p0, mobile_garrison()).expect("Garrison on board");
    let knight = on_battlefield(&engine, p0, venerable_knight()).expect("Knight on board");

    activate(&mut engine, p0, mobile_garrison(), 0);
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![knight],
            },
        )
        .expect("crew Mobile Garrison");
    pass_until(&mut engine, stack_is_empty);
    assert!(is_tapped(&engine, knight));
    assert_eq!(pt(&engine, garrison), (3, 4));

    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == p0),
    );
    engine
        .apply(
            p0,
            PlayerAction::DeclareAttackers {
                attackers: vec![(garrison, Defender::Player(p1))],
            },
        )
        .expect("attack with Mobile Garrison");

    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!(
            "expected ChooseTargets for attack trigger, got {:?}",
            engine.pending()
        );
    };
    assert!(options.contains(&knight));
    assert!(
        !options.contains(&garrison),
        "cannot untap itself (another)"
    );

    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![knight],
                players: Vec::new(),
            },
        )
        .expect("untap Knight");
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseBlockers { player, .. } if *player == p1),
    );
    assert!(
        !is_tapped(&engine, knight),
        "Knight was untapped before blockers"
    );

    engine
        .apply(p1, PlayerAction::DeclareBlockers { blockers: vec![] })
        .expect("no blockers");
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(engine.state().players[1].life, 17);
}

//! `cards/artifacts/.../skysovereign_consul_flagship.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn skysovereign_consul_flagship() -> CardIndex {
    card_index("50b14338-9318-4327-a1dd-c0ef38903cc4")
}

fn chandra_the_firebrand() -> CardIndex {
    card_index("536c1112-694f-42f8-a7b1-604389e54a95")
}

/// ETB and attack triggers each deal 3 damage to target creature or planeswalker
/// an opponent controls; Crew 3 makes it a 6/5 flyer.
#[test]
fn skysovereign_bolts_opponents_targets_on_etb_and_attack() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(
            0,
            &[
                hill_giant(),
                plains(),
                plains(),
                plains(),
                plains(),
                plains(),
            ],
        )
        .battlefield(1, &[hill_giant(), chandra_the_firebrand()])
        .hand(0, &[skysovereign_consul_flagship()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let opp_giant = on_battlefield(&engine, p1, hill_giant()).expect("p1 Giant on board");
    let opp_chandra =
        on_battlefield(&engine, p1, chandra_the_firebrand()).expect("p1 Chandra on board");

    // 1. Cast Skysovereign -> ETB deals 3 to p1's Hill Giant (kills it).
    tap_all_mana(&mut engine, p0);
    cast_with_floating(&mut engine, p0, skysovereign_consul_flagship());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![opp_giant],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(
        engine.state().object(opp_giant).unwrap().zone,
        Zone::Graveyard
    );

    let flagship =
        on_battlefield(&engine, p0, skysovereign_consul_flagship()).expect("Skysovereign on board");

    // 2. Next p0 turn: Crew 3 and attack -> trigger kills opponent's 3-loyalty Chandra before blockers.
    assert!(walk_to_own_main(&mut engine, p1));
    assert!(walk_to_own_main(&mut engine, p0));

    let my_giant = on_battlefield(&engine, p0, hill_giant()).expect("p0 Giant on board");
    activate(&mut engine, p0, skysovereign_consul_flagship(), 0);
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![my_giant],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(pt(&engine, flagship), (6, 5));
    assert!(keywords(&engine, flagship).contains(KeywordSet::FLYING));

    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
    engine
        .apply(
            p0,
            PlayerAction::DeclareAttackers {
                attackers: vec![(flagship, Defender::Player(p1))],
            },
        )
        .unwrap();
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![opp_chandra],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
    });
    assert_eq!(
        engine.state().object(opp_chandra).unwrap().zone,
        Zone::Graveyard
    );
    engine
        .apply(p1, PlayerAction::DeclareBlockers { blockers: vec![] })
        .unwrap();
    reach_their_main_phase(&mut engine, p1);
    assert_eq!(engine.state().players[1].life, 14);
}

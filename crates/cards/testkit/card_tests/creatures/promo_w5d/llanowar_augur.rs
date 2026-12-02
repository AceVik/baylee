#[allow(clippy::wildcard_imports)]
use super::*;

fn llanowar_augur() -> CardIndex {
    card_index("b3052531-f7cf-44a7-9492-eb155d75268c")
}

#[test]
fn llanowar_augur_sacrifices_during_upkeep_to_pump_and_grant_trample() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[llanowar_augur(), grizzly_bears()])
        .battlefield(1, &[llanowar_elves()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let augur = on_battlefield(&engine, p0, llanowar_augur()).expect("Llanowar Augur out");
    let bear = on_battlefield(&engine, p0, grizzly_bears()).expect("Bear out");
    let elves = on_battlefield(&engine, p1, llanowar_elves()).expect("Elves out");
    assert!(
        !priority_offer(&engine)
            .abilities
            .iter()
            .any(|(id, idx)| *id == augur && *idx == 0),
        "Augur sacrifices only during your upkeep"
    );

    reach_their_main_phase(&mut engine, p1);
    pass_until(&mut engine, |e| {
        e.state().turn.active == p0
            && e.state().turn.phase == Phase::Beginning
            && e.state().turn.step == baylee_engine::turn::Step::Upkeep
            && matches!(e.pending(), Pending::Priority { .. })
    });

    activate(&mut engine, p0, llanowar_augur(), 0);
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![bear],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(in_graveyard(&engine, p0, llanowar_augur()).is_some());
    assert_eq!(pt(&engine, bear), (5, 5));
    assert!(keywords(&engine, bear).contains(KeywordSet::TRAMPLE));

    let blockers = attack_and_collect_blocks(&mut engine, bear, p1);
    assert!(blockers.iter().any(|b| b.blocker == elves));
    engine
        .apply(
            p1,
            PlayerAction::DeclareBlockers {
                blockers: vec![(elves, bear)],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        matches!(e.state().turn.phase, Phase::SecondMain)
    });

    assert!(in_graveyard(&engine, p1, llanowar_elves()).is_some());
    assert_eq!(engine.state().players[1].life, 16);
}

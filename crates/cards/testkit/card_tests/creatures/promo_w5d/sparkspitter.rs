#[allow(clippy::wildcard_imports)]
use super::*;

fn sparkspitter() -> CardIndex {
    card_index("0fbec99f-0e49-4211-a06e-edd783cf47da")
}

#[test]
fn sparkspitter_creates_spark_elemental_token_sacrificed_at_end_step() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(0, &[sparkspitter(), mountain()])
        .battlefield(1, &[llanowar_elves()])
        .hand(0, &[plains()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let discard = in_hand(&engine, p0, plains()).expect("Plains in hand");
    let elves = on_battlefield(&engine, p1, llanowar_elves()).expect("Elves out");

    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, sparkspitter(), 0);
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![discard],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    let elemental = engine
        .state()
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .copied()
        .find(|id| {
            let o = engine.state().object(*id).unwrap();
            o.controller == p0 && o.card.is_none()
        })
        .expect("Spark Elemental created");
    assert_eq!(pt(&engine, elemental), (3, 1));
    assert!(keywords(&engine, elemental).contains(KeywordSet::HASTE));
    assert!(keywords(&engine, elemental).contains(KeywordSet::TRAMPLE));

    let blockers = attack_and_collect_blocks(&mut engine, elemental, p1);
    assert!(blockers.iter().any(|b| b.blocker == elves));
    engine
        .apply(
            p1,
            PlayerAction::DeclareBlockers {
                blockers: vec![(elves, elemental)],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        matches!(e.state().turn.phase, Phase::SecondMain)
    });
    assert_eq!(engine.state().players[1].life, 18);

    reach_their_main_phase(&mut engine, p1);
    assert!(
        engine
            .state()
            .zones
            .list(ZoneLocation::Battlefield)
            .iter()
            .all(|&id| id != elemental),
        "Spark Elemental token must be sacrificed at end step"
    );
}

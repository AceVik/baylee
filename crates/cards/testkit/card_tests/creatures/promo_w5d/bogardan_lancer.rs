#[allow(clippy::wildcard_imports)]
use super::*;

fn bogardan_lancer() -> CardIndex {
    card_index("67953edb-9681-4339-a5d2-917082925c24")
}

#[test]
fn bogardan_lancer_bloodthirst_checks_opponent_damage_this_turn() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(0, &[mountain(), mountain(), mountain()])
        .hand(0, &[lightning_bolt(), bogardan_lancer()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    cast_from_hand(&mut engine, p0, lightning_bolt());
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

    cast_with_floating(&mut engine, p0, bogardan_lancer());
    pass_until(&mut engine, stack_is_empty);

    let lancer = on_battlefield(&engine, p0, bogardan_lancer()).expect("Lancer entered");
    assert_eq!(counters_on(&engine, lancer, CounterKind::P1P1), 1);
    assert_eq!(pt(&engine, lancer), (2, 2));
}

#[test]
fn bogardan_lancer_flanking_kills_one_toughness_blocker() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(0, &[bogardan_lancer()])
        .battlefield(1, &[llanowar_elves()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let lancer = on_battlefield(&engine, p0, bogardan_lancer()).expect("Lancer out");
    let elves = on_battlefield(&engine, p1, llanowar_elves()).expect("Elves out");
    assert!(keywords(&engine, lancer).contains(KeywordSet::FLANKING));

    let blockers = attack_and_collect_blocks(&mut engine, lancer, p1);
    assert!(blockers.iter().any(|b| b.blocker == elves));
    engine
        .apply(
            p1,
            PlayerAction::DeclareBlockers {
                blockers: vec![(elves, lancer)],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        matches!(e.state().turn.phase, Phase::SecondMain)
    });

    assert!(on_battlefield(&engine, p0, bogardan_lancer()).is_some());
    assert!(in_graveyard(&engine, p1, llanowar_elves()).is_some());
}

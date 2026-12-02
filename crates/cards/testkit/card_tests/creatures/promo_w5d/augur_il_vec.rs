#[allow(clippy::wildcard_imports)]
use super::*;

fn augur_il_vec() -> CardIndex {
    card_index("34e05dc1-35af-402d-96ae-e249b3738493")
}

#[test]
fn augur_il_vec_shadow_evades_nonshadow_and_is_blocked_by_shadow() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[augur_il_vec()])
        .battlefield(1, &[grizzly_bears(), augur_il_vec()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let attacker = on_battlefield(&engine, p0, augur_il_vec()).expect("Augur out");
    let bear = on_battlefield(&engine, p1, grizzly_bears()).expect("Bear out");
    let blocker = on_battlefield(&engine, p1, augur_il_vec()).expect("P1 Augur out");
    assert!(keywords(&engine, attacker).contains(KeywordSet::SHADOW));

    let blockers = attack_and_collect_blocks(&mut engine, attacker, p1);
    assert!(!blockers.iter().any(|b| b.blocker == bear));
    assert!(blockers.iter().any(|b| b.blocker == blocker));
}

#[test]
fn augur_il_vec_sacrifices_only_during_your_upkeep_to_gain_four_life() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[augur_il_vec()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let augur = on_battlefield(&engine, p0, augur_il_vec()).expect("Augur out");
    assert!(
        !priority_offer(&engine)
            .abilities
            .iter()
            .any(|(id, idx)| *id == augur && *idx == 0),
        "ability must not be offered during main phase"
    );

    reach_their_main_phase(&mut engine, p1);
    pass_until(&mut engine, |e| {
        e.state().turn.active == p0
            && e.state().turn.phase == Phase::Beginning
            && e.state().turn.step == baylee_engine::turn::Step::Upkeep
            && matches!(e.pending(), Pending::Priority { .. })
    });

    activate(&mut engine, p0, augur_il_vec(), 0);
    pass_until(&mut engine, stack_is_empty);

    assert!(in_graveyard(&engine, p0, augur_il_vec()).is_some());
    assert_eq!(engine.state().players[0].life, 24);
}

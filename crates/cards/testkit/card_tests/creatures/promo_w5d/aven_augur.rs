#[allow(clippy::wildcard_imports)]
use super::*;

fn aven_augur() -> CardIndex {
    card_index("e68d1b86-3996-4bbf-9086-a76a7f9ce2a4")
}

#[test]
fn aven_augur_flies_and_bounces_up_to_two_creatures_during_upkeep() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, island())
        .battlefield(0, &[aven_augur()])
        .battlefield(1, &[grizzly_bears(), savannah_lions()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let augur = on_battlefield(&engine, p0, aven_augur()).expect("Aven Augur out");
    let bear = on_battlefield(&engine, p1, grizzly_bears()).expect("Bear out");
    let lions = on_battlefield(&engine, p1, savannah_lions()).expect("Lions out");
    assert!(keywords(&engine, augur).contains(KeywordSet::FLYING));
    assert!(
        !priority_offer(&engine)
            .abilities
            .iter()
            .any(|(id, idx)| *id == augur && *idx == 0),
        "Aven Augur cannot be sacrificed during main phase"
    );

    reach_their_main_phase(&mut engine, p1);
    pass_until(&mut engine, |e| {
        e.state().turn.active == p0
            && e.state().turn.phase == Phase::Beginning
            && e.state().turn.step == baylee_engine::turn::Step::Upkeep
            && matches!(e.pending(), Pending::Priority { .. })
    });

    activate(&mut engine, p0, aven_augur(), 0);
    let Pending::ChooseTargets { min, max, .. } = engine.pending().clone() else {
        panic!("expected ChooseTargets");
    };
    assert_eq!((min, max), (0, 2));
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![bear, lions],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(in_graveyard(&engine, p0, aven_augur()).is_some());
    assert!(in_hand(&engine, p1, grizzly_bears()).is_some());
    assert!(in_hand(&engine, p1, savannah_lions()).is_some());
}

#[allow(clippy::wildcard_imports)]
use super::*;

fn adarkar_valkyrie() -> CardIndex {
    card_index("2932baae-bdf1-455a-9ac4-23ba1f83e7e1")
}

#[test]
fn adarkar_valkyrie_flies_has_vigilance_and_reanimates_dead_target() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[adarkar_valkyrie(), mountain()])
        .battlefield(1, &[grizzly_bears()])
        .hand(0, &[lightning_bolt()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let valkyrie = on_battlefield(&engine, p0, adarkar_valkyrie()).expect("Valkyrie out");
    let bear = on_battlefield(&engine, p1, grizzly_bears()).expect("Bear out");
    assert!(keywords(&engine, valkyrie).contains(KeywordSet::FLYING));
    assert!(keywords(&engine, valkyrie).contains(KeywordSet::VIGILANCE));

    let blockers = attack_and_collect_blocks(&mut engine, valkyrie, p1);
    assert!(!blockers.iter().any(|b| b.blocker == bear));
    engine
        .apply(p1, PlayerAction::DeclareBlockers { blockers: vec![] })
        .unwrap();
    pass_until(&mut engine, |e| {
        matches!(e.state().turn.phase, Phase::SecondMain)
    });
    assert!(!is_tapped(&engine, valkyrie));
    assert_eq!(engine.state().players[1].life, 16);

    activate(&mut engine, p0, adarkar_valkyrie(), 0);
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected ChooseTargets for Valkyrie");
    };
    assert!(options.contains(&bear) && !options.contains(&valkyrie));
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

    cast_from_hand(&mut engine, p0, lightning_bolt());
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

    assert!(on_battlefield(&engine, p0, grizzly_bears()).is_some());
    assert!(on_battlefield(&engine, p1, grizzly_bears()).is_none());
}

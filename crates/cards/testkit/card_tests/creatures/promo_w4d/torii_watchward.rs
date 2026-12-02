#[allow(clippy::wildcard_imports)]
use super::*;

fn torii_watchward() -> CardIndex {
    card_index("8b52c2ed-c1a1-4abc-a33b-223c3d0e229d")
}

fn burr_grafter() -> CardIndex {
    card_index("eb527a7d-8957-4667-b50d-ed4398418664")
}

fn thousand_legged_kami() -> CardIndex {
    card_index("2f3bd1fc-387e-41b7-b19b-62dd9fbe2d10")
}

#[test]
fn torii_watchward_vigilance_and_soulshift_four() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[torii_watchward()])
        .battlefield(1, &[plains(), swamp(), plains()])
        .hand(0, &[burr_grafter(), thousand_legged_kami()])
        .hand(1, &[vindicate()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let watchward = on_battlefield(&engine, p0, torii_watchward()).expect("Watchward out");
    assert!(keywords(&engine, watchward).contains(KeywordSet::VIGILANCE));
    let legal_spirit = hand_to_graveyard(&mut engine, p0, burr_grafter());
    let too_big_spirit = hand_to_graveyard(&mut engine, p0, thousand_legged_kami());

    let blockers = attack_and_collect_blocks(&mut engine, watchward, p1);
    assert!(blockers.is_empty());
    engine
        .apply(p1, PlayerAction::DeclareBlockers { blockers: vec![] })
        .unwrap();
    pass_until(&mut engine, |e| {
        matches!(e.state().turn.phase, Phase::SecondMain)
    });
    assert!(!is_tapped(&engine, watchward));
    assert_eq!(engine.state().players[1].life, 17);

    reach_their_main_phase(&mut engine, p1);
    cast_from_hand(&mut engine, p1, vindicate());
    engine
        .apply(
            p1,
            PlayerAction::ChooseTargets {
                objects: vec![watchward],
                players: vec![],
            },
        )
        .unwrap();

    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected Soulshift 4 target prompt");
    };
    assert!(options.contains(&legal_spirit) && !options.contains(&too_big_spirit));
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![legal_spirit],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        matches!(
            e.pending(),
            Pending::YesNo {
                prompt: YesNoPrompt::MayDo,
                ..
            }
        )
    });
    engine.apply(p0, PlayerAction::YesNo(true)).unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(in_hand(&engine, p0, burr_grafter()).is_some());
    assert!(in_graveyard(&engine, p0, torii_watchward()).is_some());
}

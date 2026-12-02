#[allow(clippy::wildcard_imports)]
use super::*;

fn nightsoil_kami() -> CardIndex {
    card_index("2efd1c86-41ba-4b86-bf63-e60e3263cb06")
}

fn burr_grafter() -> CardIndex {
    card_index("eb527a7d-8957-4667-b50d-ed4398418664")
}

fn thousand_legged_kami() -> CardIndex {
    card_index("2f3bd1fc-387e-41b7-b19b-62dd9fbe2d10")
}

#[test]
fn nightsoil_kami_soulshift_returns_spirit_mv_five_or_less() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[nightsoil_kami()])
        .battlefield(1, &[plains(), swamp(), plains()])
        .hand(0, &[burr_grafter(), thousand_legged_kami()])
        .hand(1, &[vindicate()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let kami = on_battlefield(&engine, p0, nightsoil_kami()).expect("Nightsoil Kami out");
    assert_eq!(pt(&engine, kami), (6, 4));

    let legal_spirit = hand_to_graveyard(&mut engine, p0, burr_grafter());
    let too_big_spirit = hand_to_graveyard(&mut engine, p0, thousand_legged_kami());

    reach_their_main_phase(&mut engine, p1);
    cast_from_hand(&mut engine, p1, vindicate());
    engine
        .apply(
            p1,
            PlayerAction::ChooseTargets {
                objects: vec![kami],
                players: vec![],
            },
        )
        .unwrap();

    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected Soulshift target prompt");
    };
    assert!(
        options.contains(&legal_spirit) && !options.contains(&too_big_spirit),
        "Soulshift 5 offers MV 4 Spirit and excludes MV 8 Spirit: {options:?}"
    );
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
    assert!(in_graveyard(&engine, p0, nightsoil_kami()).is_some());
}

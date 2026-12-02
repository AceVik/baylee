#[allow(clippy::wildcard_imports)]
use super::*;

fn promised_kannushi() -> CardIndex {
    card_index("b92bd85f-20c4-410e-af19-77d987d7dc02")
}

fn burr_grafter() -> CardIndex {
    card_index("eb527a7d-8957-4667-b50d-ed4398418664")
}

fn thousand_legged_kami() -> CardIndex {
    card_index("2f3bd1fc-387e-41b7-b19b-62dd9fbe2d10")
}

#[test]
fn promised_kannushi_soulshift_seven_returns_spirit_mv_seven_or_less() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[promised_kannushi()])
        .battlefield(1, &[mountain()])
        .hand(0, &[burr_grafter(), thousand_legged_kami()])
        .hand(1, &[lightning_bolt()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let kannushi = on_battlefield(&engine, p0, promised_kannushi()).expect("Kannushi out");
    assert_eq!(pt(&engine, kannushi), (1, 1));

    let legal_spirit = hand_to_graveyard(&mut engine, p0, burr_grafter());
    let too_big_spirit = hand_to_graveyard(&mut engine, p0, thousand_legged_kami());

    engine.apply(p0, PlayerAction::PassPriority).unwrap();
    cast_from_hand(&mut engine, p1, lightning_bolt());
    engine
        .apply(
            p1,
            PlayerAction::ChooseTargets {
                objects: vec![kannushi],
                players: vec![],
            },
        )
        .unwrap();

    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected Soulshift ChooseTargets");
    };
    assert!(
        options.contains(&legal_spirit) && !options.contains(&too_big_spirit),
        "Soulshift 7 includes MV <= 7 Spirit and excludes MV 8 Spirit: {options:?}"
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
    assert!(in_graveyard(&engine, p0, promised_kannushi()).is_some());
}

#[allow(clippy::wildcard_imports)]
use super::*;

fn kami_of_empty_graves() -> CardIndex {
    card_index("bff92baa-fc0e-4da4-8bd5-e57e4963d642")
}

fn ashen_skin_zubera() -> CardIndex {
    card_index("af9dc302-0345-402f-8e6b-e9706da14bca")
}

fn burr_grafter() -> CardIndex {
    card_index("eb527a7d-8957-4667-b50d-ed4398418664")
}

#[test]
fn kami_of_empty_graves_soulshift_returns_spirit_mv_three_or_less() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, swamp())
        .battlefield(0, &[kami_of_empty_graves()])
        .battlefield(1, &[mountain()])
        .hand(0, &[ashen_skin_zubera(), burr_grafter()])
        .hand(1, &[lightning_bolt()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let kami = on_battlefield(&engine, p0, kami_of_empty_graves()).expect("Kami on battlefield");
    assert_eq!(pt(&engine, kami), (4, 1));

    let cheap_spirit = hand_to_graveyard(&mut engine, p0, ashen_skin_zubera());
    let costly_spirit = hand_to_graveyard(&mut engine, p0, burr_grafter());

    engine.apply(p0, PlayerAction::PassPriority).unwrap();
    cast_from_hand(&mut engine, p1, lightning_bolt());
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
        panic!(
            "expected Soulshift target prompt, got {:?}",
            engine.pending()
        );
    };
    assert!(
        options.contains(&cheap_spirit) && !options.contains(&costly_spirit),
        "Soulshift 3 offers MV <= 3 Spirit only: {options:?}"
    );
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![cheap_spirit],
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

    assert!(in_hand(&engine, p0, ashen_skin_zubera()).is_some());
    assert!(in_graveyard(&engine, p0, kami_of_empty_graves()).is_some());
    assert!(in_graveyard(&engine, p0, burr_grafter()).is_some());
}

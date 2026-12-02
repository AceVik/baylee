#[allow(clippy::wildcard_imports)]
use super::*;

fn kami_of_the_tended_garden() -> CardIndex {
    card_index("e2770ebf-24e3-4787-956b-ca01aaa50a6f")
}

fn ashen_skin_zubera() -> CardIndex {
    card_index("af9dc302-0345-402f-8e6b-e9706da14bca")
}

#[test]
fn kami_of_the_tended_garden_survives_when_paid_and_soulshifts_when_sacrificed() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[kami_of_the_tended_garden(), forest()])
        .hand(0, &[ashen_skin_zubera()])
        .start();
    keep_mulligans(&mut engine);

    pass_until(&mut engine, |e| {
        matches!(
            e.pending(),
            Pending::YesNo {
                prompt: YesNoPrompt::PayMana { .. },
                ..
            }
        )
    });
    engine.apply(p0, PlayerAction::YesNo(true)).unwrap();
    tap_all_mana(&mut engine, p0);
    engine.apply(p0, PlayerAction::PassPriority).unwrap();
    reach_main_phase(&mut engine, p0);

    let kami =
        on_battlefield(&engine, p0, kami_of_the_tended_garden()).expect("survived after paying G");
    assert_eq!(pt(&engine, kami), (4, 4));
    let spirit = hand_to_graveyard(&mut engine, p0, ashen_skin_zubera());

    reach_their_main_phase(&mut engine, p1);
    pass_until(&mut engine, |e| {
        matches!(
            e.pending(),
            Pending::YesNo {
                prompt: YesNoPrompt::PayMana { .. },
                ..
            }
        )
    });
    engine.apply(p0, PlayerAction::YesNo(false)).unwrap();

    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected Soulshift ChooseTargets");
    };
    assert!(options.contains(&spirit));
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![spirit],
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

    assert!(on_battlefield(&engine, p0, kami_of_the_tended_garden()).is_none());
    assert!(in_graveyard(&engine, p0, kami_of_the_tended_garden()).is_some());
    assert!(in_hand(&engine, p0, ashen_skin_zubera()).is_some());
}

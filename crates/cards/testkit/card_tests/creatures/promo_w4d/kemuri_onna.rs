#[allow(clippy::wildcard_imports)]
use super::*;

fn kemuri_onna() -> CardIndex {
    card_index("54db986e-cf8a-4d2c-8ce9-13da11b11464")
}

fn ashen_skin_zubera() -> CardIndex {
    card_index("af9dc302-0345-402f-8e6b-e9706da14bca")
}

#[test]
fn kemuri_onna_makes_target_discard_on_etb_and_bounces_on_spirit_cast() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, swamp())
        .battlefield(
            0,
            &[
                swamp(),
                swamp(),
                swamp(),
                swamp(),
                swamp(),
                swamp(),
                swamp(),
            ],
        )
        .hand(0, &[kemuri_onna(), ashen_skin_zubera()])
        .hand(1, &[plains(), forest()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let p1_cards_before = hand_size(&engine, p1);
    cast_from_hand(&mut engine, p0, kemuri_onna());
    pass_until(&mut engine, |e| {
        matches!(
            e.pending(),
            Pending::ChoosePlayer { .. } | Pending::ChooseTargets { .. }
        )
    });
    match engine.pending().clone() {
        Pending::ChoosePlayer { .. } => {
            engine.apply(p0, PlayerAction::ChoosePlayer(p1)).unwrap();
        }
        Pending::ChooseTargets { .. } => {
            engine
                .apply(
                    p0,
                    PlayerAction::ChooseTargets {
                        objects: vec![],
                        players: vec![p1],
                    },
                )
                .unwrap();
        }
        other => panic!("expected player target choice, got {other:?}"),
    }

    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::DiscardChoice { .. })
    });
    let card_to_discard = in_hand(&engine, p1, plains()).expect("p1 holds Plains");
    engine
        .apply(
            p1,
            PlayerAction::ChooseObjects {
                objects: vec![card_to_discard],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(hand_size(&engine, p1), p1_cards_before - 1);
    let kemuri = on_battlefield(&engine, p0, kemuri_onna()).expect("Kemuri-Onna entered");
    assert_eq!(pt(&engine, kemuri), (3, 3));

    cast_from_hand(&mut engine, p0, ashen_skin_zubera());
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

    assert!(in_hand(&engine, p0, kemuri_onna()).is_some());
    assert!(on_battlefield(&engine, p0, ashen_skin_zubera()).is_some());
}

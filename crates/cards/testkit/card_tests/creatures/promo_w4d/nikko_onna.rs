#[allow(clippy::wildcard_imports)]
use super::*;

fn nikko_onna() -> CardIndex {
    card_index("f5cf3f74-e497-46d0-acfb-3b57ee27a314")
}

fn blessed_breath() -> CardIndex {
    card_index("e83e1f99-1f9b-49fc-bdc7-5f6335e401e4")
}

#[test]
fn nikko_onna_destroys_enchantment_on_etb_and_bounces_on_arcane_cast() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[plains(), plains(), plains(), plains()])
        .battlefield(1, &[fastbond()])
        .hand(0, &[nikko_onna(), blessed_breath()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let ench = on_battlefield(&engine, p1, fastbond()).expect("Fastbond out");
    cast_from_hand(&mut engine, p0, nikko_onna());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![ench],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(in_graveyard(&engine, p1, fastbond()).is_some());
    let nikko = on_battlefield(&engine, p0, nikko_onna()).expect("Nikko-Onna entered");
    assert_eq!(pt(&engine, nikko), (2, 2));

    cast_from_hand(&mut engine, p0, blessed_breath());
    let Pending::ChooseTargets { .. } = engine.pending().clone() else {
        panic!("expected ChooseTargets for Arcane spell");
    };
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![nikko],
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

    assert!(in_hand(&engine, p0, nikko_onna()).is_some());
}

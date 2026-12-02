#[allow(clippy::wildcard_imports)]
use super::*;

fn kiri_onna() -> CardIndex {
    card_index("e09661d4-858b-43a8-b6a4-ba76f7a69777")
}

fn consuming_vortex() -> CardIndex {
    card_index("863bb8d8-4571-4775-87e3-d6f3ec88c835")
}

#[test]
fn kiri_onna_bounces_creature_on_etb_and_returns_on_arcane_cast() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, island())
        .battlefield(
            0,
            &[
                island(),
                island(),
                island(),
                island(),
                island(),
                island(),
                island(),
            ],
        )
        .battlefield(1, &[grizzly_bears(), savannah_lions()])
        .hand(0, &[kiri_onna(), consuming_vortex()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bear = on_battlefield(&engine, p1, grizzly_bears()).expect("Bear out");
    let lions = on_battlefield(&engine, p1, savannah_lions()).expect("Lions out");
    cast_from_hand(&mut engine, p0, kiri_onna());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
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

    assert!(on_battlefield(&engine, p1, grizzly_bears()).is_none());
    assert!(in_hand(&engine, p1, grizzly_bears()).is_some());
    let kiri = on_battlefield(&engine, p0, kiri_onna()).expect("Kiri-Onna entered");
    assert_eq!(pt(&engine, kiri), (2, 2));

    cast_from_hand(&mut engine, p0, consuming_vortex());
    let Pending::ChooseTargets { .. } = engine.pending().clone() else {
        panic!("expected ChooseTargets for Arcane spell");
    };
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![lions],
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

    assert!(in_hand(&engine, p0, kiri_onna()).is_some());
    assert!(in_hand(&engine, p1, savannah_lions()).is_some());
}

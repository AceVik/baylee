#[allow(clippy::wildcard_imports)]
use super::*;

fn yuki_onna() -> CardIndex {
    card_index("8f867a2c-f17b-4608-bca7-5b49d1387bc7")
}

fn ashen_skin_zubera() -> CardIndex {
    card_index("af9dc302-0345-402f-8e6b-e9706da14bca")
}

#[test]
fn yuki_onna_destroys_artifact_on_etb_and_bounces_on_spirit_cast() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(
            0,
            &[
                mountain(),
                mountain(),
                mountain(),
                mountain(),
                swamp(),
                mountain(),
            ],
        )
        .battlefield(1, &[sol_ring()])
        .hand(0, &[yuki_onna(), ashen_skin_zubera()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let ring = on_battlefield(&engine, p1, sol_ring()).expect("Sol Ring out");
    tap_all_mana_but(&mut engine, p0, Some(swamp()));
    // Leave one swamp + mountain unused? Tap 4 mountains carefully via tap_mana_where? Wait:
    // Actually we have 5 mountains + 1 swamp = 6 mana total. Casting Yuki-Onna costs {3}{R} (4),
    // leaving 2 mana ({1}{B} or {R}{B}) for Ashen-Skin Zubera ({1}{B})!
    cast_with_floating(&mut engine, p0, yuki_onna());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected ETB destroy artifact prompt");
    };
    assert!(options.contains(&ring));
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![ring],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(in_graveyard(&engine, p1, sol_ring()).is_some());
    assert!(on_battlefield(&engine, p0, yuki_onna()).is_some());

    tap_all_mana(&mut engine, p0);
    cast_with_floating(&mut engine, p0, ashen_skin_zubera());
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

    assert!(in_hand(&engine, p0, yuki_onna()).is_some());
    assert!(on_battlefield(&engine, p0, ashen_skin_zubera()).is_some());
}

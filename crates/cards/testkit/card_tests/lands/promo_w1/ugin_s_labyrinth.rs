//! `cards/sets/2024-q2/src/mh3/ugin_s_labyrinth.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;

fn ugin_s_labyrinth() -> CardIndex {
    card_index("d565cd3d-68d4-4039-9e45-7e69e31d0ffb")
}

#[test]
fn ugin_s_labyrinth_imprints_colorless_mv_seven_plus_and_returns_on_tap() {
    use baylee_engine::choice::YesNoPrompt;

    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(6_310, forest())
        .hand(
            0,
            &[
                ugin_s_labyrinth(),
                darksteel_forge(),
                sphinx_of_the_final_word(),
                sol_ring(),
                forest(),
            ],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let forge = in_hand(&engine, p0, darksteel_forge()).expect("MV 9 colorless in hand");
    let sphinx = in_hand(&engine, p0, sphinx_of_the_final_word()).expect("MV 7 blue in hand");
    let ring = in_hand(&engine, p0, sol_ring()).expect("MV 1 colorless in hand");
    let basic = in_hand(&engine, p0, forest()).expect("land in hand");

    play_land(&mut engine, p0, ugin_s_labyrinth());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::YesNo { .. })
    });
    let Pending::YesNo {
        player,
        prompt: YesNoPrompt::MayDo,
        ..
    } = engine.pending().clone()
    else {
        panic!("expected MayDo prompt, got {:?}", engine.pending());
    };
    assert_eq!(player, p0);
    engine.apply(p0, PlayerAction::YesNo(true)).unwrap();

    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards {
        options, min, max, ..
    } = engine.pending().clone()
    else {
        unreachable!("stopped on ChooseCards")
    };
    assert_eq!((min, max), (0, 1));
    assert!(options.contains(&forge));
    assert!(!options.contains(&sphinx));
    assert!(!options.contains(&ring));
    assert!(!options.contains(&basic));

    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![forge],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(engine.state().object(forge).unwrap().zone, Zone::Exile);

    // Exiled card present -> taps for {C}{C}.
    activate(&mut engine, p0, ugin_s_labyrinth(), 1);
    assert_eq!(
        engine.state().players[0]
            .mana_pool
            .available(ManaColor::Colorless),
        2
    );

    // Return the exiled card to hand via ability 2.
    cross_into_the_next_own_main(&mut engine, p0);
    activate(&mut engine, p0, ugin_s_labyrinth(), 2);
    pass_until(&mut engine, stack_is_empty);
    assert!(in_hand(&engine, p0, darksteel_forge()).is_some());

    // Without an exiled card -> reverts to tapping for {C}.
    cross_into_the_next_own_main(&mut engine, p0);
    activate(&mut engine, p0, ugin_s_labyrinth(), 1);
    assert_eq!(
        engine.state().players[0]
            .mana_pool
            .available(ManaColor::Colorless),
        1
    );
}

#[test]
fn ugin_s_labyrinth_declining_imprint_keeps_card_and_taps_for_one_colorless() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(6_311, forest())
        .hand(0, &[ugin_s_labyrinth(), darksteel_forge()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    play_land(&mut engine, p0, ugin_s_labyrinth());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::YesNo { .. })
    });
    engine.apply(p0, PlayerAction::YesNo(false)).unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(in_hand(&engine, p0, darksteel_forge()).is_some());
    activate(&mut engine, p0, ugin_s_labyrinth(), 1);
    assert_eq!(
        engine.state().players[0]
            .mana_pool
            .available(ManaColor::Colorless),
        1
    );
}

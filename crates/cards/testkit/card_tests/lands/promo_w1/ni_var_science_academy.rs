//! `cards/sets/2026-q4/src/trk/ni_var_science_academy.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;

fn ni_var_science_academy() -> CardIndex {
    card_index("45bf09bb-4141-4166-bdae-6dac39e7f316")
}

#[test]
fn ni_var_science_academy_enters_tapped_without_two_other_lands_and_skips_trigger() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(6_210, forest())
        .battlefield(0, &[forest(), llanowar_elves()])
        .battlefield(1, &[forest(), forest()])
        .hand(0, &[ni_var_science_academy()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let land = play_land(&mut engine, p0, ni_var_science_academy());
    assert!(entered_tapped(&engine, land));
    assert!(stack_is_empty(&engine));
    assert!(matches!(
        engine.pending(),
        Pending::Priority { player, .. } if *player == p0
    ));
}

#[test]
fn ni_var_science_academy_untaps_grants_flying_or_surveils_and_taps_for_blue() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));

    // Mode 0: target creature gains flying until end of turn; also taps for {U}.
    let mut fly = Duel::new(6_211, forest())
        .battlefield(0, &[forest(), forest(), llanowar_elves()])
        .hand(0, &[ni_var_science_academy()])
        .start();
    keep_mulligans(&mut fly);
    reach_main_phase(&mut fly, p0);

    let elves = on_battlefield(&fly, p0, llanowar_elves()).expect("elves deployed");
    let land = play_land(&mut fly, p0, ni_var_science_academy());
    assert!(!entered_tapped(&fly, land));

    let mode_fly = choose_cast_kind(&fly, CastModeKind::Mode(0));
    fly.apply(p0, PlayerAction::ChooseMode(mode_fly)).unwrap();
    let Pending::ChooseTargets { options, .. } = fly.pending().clone() else {
        panic!("expected ChooseTargets, got {:?}", fly.pending());
    };
    assert!(options.contains(&elves));
    fly.apply(
        p0,
        PlayerAction::ChooseTargets {
            objects: vec![elves],
            players: vec![],
        },
    )
    .unwrap();
    pass_until(&mut fly, stack_is_empty);
    assert!(keywords(&fly, elves).contains(KeywordSet::FLYING));

    activate(&mut fly, p0, ni_var_science_academy(), 1);
    assert_eq!(
        fly.state().players[0].mana_pool.available(ManaColor::Blue),
        1
    );

    reach_their_main_phase(&mut fly, p1);
    assert!(!keywords(&fly, elves).contains(KeywordSet::FLYING));

    // Mode 1: surveil 1.
    let mut surveil = Duel::new(6_212, forest())
        .battlefield(0, &[forest(), forest()])
        .hand(0, &[ni_var_science_academy(), sol_ring()])
        .start();
    keep_mulligans(&mut surveil);
    reach_main_phase(&mut surveil, p0);

    hand_to_library_top(&mut surveil, p0, sol_ring());
    let land_s = play_land(&mut surveil, p0, ni_var_science_academy());
    assert!(!entered_tapped(&surveil, land_s));

    if let Pending::ChooseCastMode { options, .. } = surveil.pending().clone() {
        assert!(!options.iter().any(|o| o.kind == CastModeKind::Mode(0)));
        let mode_surveil = choose_cast_kind(&surveil, CastModeKind::Mode(1));
        surveil
            .apply(p0, PlayerAction::ChooseMode(mode_surveil))
            .unwrap();
    }
    pass_until(&mut surveil, |e| {
        matches!(
            e.pending(),
            Pending::Arrange {
                prompt: baylee_engine::choice::ArrangePrompt::Surveil,
                ..
            }
        )
    });
    let Pending::Arrange { cards, piles, .. } = surveil.pending().clone() else {
        unreachable!("stopped on Surveil")
    };
    assert_eq!(piles, surveil_piles(1));
    surveil.apply(p0, look_answer(&cards, &cards)).unwrap();
    pass_until(&mut surveil, stack_is_empty);
    assert!(in_graveyard(&surveil, p0, sol_ring()).is_some());
}

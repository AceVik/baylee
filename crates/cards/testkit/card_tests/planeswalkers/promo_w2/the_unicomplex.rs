//! `cards/sets/2026-q4/src/trk/the_unicomplex.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;

fn the_unicomplex() -> CardIndex {
    card_index("b38fcf9a-464a-432a-b13c-9a206d52dcd9")
}

#[test]
fn the_unicomplex_enters_tapped_without_two_other_lands_and_skips_trigger() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(7_320, forest())
        .battlefield(0, &[forest()])
        .battlefield(1, &[forest(), forest()])
        .hand(0, &[the_unicomplex()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let land = play_land(&mut engine, p0, the_unicomplex());
    assert!(entered_tapped(&engine, land));
    assert!(stack_is_empty(&engine));
    assert!(matches!(
        engine.pending(),
        Pending::Priority { player, .. } if *player == p0
    ));
}

#[test]
fn the_unicomplex_untaps_returns_creature_to_top_or_surveils_and_makes_black() {
    let p0 = PlayerId::new(0);

    // Mode 0: put target creature card from your graveyard on top of your library, tap for {B}.
    let mut top = Duel::new(7_321, forest())
        .battlefield(0, &[forest(), forest()])
        .hand(0, &[the_unicomplex(), llanowar_elves(), sol_ring()])
        .start();
    keep_mulligans(&mut top);
    reach_main_phase(&mut top, p0);

    let dead_elf = hand_to_graveyard(&mut top, p0, llanowar_elves());
    hand_to_graveyard(&mut top, p0, sol_ring());
    let land = play_land(&mut top, p0, the_unicomplex());
    assert!(!entered_tapped(&top, land));

    let mode_top = choose_cast_kind(&top, CastModeKind::Mode(0));
    top.apply(p0, PlayerAction::ChooseMode(mode_top)).unwrap();
    let Pending::ChooseTargets { options, .. } = top.pending().clone() else {
        panic!("expected ChooseTargets, got {:?}", top.pending());
    };
    assert_eq!(options, vec![dead_elf]);
    top.apply(
        p0,
        PlayerAction::ChooseTargets {
            objects: vec![dead_elf],
            players: vec![],
        },
    )
    .unwrap();
    pass_until(&mut top, stack_is_empty);
    assert!(in_graveyard(&top, p0, llanowar_elves()).is_none());

    activate(&mut top, p0, the_unicomplex(), 1);
    assert_eq!(
        top.state().players[0].mana_pool.available(ManaColor::Black),
        1
    );

    cross_into_the_next_own_main(&mut top, p0);
    assert!(in_hand(&top, p0, llanowar_elves()).is_some());

    // Mode 1: surveil 1.
    let mut surveil = Duel::new(7_322, forest())
        .battlefield(0, &[forest(), forest()])
        .hand(0, &[the_unicomplex(), sol_ring()])
        .start();
    keep_mulligans(&mut surveil);
    reach_main_phase(&mut surveil, p0);

    hand_to_library_top(&mut surveil, p0, sol_ring());
    let land_s = play_land(&mut surveil, p0, the_unicomplex());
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
                prompt: ArrangePrompt::Surveil,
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

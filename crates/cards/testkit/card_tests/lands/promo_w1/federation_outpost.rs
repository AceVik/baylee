//! `cards/sets/2026-q4/src/trk/federation_outpost.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;

fn federation_outpost() -> CardIndex {
    card_index("a8bcc930-3efe-4595-b164-f5985e1dc289")
}

#[test]
fn federation_outpost_enters_tapped_without_two_other_lands_and_skips_trigger() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(6_200, forest())
        .battlefield(0, &[forest()])
        .battlefield(1, &[forest(), forest()])
        .hand(0, &[federation_outpost()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let land = play_land(&mut engine, p0, federation_outpost());
    assert!(entered_tapped(&engine, land));
    assert!(stack_is_empty(&engine));
    assert!(matches!(
        engine.pending(),
        Pending::Priority { player, .. } if *player == p0
    ));
}

#[test]
fn federation_outpost_untaps_with_two_other_lands_offers_both_modes_and_taps_for_white() {
    let p0 = PlayerId::new(0);

    // Mode 0: gain 2 life, then tap for {W}.
    let mut gain = Duel::new(6_201, forest())
        .battlefield(0, &[forest(), forest()])
        .hand(0, &[federation_outpost()])
        .start();
    keep_mulligans(&mut gain);
    reach_main_phase(&mut gain, p0);

    let life_before = gain.state().players[0].life;
    let land = play_land(&mut gain, p0, federation_outpost());
    assert!(!entered_tapped(&gain, land));

    let mode_gain = choose_cast_kind(&gain, CastModeKind::Mode(0));
    gain.apply(p0, PlayerAction::ChooseMode(mode_gain)).unwrap();
    pass_until(&mut gain, stack_is_empty);
    assert_eq!(gain.state().players[0].life, life_before + 2);

    activate(&mut gain, p0, federation_outpost(), 1);
    assert_eq!(
        gain.state().players[0]
            .mana_pool
            .available(ManaColor::White),
        1
    );
    assert!(is_tapped(&gain, land));

    // Mode 1: surveil 1.
    let mut surveil = Duel::new(6_202, forest())
        .battlefield(0, &[forest(), forest()])
        .hand(0, &[federation_outpost(), sol_ring()])
        .start();
    keep_mulligans(&mut surveil);
    reach_main_phase(&mut surveil, p0);

    let life_keep = surveil.state().players[0].life;
    hand_to_library_top(&mut surveil, p0, sol_ring());
    let land_s = play_land(&mut surveil, p0, federation_outpost());
    assert!(!entered_tapped(&surveil, land_s));

    let mode_surveil = choose_cast_kind(&surveil, CastModeKind::Mode(1));
    surveil
        .apply(p0, PlayerAction::ChooseMode(mode_surveil))
        .unwrap();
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
    assert_eq!(surveil.state().players[0].life, life_keep);
}

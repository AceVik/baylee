//! `cards/sets/2026-q4/src/trk/quark_s_bar.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;

fn quark_s_bar() -> CardIndex {
    card_index("800d0f33-31c9-43da-a649-8860646eca1f")
}

#[test]
fn quark_s_bar_enters_tapped_without_two_other_lands_and_skips_trigger() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(6_220, forest())
        .battlefield(0, &[forest()])
        .battlefield(1, &[forest(), forest()])
        .hand(0, &[quark_s_bar()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let land = play_land(&mut engine, p0, quark_s_bar());
    assert!(entered_tapped(&engine, land));
    assert!(stack_is_empty(&engine));
    assert!(matches!(
        engine.pending(),
        Pending::Priority { player, .. } if *player == p0
    ));
}

#[test]
fn quark_s_bar_untaps_pings_each_opponent_or_surveils_and_taps_for_red() {
    let p0 = PlayerId::new(0);

    // Mode 0: 1 damage to each opponent across a 3-player table, then tap for {R}.
    let mut ping = Duel::table(6_221, forest(), 3)
        .battlefield(0, &[forest(), forest()])
        .hand(0, &[quark_s_bar()])
        .start();
    keep_mulligans(&mut ping);
    reach_main_phase(&mut ping, p0);

    let land = play_land(&mut ping, p0, quark_s_bar());
    assert!(!entered_tapped(&ping, land));

    let mode_ping = choose_cast_kind(&ping, CastModeKind::Mode(0));
    ping.apply(p0, PlayerAction::ChooseMode(mode_ping)).unwrap();
    pass_until(&mut ping, stack_is_empty);
    assert_eq!(ping.state().players[0].life, 20);
    assert_eq!(ping.state().players[1].life, 19);
    assert_eq!(ping.state().players[2].life, 19);

    activate(&mut ping, p0, quark_s_bar(), 1);
    assert_eq!(
        ping.state().players[0].mana_pool.available(ManaColor::Red),
        1
    );

    // Mode 1: surveil 1.
    let mut surveil = Duel::new(6_222, forest())
        .battlefield(0, &[forest(), forest()])
        .hand(0, &[quark_s_bar(), sol_ring()])
        .start();
    keep_mulligans(&mut surveil);
    reach_main_phase(&mut surveil, p0);

    hand_to_library_top(&mut surveil, p0, sol_ring());
    let land_s = play_land(&mut surveil, p0, quark_s_bar());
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
    assert_eq!(surveil.state().players[1].life, 20);
}

//! `cards/sets/2026-q4/src/trk/temporal_anomaly.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;

fn temporal_anomaly() -> CardIndex {
    card_index("cf0d1859-699e-47d4-bc91-7c5ff61fabe9")
}

#[test]
fn temporal_anomaly_mills_four_picks_a_permanent_and_creates_tapped_new_planet() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(7_310, forest())
        .hand(0, &[temporal_anomaly(), sol_ring(), lightning_bolt()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let land = play_land(&mut engine, p0, temporal_anomaly());
    assert!(!entered_tapped(&engine, land));

    activate(&mut engine, p0, temporal_anomaly(), 0);
    assert_eq!(
        engine.state().players[0]
            .mana_pool
            .available(ManaColor::Colorless),
        1
    );

    cross_into_the_next_own_main(&mut engine, p0);
    let milled_ring = hand_to_library_top(&mut engine, p0, sol_ring());
    let milled_bolt = hand_to_library_top(&mut engine, p0, lightning_bolt());

    float_mana(&mut engine, p0, ManaColor::Green, 1);
    float_mana(&mut engine, p0, ManaColor::Colorless, 3);
    activate(&mut engine, p0, temporal_anomaly(), 1);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards { options, min, .. } = engine.pending().clone() else {
        unreachable!("stopped on ChooseCards")
    };
    assert_eq!(min, 0);
    assert!(options.contains(&milled_ring));
    assert!(!options.contains(&milled_bolt));
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![milled_ring],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(in_graveyard(&engine, p0, temporal_anomaly()).is_some());
    assert!(in_graveyard(&engine, p0, lightning_bolt()).is_some());
    assert!(in_hand(&engine, p0, sol_ring()).is_some());

    let tokens = tokens_of(&engine, p0);
    assert_eq!(tokens.len(), 1);
    assert_tapped_new_planet_makes_any_color(&mut engine, p0, tokens[0]);
}

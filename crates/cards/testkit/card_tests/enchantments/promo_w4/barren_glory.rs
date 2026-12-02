//! Behavioral test for `cards/enchantments/mv_6/barren_glory.rs`.

#[allow(clippy::wildcard_imports)]
use super::*;

fn barren_glory() -> CardIndex {
    card_index("e0523435-bf0b-4568-879c-cb5dce5e0bc1")
}

#[test]
fn barren_glory_wins_only_when_it_is_your_sole_permanent_and_hand_is_empty() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[barren_glory(), grizzly_bears()])
        .hand(0, &[])
        .battlefield(1, &[mountain()])
        .hand(1, &[lightning_bolt()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);
    assert!(
        engine.state().game_end.is_none(),
        "controlling Grizzly Bears alongside Barren Glory prevents winning on Turn 1 upkeep"
    );

    // Opponent kills Grizzly Bears on Turn 2; on Turn 3 upkeep (before draw), P0 wins.
    next_turn_main(&mut engine, p1);
    let bears = on_battlefield(&engine, p0, grizzly_bears()).unwrap();
    cast_from_hand(&mut engine, p1, lightning_bolt());
    engine
        .apply(
            p1,
            PlayerAction::ChooseTargets {
                objects: vec![bears],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    pass_until(&mut engine, |e| e.state().game_end.is_some());
    assert_eq!(
        engine.state().game_end,
        Some(baylee_engine::win::GameResult {
            winner: Some(baylee_engine::win::Victor::Player(p0)),
            reason: baylee_engine::win::EndReason::EffectWin,
        }),
        "with no other permanents and empty hand on upkeep, P0 wins"
    );
}

#[test]
fn barren_glory_does_not_trigger_when_hand_is_nonempty() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[barren_glory()])
        .hand(0, &[plains()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);
    assert!(
        engine.state().game_end.is_none(),
        "holding a card in hand prevents Barren Glory from winning on upkeep"
    );
}

#[allow(clippy::wildcard_imports)]
use super::*;

fn catalyst_stone() -> CardIndex {
    card_index("d32f7af3-b371-4883-b619-5a569767ff89")
}

// Skull Fracture: {B} Sorcery — "Target player discards a card. Flashback {3}{B}".
fn skull_fracture() -> CardIndex {
    card_index("3384606b-7724-4584-89fa-fbe006d5de1f")
}

#[test]
fn catalyst_stone_reduces_your_flashback_by_two_and_taxes_opponents_by_two() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[catalyst_stone(), swamp()])
        .hand(0, &[skull_fracture(), forest()])
        .battlefield(1, &[swamp(), forest(), forest(), forest(), forest()])
        .hand(1, &[skull_fracture(), forest(), forest()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let p0_sf = hand_to_graveyard(&mut engine, p0, skull_fracture());
    let p1_sf = hand_to_graveyard(&mut engine, p1, skull_fracture());

    // Colored {B} is not reduced: with only 1 Swamp, Flashback {3}{B} - {2} = {1}{B} is uncastable.
    assert!(!priority_offer(&engine).castable.contains(&p0_sf));

    // Playing Forest gives {1}{B}, enabling reduced Flashback.
    let _ = play_land(&mut engine, p0, forest());
    assert!(priority_offer(&engine).castable.contains(&p0_sf));
    tap_all_mana(&mut engine, p0);
    engine
        .apply(p0, PlayerAction::CastSpell { card: p0_sf })
        .unwrap();
    if matches!(engine.pending(), Pending::ChooseCastMode { .. }) {
        let fb = choose_cast_kind(&engine, CastModeKind::Flashback);
        engine.apply(p0, PlayerAction::ChooseMode(fb)).unwrap();
    }
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p1],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::DiscardChoice { player, .. } if *player == p1)
    });
    let p1_card = *engine
        .state()
        .zones
        .list(ZoneLocation::Hand(p1))
        .first()
        .unwrap();
    engine
        .apply(
            p1,
            PlayerAction::ChooseObjects {
                objects: vec![p1_card],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert!(
        engine
            .state()
            .zones
            .list(ZoneLocation::Exile(p0))
            .contains(&p0_sf),
        "flashback spell exiled on resolution"
    );

    // P1's Flashback {3}{B} costs {2} more = {5}{B}: 5 lands ({4}{B}) is too short; 6th land pays it.
    reach_their_main_phase(&mut engine, p1);
    assert!(
        !priority_offer(&engine).castable.contains(&p1_sf),
        "opponent cannot pay taxed Flashback {{5}}{{B}} with only 5 lands"
    );
    let _ = play_land(&mut engine, p1, forest());
    assert!(priority_offer(&engine).castable.contains(&p1_sf));
    tap_all_mana(&mut engine, p1);
    engine
        .apply(p1, PlayerAction::CastSpell { card: p1_sf })
        .unwrap();
    if matches!(engine.pending(), Pending::ChooseCastMode { .. }) {
        let fb = choose_cast_kind(&engine, CastModeKind::Flashback);
        engine.apply(p1, PlayerAction::ChooseMode(fb)).unwrap();
    }
    engine
        .apply(
            p1,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p0],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert!(
        engine
            .state()
            .zones
            .list(ZoneLocation::Exile(p1))
            .contains(&p1_sf),
        "opponent paid taxed Flashback {{5}}{{B}} and exiled Skull Fracture"
    );
}

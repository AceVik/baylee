//! `cards/2000/src/inv/seer_s_vision.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn seer_s_vision() -> CardIndex {
    card_index("f5276e83-ca3f-4755-9239-e44d91a446fd")
}

/// `Seer's Vision` ({2}{U}{B}, Enchantment):
/// Opponents play with their hands revealed, and sacrificing it for {B} as a
/// sorcery forces target player to discard a card chosen from their hand.
#[test]
fn seer_s_vision_reveals_opponent_hands_and_sorcery_sacrifices_to_discard() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, swamp())
        .battlefield(0, &[seer_s_vision(), swamp()])
        .hand(0, &[grizzly_bears()])
        .hand(1, &[lightning_bolt(), mountain()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let vision = on_battlefield(&engine, p0, seer_s_vision()).unwrap();
    assert!(engine.state().hand_revealed(p1));
    assert!(!engine.state().hand_revealed(p0));

    // Sorcery-speed restriction: cannot activate during opponent's turn.
    reach_their_main_phase(&mut engine, p1);
    engine.apply(p1, PlayerAction::PassPriority).unwrap();
    let Pending::Priority { player, legal, .. } = engine.pending() else {
        panic!("expected P0 priority during P1 main phase")
    };
    assert_eq!(*player, p0);
    assert!(!legal.abilities.contains(&(vision, 1)));

    // Back in P0's main phase: activate ability, sacrifice Vision, force P1 to discard Bolt.
    reach_their_main_phase(&mut engine, p0);
    let bolt = in_hand(&engine, p1, lightning_bolt()).unwrap();
    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, seer_s_vision(), 1);
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p1],
            },
        )
        .unwrap();
    assert!(in_graveyard(&engine, p0, seer_s_vision()).is_some());
    assert!(!engine.state().hand_revealed(p1));

    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseCards { player, .. } if *player == p0),
    );
    let Pending::ChooseCards {
        options, min, max, ..
    } = engine.pending().clone()
    else {
        unreachable!()
    };
    assert_eq!((min, max), (1, 1));
    assert!(options.contains(&bolt));
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![bolt],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(in_graveyard(&engine, p1, lightning_bolt()).is_some());
    assert!(in_hand(&engine, p1, mountain()).is_some());
}

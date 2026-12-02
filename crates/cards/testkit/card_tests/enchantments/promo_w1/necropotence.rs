//! `cards/1995/src/ice/necropotence.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn necropotence() -> CardIndex {
    card_index("94a844d2-0574-45a7-b347-e0e329767c42")
}

/// `Necropotence` ({B}{B}{B}, Enchantment):
/// Skips your draw step, pays 1 life to exile top library card face down,
/// and returns it to your hand at the beginning of your next end step (even if
/// `Necropotence` left the battlefield in the meantime).
#[test]
fn necropotence_skips_draw_step_and_exiles_face_down_until_end_step() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[necropotence(), forest(), forest()])
        .hand(0, &[naturalize()])
        .start();
    keep_mulligans(&mut engine);

    // Advance through P0's turn 1 into P0's second turn main phase: draw step was skipped.
    reach_main_phase(&mut engine, p0);
    reach_their_main_phase(&mut engine, p1);
    let lib_before_p0_turn2 = library_size(&engine, p0);
    let hand_before_p0_turn2 = engine.state().zones.list(ZoneLocation::Hand(p0)).len();
    reach_their_main_phase(&mut engine, p0);
    assert_eq!(library_size(&engine, p0), lib_before_p0_turn2);
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(p0)).len(),
        hand_before_p0_turn2
    );

    let expected_exiled = *engine
        .state()
        .zones
        .list(ZoneLocation::Library(p0))
        .last()
        .unwrap();
    activate(&mut engine, p0, necropotence(), 2);
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(life_of(&engine, p0), 19);
    assert_eq!(library_size(&engine, p0), lib_before_p0_turn2 - 1);
    let exile = engine.state().zones.list(ZoneLocation::Exile(p0));
    assert_eq!(exile, &[expected_exiled]);
    assert!(
        engine
            .state()
            .object(expected_exiled)
            .is_some_and(|o| o.status.contains(Status::FACE_DOWN)),
        "card exiled by Necropotence must be face down"
    );
    assert!(in_hand(&engine, p0, forest()).is_none());

    // Destroy Necropotence before the end step; delayed trigger still returns the card.
    cast_from_hand(&mut engine, p0, naturalize());
    let necro_id = on_battlefield(&engine, p0, necropotence()).unwrap();
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![necro_id],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert!(in_graveyard(&engine, p0, necropotence()).is_some());

    reach_their_main_phase(&mut engine, p1);
    assert!(
        engine
            .state()
            .zones
            .list(ZoneLocation::Exile(p0))
            .is_empty()
    );
    assert!(
        in_hand(&engine, p0, forest()).is_some(),
        "card returned to hand at P0's end step even after Necropotence left"
    );
}

/// Whenever you discard a card, exile that card from your graveyard; an
/// opponent's discard is unaffected.
#[test]
fn necropotence_exiles_your_discarded_cards_and_ignores_opponents() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let hand0 = vec![forest(); 8];
    let hand1 = vec![mountain(); 7];
    let mut engine = Duel::new(SEED, swamp())
        .battlefield(0, &[necropotence()])
        .hand(0, &hand0)
        .hand(1, &hand1)
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    // Reach P0's cleanup discard prompt with 8 cards in hand.
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::DiscardChoice { player, .. } if *player == p0),
    );
    let discarded = engine.state().zones.list(ZoneLocation::Hand(p0))[0];
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![discarded],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        e.state().turn.active == p1 && e.state().turn.phase == Phase::FirstMain
    });

    assert!(
        in_graveyard(&engine, p0, forest()).is_none(),
        "Necropotence exiled your discarded card from your graveyard"
    );
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Exile(p0)),
        &[discarded]
    );
    assert!(
        !engine
            .state()
            .object(discarded)
            .is_some_and(|o| o.status.contains(Status::FACE_DOWN)),
        "discard-exiled card is face up"
    );

    // P1 started with 7 and drew 1 for turn -> 8 cards -> discards 1 to P1's graveyard.
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::DiscardChoice { player, .. } if *player == p1),
    );
    let p1_discard = engine.state().zones.list(ZoneLocation::Hand(p1))[0];
    engine
        .apply(
            p1,
            PlayerAction::ChooseObjects {
                objects: vec![p1_discard],
            },
        )
        .unwrap();
    reach_their_main_phase(&mut engine, p0);
    assert!(in_graveyard(&engine, p1, mountain()).is_some());
    assert!(
        engine
            .state()
            .zones
            .list(ZoneLocation::Exile(p1))
            .is_empty()
    );
}

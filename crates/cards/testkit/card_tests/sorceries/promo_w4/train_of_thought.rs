//! `cards/sorceries/promo_w4/train_of_thought.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_engine::choice::NumberPrompt;

// oracle_id = "90ba0366-57ff-4dc4-a290-3925548129ce"
fn train_of_thought() -> CardIndex {
    card_index("90ba0366-57ff-4dc4-a290-3925548129ce")
}

/// `Train of Thought` (`{1}{U}`, Replicate `{1}{U}`): draws a card for the
/// original plus one card per replicate copy.
#[test]
fn train_of_thought_replicates_to_draw_multiple_cards() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, island())
        .battlefield(
            0,
            &[island(), island(), island(), island(), island(), island()],
        )
        .hand(0, &[train_of_thought()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let lib_before = library_size(&engine, p0);
    tap_all_mana(&mut engine, p0);
    cast_with_floating(&mut engine, p0, train_of_thought());

    let Pending::ChooseNumber {
        player,
        min,
        max,
        reason,
    } = engine.pending().clone()
    else {
        panic!("expected Replicate prompt, got {:?}", engine.pending());
    };
    assert_eq!((player, min, max), (p0, 0, 2));
    assert!(matches!(reason, NumberPrompt::Replicate { .. }));

    engine.apply(p0, PlayerAction::ChooseNumber(2)).unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(p0)).len(),
        3,
        "original + 2 replicate copies drew 3 cards"
    );
    assert_eq!(library_size(&engine, p0), lib_before - 3);
}

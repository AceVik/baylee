//! `cards/sorceries/promo_w4/biomantic_mastery.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_core::generated::index;

// oracle_id = "c302d64b-8026-401a-a8dd-52cf01160046"
fn biomantic_mastery() -> CardIndex {
    card_index("c302d64b-8026-401a-a8dd-52cf01160046")
}

/// `Biomantic Mastery` (`{4}{G/U}{G/U}{G/U}`): payable with hybrid mana, targets
/// two distinct players, and draws a card for each creature controlled by the
/// first target plus each creature controlled by the second target.
#[test]
fn biomantic_mastery_draws_for_creatures_of_two_distinct_target_players() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, island())
        .battlefield(
            0,
            &[
                forest(),
                forest(),
                forest(),
                forest(),
                forest(),
                forest(),
                forest(),
                index::GRIZZLY_BEARS,
                index::LLANOWAR_ELVES,
            ],
        )
        .battlefield(
            1,
            &[
                index::GRIZZLY_BEARS,
                index::HILL_GIANT,
                index::SAVANNAH_LIONS,
            ],
        )
        .hand(0, &[biomantic_mastery()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let p0_forests = all_on_battlefield(&engine, p0, forest());
    let lib_before = library_size(&engine, p0);

    tap_mana_where(&mut engine, p0, |id| p0_forests.contains(&id));
    cast_with_floating(&mut engine, p0, biomantic_mastery());

    // First target player: choose P0 (controls 2 creatures).
    let Pending::ChoosePlayer { player, options } = engine.pending().clone() else {
        panic!("expected first player target, got {:?}", engine.pending());
    };
    assert_eq!(player, p0);
    assert!(options.contains(&p0) && options.contains(&p1));
    engine.apply(p0, PlayerAction::ChoosePlayer(p0)).unwrap();

    // Second target player must be distinct from P0 -> only P1 is offered.
    let Pending::ChooseTargets {
        player,
        player_options,
        min,
        max,
        ..
    } = engine.pending().clone()
    else {
        panic!("expected second player target, got {:?}", engine.pending());
    };
    assert_eq!((player, min, max), (p0, 1, 1));
    assert_eq!(
        player_options,
        vec![p1],
        "second target player must be another player distinct from the first"
    );
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p1],
            },
        )
        .unwrap();

    pass_until(&mut engine, stack_is_empty);

    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(p0)).len(),
        5,
        "drew 2 + 3 = 5 cards across both target players' creatures"
    );
    assert_eq!(library_size(&engine, p0), lib_before - 5);
}

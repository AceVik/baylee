//! `cards/instants/promo_w1b/seedtime.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::{legends_kit as lk, partials_w1b_kit as kit};
use baylee_core::generated::index;

fn seedtime() -> CardIndex {
    card_index("3ba50802-57d0-450e-9e2f-a46a09d2f6bb")
}

#[test]
fn seedtime_grants_extra_turn_only_when_opponent_cast_blue_spell_this_turn() {
    // Baseline: opponent did NOT cast a blue spell this turn -> no extra turn.
    let mut no_blue = lk::game(SEED, &[], &[], &[seedtime()], &[]);
    lk::float(&mut no_blue, lk::P0, &[(ManaColor::Green, 2)]);
    cast_with_floating(&mut no_blue, lk::P0, seedtime());
    lk::settle(&mut no_blue);
    reach_their_main_phase(&mut no_blue, lk::P0);
    assert_eq!(no_blue.state().turn.number, 2);
    assert_eq!(no_blue.state().turn.active, lk::P1);

    // Opponent casts Reach Through Mists (blue) during P0's turn -> Seedtime gives P0 turn 2 as an extra turn!
    let mut with_blue = lk::game(
        SEED,
        &[],
        &[],
        &[seedtime()],
        &[index::REACH_THROUGH_MISTS],
    );
    // Pass P0's FirstMain priority so P1 receives priority on P0's turn 1 and casts the blue spell.
    kit::let_the_engine_step(&mut with_blue);
    assert!(matches!(
        with_blue.pending(),
        Pending::Priority { player, .. } if *player == lk::P1
    ));
    lk::float(&mut with_blue, lk::P1, &[(ManaColor::Blue, 1)]);
    cast_with_floating(&mut with_blue, lk::P1, index::REACH_THROUGH_MISTS);
    lk::settle(&mut with_blue);

    // Back to P0 priority on Turn 1: cast Seedtime!
    pass_until(&mut with_blue, |e| {
        matches!(e.pending(), Pending::Priority { player, .. } if *player == lk::P0)
    });
    lk::float(&mut with_blue, lk::P0, &[(ManaColor::Green, 2)]);
    cast_with_floating(&mut with_blue, lk::P0, seedtime());
    lk::settle(&mut with_blue);

    kit::walk_to_next_own_main(&mut with_blue, lk::P0);
    assert_eq!(with_blue.state().turn.number, 2);
    assert_eq!(with_blue.state().turn.active, lk::P0);
}

#[test]
fn seedtime_cannot_be_cast_on_opponents_turn() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[],
        &[seedtime()],
        &[index::REACH_THROUGH_MISTS],
    );
    let seed_id = in_hand(&engine, lk::P0, seedtime()).unwrap();
    reach_their_main_phase(&mut engine, lk::P0);

    lk::float(&mut engine, lk::P1, &[(ManaColor::Blue, 1)]);
    cast_with_floating(&mut engine, lk::P1, index::REACH_THROUGH_MISTS);
    pass_until(&mut engine, stack_is_empty);

    // Give P0 priority during P1's turn with {1}{G} floating: Seedtime stays uncastable.
    kit::let_the_engine_step(&mut engine);
    assert!(matches!(
        engine.pending(),
        Pending::Priority { player, .. } if *player == lk::P0
    ));
    lk::float(&mut engine, lk::P0, &[(ManaColor::Green, 2)]);
    assert!(!lk::castable(&engine, lk::P0, seed_id));
}

//! `cards/2006/src/gpt/to_arms.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;
use baylee_engine::turn::Step;

// oracle_id = "90c97fc4-597c-45cf-96c6-3ba9558ede0d"
fn to_arms() -> CardIndex {
    card_index("90c97fc4-597c-45cf-96c6-3ba9558ede0d")
}

/// To Arms! ({1}{W}): untaps all creatures you control and draws a card,
/// leaving your noncreature permanents and opponent's tapped creatures tapped.
#[test]
fn to_arms_untaps_your_creatures_only_and_draws() {
    let mut engine = lk::game(
        SEED,
        &[index::GRIZZLY_BEARS, index::SAVANNAH_LIONS, index::FOREST],
        &[index::LLANOWAR_ELVES],
        &[to_arms()],
        &[],
    );
    let bears = lk::obj(&engine, P0, index::GRIZZLY_BEARS);
    let lions = lk::obj(&engine, P0, index::SAVANNAH_LIONS);
    let forest_id = lk::obj(&engine, P0, index::FOREST);
    let p1_elves = lk::obj(&engine, P1, index::LLANOWAR_ELVES);

    // Tap P0's Forest for mana, and have P0 attack with Bears + Lions so both tap.
    tap_all_mana(&mut engine, P0);
    let _ = lk::attack(&mut engine, &[bears, lions]);
    lk::block(&mut engine, &[]);
    lk::through_combat(&mut engine);

    // Let P1 tap Llanowar Elves for mana when given priority, then pass back to P0.
    lk::to_step(&mut engine, P0, Step::Main);
    engine.apply(P0, PlayerAction::PassPriority).unwrap();
    tap_mana_where(&mut engine, P1, |id| id == p1_elves);
    assert!(is_tapped(&engine, p1_elves));
    assert!(is_tapped(&engine, bears) && is_tapped(&engine, lions));
    assert!(is_tapped(&engine, forest_id));

    // P1 passes into the end step, where P0 receives priority with all four still tapped.
    engine.apply(P1, PlayerAction::PassPriority).unwrap();
    let hand_before = hand_count(&engine, P0);
    lk::float(
        &mut engine,
        P0,
        &[(ManaColor::White, 1), (ManaColor::Colorless, 1)],
    );
    cast_with_floating(&mut engine, P0, to_arms());
    lk::settle(&mut engine);

    assert!(!is_tapped(&engine, bears), "your Bears untapped");
    assert!(!is_tapped(&engine, lions), "your Lions untapped");
    assert!(
        is_tapped(&engine, forest_id),
        "noncreature land stays tapped"
    );
    assert!(
        is_tapped(&engine, p1_elves),
        "opponent's creature stays tapped"
    );
    assert_eq!(
        hand_count(&engine, P0),
        hand_before,
        "spent To Arms! (-1) and drew a card (+1)"
    );
}

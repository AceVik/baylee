//! `cards/2006/src/gpt/cerebral_vortex.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

// oracle_id = "c68b4003-e539-4b88-acc9-e95c100173c0"
fn cerebral_vortex() -> CardIndex {
    card_index("c68b4003-e539-4b88-acc9-e95c100173c0")
}

/// Cerebral Vortex ({1}{U}{R}): target player draws two cards, then takes
/// damage equal to the total number of cards they have drawn this turn.
#[test]
fn cerebral_vortex_draws_two_and_deals_cumulative_turn_draws_damage() {
    let mut engine = lk::game(SEED, &[], &[], &[cerebral_vortex(), cerebral_vortex()], &[]);
    let p1_hand_before = hand_count(&engine, P1);

    // First Vortex on Turn 1: P1 has drawn 0 cards so far -> draws 2 -> takes 2 damage.
    lk::float(
        &mut engine,
        P0,
        &[
            (ManaColor::Blue, 1),
            (ManaColor::Red, 1),
            (ManaColor::Colorless, 1),
        ],
    );
    cast_with_floating(&mut engine, P0, cerebral_vortex());
    choose_player_or_target(&mut engine, P1);
    lk::settle(&mut engine);

    assert_eq!(hand_count(&engine, P1), p1_hand_before + 2);
    assert_eq!(
        lk::life(&engine, P1),
        18,
        "2 cards drawn this turn -> 2 damage"
    );

    // Second Vortex same turn: P1 draws 2 more (4 total this turn) -> takes 4 damage.
    lk::float(
        &mut engine,
        P0,
        &[
            (ManaColor::Blue, 1),
            (ManaColor::Red, 1),
            (ManaColor::Colorless, 1),
        ],
    );
    cast_with_floating(&mut engine, P0, cerebral_vortex());
    choose_player_or_target(&mut engine, P1);
    lk::settle(&mut engine);

    assert_eq!(hand_count(&engine, P1), p1_hand_before + 4);
    assert_eq!(
        lk::life(&engine, P1),
        14,
        "4 cards drawn this turn -> 4 damage"
    );
}

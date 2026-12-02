//! `cards/2004/src/dst/pulse_of_the_grid.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

// oracle_id = "73ea32e4-72c5-42ee-8ed5-21dee83d7eec"
fn pulse_of_the_grid() -> CardIndex {
    card_index("73ea32e4-72c5-42ee-8ed5-21dee83d7eec")
}

/// Pulse of the Grid ({1}{U}{U}): draws two cards, discards one, and returns
/// itself to its owner's hand when an opponent has more cards in hand.
#[test]
fn pulse_of_the_grid_returns_to_hand_when_opponent_has_more_cards() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[],
        &[pulse_of_the_grid()],
        &[index::FOREST, index::FOREST, index::FOREST, index::FOREST],
    );
    let pulse = in_hand(&engine, P0, pulse_of_the_grid()).expect("Pulse in hand");

    lk::float(
        &mut engine,
        P0,
        &[(ManaColor::Blue, 2), (ManaColor::Colorless, 1)],
    );
    cast_with_floating(&mut engine, P0, pulse_of_the_grid());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });

    let Pending::ChooseCards {
        options, min, max, ..
    } = engine.pending().clone()
    else {
        unreachable!();
    };
    assert_eq!((min, max), (1, 1));
    assert_eq!(options.len(), 2, "drew 2 cards into an empty hand");
    let discard = options[0];
    choose_objects(&mut engine, &[discard]);
    lk::settle(&mut engine);

    assert_eq!(lk::zone_of(&engine, discard), Zone::Graveyard);
    assert_eq!(
        lk::zone_of(&engine, pulse),
        Zone::Hand,
        "P0 had 1 card vs P1's 4 -> Pulse returns to hand"
    );
    assert_eq!(hand_count(&engine, P0), 2, "1 kept draw + returned Pulse");
}

/// When no opponent has more cards in hand, Pulse of the Grid goes to the
/// graveyard after resolving.
#[test]
fn pulse_of_the_grid_goes_to_graveyard_when_not_behind_in_cards() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[],
        &[pulse_of_the_grid(), index::FOREST, index::FOREST],
        &[],
    );
    let pulse = in_hand(&engine, P0, pulse_of_the_grid()).expect("Pulse in hand");

    lk::float(
        &mut engine,
        P0,
        &[(ManaColor::Blue, 2), (ManaColor::Colorless, 1)],
    );
    cast_with_floating(&mut engine, P0, pulse_of_the_grid());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards { options, .. } = engine.pending().clone() else {
        unreachable!();
    };
    choose_objects(&mut engine, &[options[0]]);
    lk::settle(&mut engine);

    assert_eq!(
        lk::zone_of(&engine, pulse),
        Zone::Graveyard,
        "P0 had 3 cards vs P1's 0 -> Pulse goes to graveyard"
    );
    assert_eq!(hand_count(&engine, P0), 3);
}

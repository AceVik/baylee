//! `cards/2005/src/sok/death_of_a_thousand_stings.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;
use baylee_engine::turn::Step;

// oracle_id = "25895c28-23c1-439e-858b-5cb31fdc31de"
fn death_of_a_thousand_stings() -> CardIndex {
    card_index("25895c28-23c1-439e-858b-5cb31fdc31de")
}

/// Death of a Thousand Stings ({4}{B}): drains target player for 1, then
/// triggers in your upkeep from the graveyard to return to hand only when you
/// have strictly more cards in hand than each opponent.
#[test]
fn death_of_a_thousand_stings_drains_and_recurs_when_ahead_in_hand() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[],
        &[
            death_of_a_thousand_stings(),
            index::FOREST,
            index::FOREST,
            index::FOREST,
        ],
        &[],
    );
    let spell = in_hand(&engine, P0, death_of_a_thousand_stings()).expect("spell in hand");

    lk::float(
        &mut engine,
        P0,
        &[(ManaColor::Black, 1), (ManaColor::Colorless, 4)],
    );
    cast_with_floating(&mut engine, P0, death_of_a_thousand_stings());
    choose_player_or_target(&mut engine, P1);
    lk::settle(&mut engine);

    assert_eq!(lk::life(&engine, P1), 19);
    assert_eq!(lk::life(&engine, P0), 21);
    assert_eq!(lk::zone_of(&engine, spell), Zone::Graveyard);

    // Advance to P0's next upkeep: P0 has 3 cards vs P1's 1 card (drawn on P1's turn).
    pass_until(&mut engine, |e| {
        e.state().turn.active == P0
            && e.state().turn.step == Step::Upkeep
            && matches!(e.pending(), Pending::YesNo { .. })
    });
    lk::yes_no(&mut engine, true);
    lk::settle(&mut engine);

    assert_eq!(
        lk::zone_of(&engine, spell),
        Zone::Hand,
        "returned from graveyard to hand on upkeep when ahead in cards"
    );
}

/// Negative control: when P0 does not have more cards in hand than P1, the
/// graveyard trigger does not fire.
#[test]
fn death_of_a_thousand_stings_does_not_recur_without_larger_hand() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[],
        &[death_of_a_thousand_stings()],
        &[index::FOREST, index::FOREST],
    );
    let spell = hand_to_graveyard(&mut engine, P0, death_of_a_thousand_stings());

    // Advance through P1's turn to P0's next first main phase: no YesNo trigger offered.
    reach_their_main_phase(&mut engine, P1);
    reach_their_main_phase(&mut engine, P0);

    assert_eq!(
        lk::zone_of(&engine, spell),
        Zone::Graveyard,
        "stays in graveyard when opponent holds more cards"
    );
}

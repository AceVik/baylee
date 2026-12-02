//! `cards/instants/mv_2/cauldron_haze.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "56309bbe-86aa-4003-a531-0ef1e318ba15"
fn cauldron_haze() -> CardIndex {
    card_index("56309bbe-86aa-4003-a531-0ef1e318ba15")
}

/// Cauldron Haze (`{1}{W/B}`): grants persist until end of turn to any number
/// of target creatures; a killed creature returns with a -1/-1 counter, will
/// not persist again while it has one, and surviving targets lose persist at
/// end of turn.
#[test]
fn cauldron_haze_grants_persist_to_multiple_creatures_until_end_of_turn() {
    let mut engine = lk::game(
        SEED,
        &[index::GRIZZLY_BEARS, index::SAVANNAH_LIONS],
        &[],
        &[cauldron_haze(), cauldron_haze(), index::SHOCK, index::SHOCK],
        &[],
    );
    let bears = lk::obj(&engine, P0, index::GRIZZLY_BEARS);
    let lions = lk::obj(&engine, P0, index::SAVANNAH_LIONS);

    // Hybrid {W/B} paid with white mana.
    lk::float(&mut engine, P0, &[(ManaColor::White, 2)]);
    lk::cast_at(&mut engine, P0, cauldron_haze(), &[bears, lions], &[]);

    assert!(keywords(&engine, bears).contains(KeywordSet::PERSIST));
    assert!(keywords(&engine, lions).contains(KeywordSet::PERSIST));

    // Kill Grizzly Bears -> returns via persist with one -1/-1 counter (1/1).
    lk::float(&mut engine, P0, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut engine, P0, index::SHOCK, &[bears], &[]);
    let returned = lk::obj(&engine, P0, index::GRIZZLY_BEARS);
    assert_eq!(counters_on(&engine, returned, CounterKind::M1M1), 1);
    assert_eq!(pt(&engine, returned), (1, 1));

    // Grant persist again while it has a -1/-1 counter, then kill it -> stays
    // in graveyard because persist does not trigger with a -1/-1 counter.
    lk::float(&mut engine, P0, &[(ManaColor::Black, 2)]);
    lk::cast_at(&mut engine, P0, cauldron_haze(), &[returned], &[]);
    assert!(keywords(&engine, returned).contains(KeywordSet::PERSIST));
    lk::float(&mut engine, P0, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut engine, P0, index::SHOCK, &[returned], &[]);
    assert!(on_battlefield(&engine, P0, index::GRIZZLY_BEARS).is_none());
    assert!(in_graveyard(&engine, P0, index::GRIZZLY_BEARS).is_some());

    // Persist wears off on Savannah Lions by the next turn.
    reach_their_main_phase(&mut engine, P1);
    reach_their_main_phase(&mut engine, P0);
    assert!(!keywords(&engine, lions).contains(KeywordSet::PERSIST));
}

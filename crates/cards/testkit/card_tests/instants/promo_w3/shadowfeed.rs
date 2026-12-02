//! `cards/instants/mv_1/shadowfeed.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "7681ea90-be9d-4a43-845e-ba051b438429"
fn shadowfeed() -> CardIndex {
    card_index("7681ea90-be9d-4a43-845e-ba051b438429")
}

/// Shadowfeed (`{B}`): requires a card in a graveyard; exiles that card and
/// gains 3 life.
#[test]
fn shadowfeed_exiles_graveyard_card_and_gains_three_life() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[],
        &[shadowfeed()],
        &[index::GRIZZLY_BEARS],
    );
    lk::float(&mut engine, P0, &[(ManaColor::Black, 1)]);
    assert!(
        !lk::castable(&engine, P0, shadowfeed()),
        "uncastable when no graveyard has a card"
    );

    let dead_bears = hand_to_graveyard(&mut engine, P1, index::GRIZZLY_BEARS);
    assert!(lk::castable(&engine, P0, shadowfeed()));

    lk::cast_at(&mut engine, P0, shadowfeed(), &[dead_bears], &[]);
    assert_eq!(lk::zone_of(&engine, dead_bears), Zone::Exile);
    assert_eq!(lk::life(&engine, P0), 23);
}

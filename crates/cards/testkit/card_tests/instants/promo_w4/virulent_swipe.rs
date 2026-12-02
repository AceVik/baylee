//! `cards/instants/mv_1/virulent_swipe.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "77f53f6a-36ab-43d1-b547-4578fd724864"
fn virulent_swipe() -> CardIndex {
    card_index("77f53f6a-36ab-43d1-b547-4578fd724864")
}

/// Virulent Swipe (`{B}`, Rebound): gives target creature +2/+0 and deathtouch
/// until end of turn, exiles itself when cast from hand, and rebounds for free
/// on your next upkeep before resolving to the graveyard.
#[test]
fn virulent_swipe_pumps_grants_deathtouch_and_rebounds_next_upkeep() {
    let mut engine = lk::game(
        SEED,
        &[index::GRIZZLY_BEARS],
        &[],
        &[virulent_swipe()],
        &[],
    );
    let bears = lk::obj(&engine, P0, index::GRIZZLY_BEARS);
    let spell_id = in_hand(&engine, P0, virulent_swipe()).expect("in hand");

    // Cast from hand -> 4/2 with deathtouch until end of turn, exiled by Rebound.
    lk::float(&mut engine, P0, &[(ManaColor::Black, 1)]);
    lk::cast_at(&mut engine, P0, virulent_swipe(), &[bears], &[]);
    assert_eq!(pt(&engine, bears), (4, 2));
    assert!(keywords(&engine, bears).contains(KeywordSet::DEATHTOUCH));
    assert_eq!(lk::zone_of(&engine, spell_id), Zone::Exile);

    // Effect wears off on P1's turn.
    reach_their_main_phase(&mut engine, P1);
    assert_eq!(pt(&engine, bears), (2, 2));
    assert!(!keywords(&engine, bears).contains(KeywordSet::DEATHTOUCH));

    // At P0's next upkeep, Rebound casts it from exile for free.
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    lk::aim(&mut engine, &[bears], &[]);
    lk::settle(&mut engine);

    assert_eq!(pt(&engine, bears), (4, 2));
    assert!(keywords(&engine, bears).contains(KeywordSet::DEATHTOUCH));
    assert_eq!(
        lk::zone_of(&engine, spell_id),
        Zone::Graveyard,
        "rebounded cast from exile resolves to graveyard"
    );
}

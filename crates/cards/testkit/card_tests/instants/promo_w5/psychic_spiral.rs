//! `sets/2012/src/rtr/psychic_spiral.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

fn psychic_spiral() -> CardIndex {
    card_index("5f928e54-3027-4f2f-9fef-d63b9ca416aa")
}

/// Psychic Spiral (`5f928e54-3027-4f2f-9fef-d63b9ca416aa`) — {4}{U} Instant:
/// "Shuffle all cards from your graveyard into your library. Target player mills that many
/// cards."
#[test]
fn psychic_spiral_shuffles_graveyard_into_library_and_mills_target_equal_amount() {
    let mut e = lk::game(
        SEED,
        &[],
        &[],
        &[psychic_spiral(), index::SHOCK, index::OPT, index::GRIZZLY_BEARS],
        &[],
    );
    let c1 = hand_to_graveyard(&mut e, P0, index::SHOCK);
    let c2 = hand_to_graveyard(&mut e, P0, index::OPT);
    let c3 = hand_to_graveyard(&mut e, P0, index::GRIZZLY_BEARS);

    let p0_lib_before = e.state().zones.list(ZoneLocation::Library(P0)).len();
    let p1_lib_before = e.state().zones.list(ZoneLocation::Library(P1)).len();
    let p1_gy_before = e.state().zones.list(ZoneLocation::Graveyard(P1)).len();

    lk::float(&mut e, P0, &[(ManaColor::Blue, 5)]);
    lk::cast_at(&mut e, P0, psychic_spiral(), &[], &[P1]);

    for id in [c1, c2, c3] {
        assert_eq!(lk::zone_of(&e, id), Zone::Library, "graveyard card shuffled into library");
    }
    assert_eq!(
        e.state().zones.list(ZoneLocation::Graveyard(P0)).len(),
        1,
        "only Psychic Spiral itself finishes in P0's graveyard"
    );
    assert_eq!(e.state().zones.list(ZoneLocation::Library(P0)).len(), p0_lib_before + 3);
    assert_eq!(e.state().zones.list(ZoneLocation::Library(P1)).len(), p1_lib_before - 3);
    assert_eq!(e.state().zones.list(ZoneLocation::Graveyard(P1)).len(), p1_gy_before + 3);
}

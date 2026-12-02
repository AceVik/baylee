//! `cards/2005/src/bok/vital_surge.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

// oracle_id = "e19c0205-67e3-4e44-995b-751e18fdaafd"
fn vital_surge() -> CardIndex {
    card_index("e19c0205-67e3-4e44-995b-751e18fdaafd")
}

/// Vital Surge ({1}{G}, Splice onto Arcane {1}{G}): splices onto an Arcane
/// spell to gain 3 life while staying in hand, then casts directly to gain 3
/// more life.
#[test]
fn vital_surge_splices_and_casts_to_gain_life() {
    let mut engine = lk::game(SEED, &[], &[], &[vital_surge(), index::ETHEREAL_HAZE], &[]);
    let surge = in_hand(&engine, P0, vital_surge()).expect("Vital Surge in hand");

    // Splice Vital Surge ({1}{G}) onto Ethereal Haze ({W}).
    lk::float(
        &mut engine,
        P0,
        &[
            (ManaColor::White, 1),
            (ManaColor::Green, 1),
            (ManaColor::Colorless, 1),
        ],
    );
    splice_onto_arcane(&mut engine, P0, index::ETHEREAL_HAZE, surge);
    lk::settle(&mut engine);

    assert_eq!(
        lk::life(&engine, P0),
        23,
        "spliced Vital Surge gained 3 life"
    );
    assert_eq!(lk::zone_of(&engine, surge), Zone::Hand);

    // Cast Vital Surge directly for {1}{G}.
    lk::float(
        &mut engine,
        P0,
        &[(ManaColor::Green, 1), (ManaColor::Colorless, 1)],
    );
    cast_with_floating(&mut engine, P0, vital_surge());
    lk::settle(&mut engine);

    assert_eq!(
        lk::life(&engine, P0),
        26,
        "direct Vital Surge gained 3 more life"
    );
    assert_eq!(lk::zone_of(&engine, surge), Zone::Graveyard);
}

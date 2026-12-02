//! `cards/2004/src/pal04/glacial_ray.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

// oracle_id = "e65a8ab8-84a7-4fe2-b009-ceb87bec6b4e"
fn glacial_ray() -> CardIndex {
    card_index("e65a8ab8-84a7-4fe2-b009-ceb87bec6b4e")
}

/// Glacial Ray ({1}{R}, Splice onto Arcane {1}{R}): splices onto an Arcane
/// spell to deal 2 damage while remaining in hand, then can still be cast
/// directly for 2 damage to a creature.
#[test]
fn glacial_ray_splices_onto_arcane_and_casts_normally() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[index::GRIZZLY_BEARS],
        &[glacial_ray(), index::ETHEREAL_HAZE],
        &[],
    );
    let bears = lk::obj(&engine, P1, index::GRIZZLY_BEARS);
    let ray = in_hand(&engine, P0, glacial_ray()).expect("Glacial Ray in hand");

    // Splice onto Ethereal Haze ({W} + {1}{R}) targeting P1.
    lk::float(
        &mut engine,
        P0,
        &[
            (ManaColor::White, 1),
            (ManaColor::Red, 1),
            (ManaColor::Colorless, 1),
        ],
    );
    splice_onto_arcane(&mut engine, P0, index::ETHEREAL_HAZE, ray);
    lk::aim(&mut engine, &[], &[P1]);
    lk::settle(&mut engine);

    assert_eq!(
        lk::life(&engine, P1),
        18,
        "spliced Glacial Ray dealt 2 to P1"
    );
    assert_eq!(
        lk::zone_of(&engine, ray),
        Zone::Hand,
        "spliced Glacial Ray stayed in hand"
    );

    // Cast Glacial Ray directly targeting P1's 2/2 Grizzly Bears.
    lk::float(
        &mut engine,
        P0,
        &[(ManaColor::Red, 1), (ManaColor::Colorless, 1)],
    );
    lk::cast_at(&mut engine, P0, glacial_ray(), &[bears], &[]);

    assert_eq!(lk::zone_of(&engine, bears), Zone::Graveyard);
    assert_eq!(lk::zone_of(&engine, ray), Zone::Graveyard);
}

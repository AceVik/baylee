//! `cards/2004/src/chk/wear_away.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

// oracle_id = "be7cd599-12b6-43b6-a22a-8a8f7dd1ecd2"
fn wear_away() -> CardIndex {
    card_index("be7cd599-12b6-43b6-a22a-8a8f7dd1ecd2")
}

/// Wear Away ({G}{G}, Splice onto Arcane {3}{G}): splices onto an Arcane spell
/// to destroy target artifact while staying in hand, then casts directly to
/// destroy target enchantment (never targeting plain creatures).
#[test]
fn wear_away_splices_for_artifact_then_casts_for_enchantment() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[
            index::SOL_RING,
            index::GLORIOUS_ANTHEM,
            index::GRIZZLY_BEARS,
        ],
        &[wear_away(), index::ETHEREAL_HAZE],
        &[],
    );
    let ring = lk::obj(&engine, P1, index::SOL_RING);
    let anthem = lk::obj(&engine, P1, index::GLORIOUS_ANTHEM);
    let bears = lk::obj(&engine, P1, index::GRIZZLY_BEARS);
    let wear = in_hand(&engine, P0, wear_away()).expect("Wear Away in hand");

    // Splice Wear Away ({3}{G}) onto Ethereal Haze ({W}).
    lk::float(
        &mut engine,
        P0,
        &[
            (ManaColor::White, 1),
            (ManaColor::Green, 1),
            (ManaColor::Colorless, 3),
        ],
    );
    splice_onto_arcane(&mut engine, P0, index::ETHEREAL_HAZE, wear);
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected spliced target choice, got {:?}", engine.pending());
    };
    assert!(options.contains(&ring) && options.contains(&anthem));
    assert!(
        !options.contains(&bears),
        "creature is not artifact or enchantment"
    );
    lk::aim(&mut engine, &[ring], &[]);
    lk::settle(&mut engine);

    assert_eq!(lk::zone_of(&engine, ring), Zone::Graveyard);
    assert_eq!(lk::zone_of(&engine, wear), Zone::Hand);

    // Cast Wear Away directly ({G}{G}) to destroy Glorious Anthem.
    lk::float(&mut engine, P0, &[(ManaColor::Green, 2)]);
    lk::cast_at(&mut engine, P0, wear_away(), &[anthem], &[]);

    assert_eq!(lk::zone_of(&engine, anthem), Zone::Graveyard);
    assert_eq!(lk::zone_of(&engine, wear), Zone::Graveyard);
}

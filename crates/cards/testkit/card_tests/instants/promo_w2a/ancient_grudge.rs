//! `cards/2006/src/tsp/ancient_grudge.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

// oracle_id = "306593b0-6ea8-476f-a3f2-e17876c1bab4"
fn ancient_grudge() -> CardIndex {
    card_index("306593b0-6ea8-476f-a3f2-e17876c1bab4")
}

/// Ancient Grudge ({1}{R}, Flashback {G}): destroys target artifact from hand
/// (ignoring non-artifact creatures), then flashes back from graveyard for {G}
/// to destroy a second artifact and exiles itself.
#[test]
fn ancient_grudge_destroys_artifact_from_hand_and_via_flashback() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[index::SOL_RING, index::ORNITHOPTER, index::GRIZZLY_BEARS],
        &[ancient_grudge()],
        &[],
    );
    let ring = lk::obj(&engine, P1, index::SOL_RING);
    let thopter = lk::obj(&engine, P1, index::ORNITHOPTER);
    let bears = lk::obj(&engine, P1, index::GRIZZLY_BEARS);
    let grudge = in_hand(&engine, P0, ancient_grudge()).expect("Ancient Grudge in hand");

    lk::float(
        &mut engine,
        P0,
        &[(ManaColor::Red, 1), (ManaColor::Colorless, 1)],
    );
    cast_with_floating(&mut engine, P0, ancient_grudge());
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!(
            "expected artifact target choice, got {:?}",
            engine.pending()
        );
    };
    assert!(options.contains(&ring) && options.contains(&thopter));
    assert!(!options.contains(&bears), "creature is not an artifact");
    lk::aim(&mut engine, &[ring], &[]);
    lk::settle(&mut engine);

    assert_eq!(lk::zone_of(&engine, ring), Zone::Graveyard);
    assert_eq!(lk::zone_of(&engine, grudge), Zone::Graveyard);
    assert_eq!(lk::zone_of(&engine, thopter), Zone::Battlefield);

    // Flashback for {G} destroys the second artifact and exiles Ancient Grudge.
    lk::float(&mut engine, P0, &[(ManaColor::Green, 1)]);
    cast_flashback(&mut engine, P0, grudge);
    lk::aim(&mut engine, &[thopter], &[]);
    lk::settle(&mut engine);

    assert_eq!(lk::zone_of(&engine, thopter), Zone::Graveyard);
    assert!(is_exiled(&engine, grudge), "flashback exiles on resolution");
}

//! `cards/instants/mv_5/rootgrapple.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "d6cd8c51-dd5b-4037-b6ae-1776e3743338"
fn rootgrapple() -> CardIndex {
    card_index("d6cd8c51-dd5b-4037-b6ae-1776e3743338")
}

/// Rootgrapple (`{4}{G}`): targets only a noncreature permanent and destroys
/// it, drawing a card if and only if you control a Treefolk.
#[test]
fn rootgrapple_destroys_noncreature_and_draws_only_with_treefolk() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[index::SOL_RING, index::FOREST, index::GRIZZLY_BEARS],
        &[rootgrapple(), rootgrapple(), index::HEARTWOOD_TREEFOLK],
        &[],
    );
    let ring = lk::obj(&engine, P1, index::SOL_RING);
    let p1_forest = lk::obj(&engine, P1, index::FOREST);
    let bears = lk::obj(&engine, P1, index::GRIZZLY_BEARS);
    let lib_before = library_size(&engine, P0);

    // Without a Treefolk: excludes creature Bears, destroys Sol Ring, no draw.
    lk::float(&mut engine, P0, &[(ManaColor::Green, 5)]);
    cast_with_floating(&mut engine, P0, rootgrapple());
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected target choice, got {:?}", engine.pending());
    };
    assert!(options.contains(&ring));
    assert!(options.contains(&p1_forest));
    assert!(
        !options.contains(&bears),
        "creature Grizzly Bears is not a legal target"
    );
    lk::aim(&mut engine, &[ring], &[]);
    lk::settle(&mut engine);

    assert_eq!(lk::zone_of(&engine, ring), Zone::Graveyard);
    assert_eq!(
        library_size(&engine, P0),
        lib_before,
        "no draw without Treefolk"
    );

    // Deploy Heartwood Treefolk, then cast second Rootgrapple on P1's Forest.
    lk::float(&mut engine, P0, &[(ManaColor::Green, 4)]);
    cast_with_floating(&mut engine, P0, index::HEARTWOOD_TREEFOLK);
    lk::settle(&mut engine);

    lk::float(&mut engine, P0, &[(ManaColor::Green, 5)]);
    lk::cast_at(&mut engine, P0, rootgrapple(), &[p1_forest], &[]);
    assert_eq!(lk::zone_of(&engine, p1_forest), Zone::Graveyard);
    assert_eq!(
        library_size(&engine, P0),
        lib_before - 1,
        "drew 1 card because P0 controls a Treefolk"
    );
}

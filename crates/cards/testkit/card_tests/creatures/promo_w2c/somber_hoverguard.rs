//! `cards/creatures/mrd/somber_hoverguard.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn somber_hoverguard() -> CardIndex {
    card_index("3c88108e-d983-427a-9b85-b9cdd2d5083b")
}

/// Somber Hoverguard ({5}{U} 3/2 Drone):
/// "Affinity for artifacts"
/// "Flying"
#[test]
fn somber_hoverguard_affinity_reduces_cost_by_controlled_artifacts_and_flies() {
    let mut e = lk::game(
        SEED,
        &[sol_ring(), index::DARKSTEEL_INGOT, index::BONESPLITTER],
        &[index::DARKSTEEL_INGOT],
        &[somber_hoverguard()],
        &[],
    );

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Blue, 1), (ManaColor::Colorless, 1)],
    );
    assert!(
        !lk::castable(&e, lk::P0, somber_hoverguard()),
        "only three controlled artifacts reduce {{5}}{{U}} to {{2}}{{U}}, not {{1}}{{U}}"
    );

    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 1)]);
    assert!(lk::castable(&e, lk::P0, somber_hoverguard()));
    cast_with_floating(&mut e, lk::P0, somber_hoverguard());
    lk::settle(&mut e);

    let guard = lk::obj(&e, lk::P0, somber_hoverguard());
    assert_eq!(pt(&e, guard), (3, 2));
    assert!(keywords(&e, guard).contains(KeywordSet::FLYING));
}

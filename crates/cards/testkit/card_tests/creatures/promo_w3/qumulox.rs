//! `cards/creatures/promo_w3/qumulox.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn qumulox() -> CardIndex {
    card_index("cec11318-4578-4c66-a9be-1704df0c296c")
}

/// Qumulox ({6}{U}{U} 5/4 Flying Beast):
/// "Affinity for artifacts (This spell costs {1} less to cast for each artifact
/// you control.)"
#[test]
fn qumulox_affinity_reduces_generic_cost_by_artifacts_you_control_only() {
    let mut e = lk::game(
        SEED,
        &[ornithopter(), ornithopter(), sol_ring(), fellwar_stone()],
        &[ornithopter(), ornithopter()],
        &[qumulox()],
        &[],
    );

    // 4 artifacts you control reduce {6}{U}{U} to {2}{U}{U}; opponent's 2 do not count.
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Colorless, 1), (ManaColor::Blue, 2)],
    );
    assert!(
        !lk::castable(&e, lk::P0, qumulox()),
        "opponent's artifacts do not reduce Qumulox's cost"
    );

    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 1)]);
    assert!(lk::castable(&e, lk::P0, qumulox()));
    cast_with_floating(&mut e, lk::P0, qumulox());
    lk::settle(&mut e);

    let qum = lk::obj(&e, lk::P0, qumulox());
    assert_eq!(pt(&e, qum), (5, 4));
    assert!(keywords(&e, qum).contains(KeywordSet::FLYING));
    assert_eq!(lk::pool_total(&e, lk::P0), 0);
}

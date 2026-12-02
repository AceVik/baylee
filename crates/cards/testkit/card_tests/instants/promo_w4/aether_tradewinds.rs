//! `cards/instants/mv_3/aether_tradewinds.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "3a0dd318-9523-4740-b0aa-a911032e3851"
fn aether_tradewinds() -> CardIndex {
    card_index("3a0dd318-9523-4740-b0aa-a911032e3851")
}

/// Aether Tradewinds (`{2}{U}`): requires both a permanent you control and a
/// permanent you don't control, returning both to their owners' hands.
#[test]
fn aether_tradewinds_bounces_one_controlled_and_one_opponent_permanent() {
    let mut engine = lk::game(
        SEED,
        &[index::SOL_RING],
        &[index::FOREST, index::GRIZZLY_BEARS],
        &[aether_tradewinds()],
        &[],
    );
    let my_ring = lk::obj(&engine, P0, index::SOL_RING);
    let opp_bears = lk::obj(&engine, P1, index::GRIZZLY_BEARS);
    let opp_forest = lk::obj(&engine, P1, index::FOREST);

    lk::float(&mut engine, P0, &[(ManaColor::Blue, 3)]);
    cast_with_floating(&mut engine, P0, aether_tradewinds());

    // First target: permanent you control.
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected first target prompt, got {:?}", engine.pending());
    };
    assert_eq!(
        options,
        vec![my_ring],
        "first target must be controlled by you"
    );
    lk::aim(&mut engine, &[my_ring], &[]);

    // Second target: permanent you don't control.
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected second target prompt, got {:?}", engine.pending());
    };
    assert!(options.contains(&opp_bears));
    assert!(options.contains(&opp_forest));
    assert!(!options.contains(&my_ring));
    lk::aim(&mut engine, &[opp_bears], &[]);
    lk::settle(&mut engine);

    assert_eq!(lk::zone_of(&engine, my_ring), Zone::Hand);
    assert_eq!(lk::zone_of(&engine, opp_bears), Zone::Hand);
    assert_eq!(lk::zone_of(&engine, opp_forest), Zone::Battlefield);
}

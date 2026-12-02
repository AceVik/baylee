//! `cards/instants/mv_2/deprive.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "1065eceb-9150-4ea4-bd6d-acaabda14e00"
fn deprive() -> CardIndex {
    card_index("1065eceb-9150-4ea4-bd6d-acaabda14e00")
}

/// Deprive (`{U}{U}`): uncastable without a land you control to return; bounces
/// a land you control as an additional cost and counters target spell.
#[test]
fn deprive_returns_controlled_land_as_cost_and_counters_target_spell() {
    let mut engine = lk::game(
        SEED,
        &[index::ISLAND, index::FOREST, index::GRIZZLY_BEARS],
        &[index::MOUNTAIN],
        &[deprive()],
        &[index::SHOCK],
    );
    let my_island = lk::obj(&engine, P0, index::ISLAND);
    let my_forest = lk::obj(&engine, P0, index::FOREST);
    let my_bears = lk::obj(&engine, P0, index::GRIZZLY_BEARS);
    let opp_mtn = lk::obj(&engine, P1, index::MOUNTAIN);

    reach_their_main_phase(&mut engine, P1);
    lk::float(&mut engine, P1, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut engine, P1, index::SHOCK);
    lk::aim(&mut engine, &[], &[P0]);
    let shock_id = on_stack(&engine, index::SHOCK).expect("Shock on stack");
    lk::pass_once(&mut engine);

    lk::float(&mut engine, P0, &[(ManaColor::Blue, 2)]);
    cast_with_floating(&mut engine, P0, deprive());
    lk::aim(&mut engine, &[shock_id], &[]);

    let Pending::ChooseCards { options, .. } = engine.pending().clone() else {
        panic!(
            "expected land bounce cost prompt, got {:?}",
            engine.pending()
        );
    };
    assert!(options.contains(&my_island));
    assert!(options.contains(&my_forest));
    assert!(!options.contains(&my_bears), "nonland excluded");
    assert!(!options.contains(&opp_mtn), "opponent's land excluded");
    engine
        .apply(
            P0,
            PlayerAction::ChooseObjects {
                objects: vec![my_island],
            },
        )
        .unwrap();
    lk::settle(&mut engine);

    assert_eq!(lk::zone_of(&engine, my_island), Zone::Hand);
    assert_eq!(lk::zone_of(&engine, shock_id), Zone::Graveyard);
    assert_eq!(lk::life(&engine, P0), 20);
}

/// Deprive (`{U}{U}`): cannot be cast if you control no lands.
#[test]
fn deprive_requires_a_land_you_control() {
    let mut engine = lk::game(SEED, &[], &[index::MOUNTAIN], &[deprive()], &[index::SHOCK]);
    reach_their_main_phase(&mut engine, P1);
    lk::float(&mut engine, P1, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut engine, P1, index::SHOCK);
    lk::aim(&mut engine, &[], &[P0]);
    lk::pass_once(&mut engine);

    lk::float(&mut engine, P0, &[(ManaColor::Blue, 2)]);
    assert!(
        !lk::castable(&engine, P0, deprive()),
        "cannot cast Deprive with zero lands on your battlefield"
    );
}

//! `cards/instants/mv_1/shard_volley.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "3d19ab38-fb32-4f2b-b68c-28db4a6864c6"
fn shard_volley() -> CardIndex {
    card_index("3d19ab38-fb32-4f2b-b68c-28db4a6864c6")
}

/// Shard Volley (`{R}`): uncastable without a land to sacrifice.
#[test]
fn shard_volley_requires_a_land_to_sacrifice() {
    let mut engine = lk::game(
        SEED,
        &[index::GRIZZLY_BEARS],
        &[index::FOREST],
        &[shard_volley()],
        &[],
    );
    lk::float(&mut engine, P0, &[(ManaColor::Red, 1)]);
    assert!(
        !lk::castable(&engine, P0, shard_volley()),
        "cannot cast Shard Volley while controlling no lands"
    );
}

/// Shard Volley (`{R}`): sacrificing a controlled land as an additional cost
/// offers only lands you control and deals 3 damage to any target.
#[test]
fn shard_volley_sacrifices_controlled_land_and_deals_three_damage() {
    let mut engine = lk::game(
        SEED,
        &[index::MOUNTAIN, index::FOREST, index::GRIZZLY_BEARS],
        &[index::FOREST],
        &[shard_volley()],
        &[],
    );
    let mtn = lk::obj(&engine, P0, index::MOUNTAIN);
    let my_forest = lk::obj(&engine, P0, index::FOREST);
    let bears = lk::obj(&engine, P0, index::GRIZZLY_BEARS);
    let opp_forest = lk::obj(&engine, P1, index::FOREST);

    lk::float(&mut engine, P0, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut engine, P0, shard_volley());
    lk::aim(&mut engine, &[], &[P1]);

    let Pending::ChooseCards {
        options,
        prompt: ChoicePrompt::CostSacrifice,
        ..
    } = engine.pending().clone()
    else {
        panic!("expected land sacrifice prompt, got {:?}", engine.pending());
    };
    assert!(options.contains(&mtn));
    assert!(options.contains(&my_forest));
    assert!(!options.contains(&bears), "nonland creature cannot be sacrificed");
    assert!(
        !options.contains(&opp_forest),
        "opponent's land cannot be sacrificed"
    );
    engine
        .apply(
            P0,
            PlayerAction::ChooseObjects {
                objects: vec![mtn],
            },
        )
        .unwrap();
    lk::settle(&mut engine);

    assert_eq!(lk::zone_of(&engine, mtn), Zone::Graveyard);
    assert_eq!(lk::zone_of(&engine, my_forest), Zone::Battlefield);
    assert_eq!(lk::life(&engine, P1), 17);
}

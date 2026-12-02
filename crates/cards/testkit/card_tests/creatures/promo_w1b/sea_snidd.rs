//! `crates/cards/sets/2001/src/pls/sea_snidd.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::subtypes;

fn sea_snidd() -> CardIndex {
    card_index("c5fdcbc9-e7da-4a88-95cf-c526f10ad96e")
}

/// Sea Snidd ({4}{U} 3/3 Beast):
/// "{T}: Target land becomes the basic land type of your choice until end of turn."
#[test]
fn sea_snidd_changes_target_lands_basic_land_type_until_eot() {
    let mut e = lk::game(SEED, &[sea_snidd(), forest()], &[island()], &[], &[]);
    let snidd = lk::obj(&e, lk::P0, sea_snidd());
    let my_forest = lk::obj(&e, lk::P0, forest());
    let opp_island = lk::obj(&e, lk::P1, island());

    activate(&mut e, lk::P0, sea_snidd(), 0);
    lk::aim(&mut e, &[opp_island], &[]);
    assert!(lk::tapped(&e, snidd));

    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseSubtype { .. })
    });
    let Pending::ChooseSubtype { player, options } = e.pending().clone() else {
        unreachable!()
    };
    assert_eq!(player, lk::P0);
    assert_eq!(options.len(), 5);
    assert!(options.contains(&subtypes::land::MOUNTAIN));
    e.apply(
        lk::P0,
        PlayerAction::ChooseSubtype(subtypes::land::MOUNTAIN),
    )
    .unwrap();
    lk::settle(&mut e);

    let changed = e
        .state()
        .object(opp_island)
        .unwrap()
        .characteristics()
        .subtypes;
    assert!(changed.contains(subtypes::land::MOUNTAIN));
    assert!(!changed.contains(subtypes::land::ISLAND));
    assert!(
        e.state()
            .object(my_forest)
            .unwrap()
            .characteristics()
            .subtypes
            .contains(subtypes::land::FOREST)
    );

    // Opponent's Island now produces Red mana instead of Blue this turn.
    lk::pass_once(&mut e);
    e.apply(
        lk::P1,
        PlayerAction::ActivateManaAbility { source: opp_island },
    )
    .unwrap();
    assert_eq!(lk::pool_of(&e, lk::P1, ManaColor::Red), 1);
    assert_eq!(lk::pool_of(&e, lk::P1, ManaColor::Blue), 0);

    // Reverts at end of turn.
    reach_their_main_phase(&mut e, lk::P1);
    let reverted = e
        .state()
        .object(opp_island)
        .unwrap()
        .characteristics()
        .subtypes;
    assert!(reverted.contains(subtypes::land::ISLAND));
    assert!(!reverted.contains(subtypes::land::MOUNTAIN));
}

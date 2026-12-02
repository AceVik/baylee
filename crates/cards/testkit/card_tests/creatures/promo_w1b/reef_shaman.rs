//! `crates/cards/sets/2001/src/apc/reef_shaman.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::subtypes;

fn reef_shaman() -> CardIndex {
    card_index("4ad870b2-133c-4229-84a8-f91e4c62fcd0")
}

/// Reef Shaman ({U} 0/2 Merfolk Shaman):
/// "{T}: Target land becomes the basic land type of your choice until end of turn."
#[test]
fn reef_shaman_changes_target_lands_basic_land_type_until_eot() {
    let mut e = lk::game(SEED, &[reef_shaman(), forest(), plains()], &[], &[], &[]);
    let shaman = lk::obj(&e, lk::P0, reef_shaman());
    let target_land = lk::obj(&e, lk::P0, forest());
    let untouched = lk::obj(&e, lk::P0, plains());

    assert!(
        e.state()
            .object(target_land)
            .unwrap()
            .characteristics()
            .subtypes
            .contains(subtypes::land::FOREST)
    );

    activate(&mut e, lk::P0, reef_shaman(), 0);
    lk::aim(&mut e, &[target_land], &[]);
    assert!(lk::tapped(&e, shaman));

    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseSubtype { .. })
    });
    let Pending::ChooseSubtype { player, options } = e.pending().clone() else {
        unreachable!()
    };
    assert_eq!(player, lk::P0);
    assert_eq!(options.len(), 5, "all five basic land types are offered");
    assert!(options.contains(&subtypes::land::ISLAND));
    e.apply(lk::P0, PlayerAction::ChooseSubtype(subtypes::land::ISLAND))
        .unwrap();
    lk::settle(&mut e);

    let after = e
        .state()
        .object(target_land)
        .unwrap()
        .characteristics()
        .subtypes;
    assert!(after.contains(subtypes::land::ISLAND));
    assert!(
        !after.contains(subtypes::land::FOREST),
        "replaces previous basic land subtype"
    );
    assert!(
        e.state()
            .object(untouched)
            .unwrap()
            .characteristics()
            .subtypes
            .contains(subtypes::land::PLAINS)
    );

    // The changed land now taps for blue mana instead of green.
    e.apply(
        lk::P0,
        PlayerAction::ActivateManaAbility {
            source: target_land,
        },
    )
    .unwrap();
    assert_eq!(lk::pool_of(&e, lk::P0, ManaColor::Blue), 1);
    assert_eq!(lk::pool_of(&e, lk::P0, ManaColor::Green), 0);

    // Reverts at end of turn.
    reach_their_main_phase(&mut e, lk::P1);
    let reverted = e
        .state()
        .object(target_land)
        .unwrap()
        .characteristics()
        .subtypes;
    assert!(reverted.contains(subtypes::land::FOREST));
    assert!(!reverted.contains(subtypes::land::ISLAND));
}

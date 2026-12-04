//! Borborygmos and Fblthp draw before counting the lands discarded this way.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

#[test]
fn borborygmos_and_fblthp_deal_twice_the_number_of_lands_discarded() {
    let card = card_index("22d9eef5-0f86-4d1a-bde0-65b990d4be75");
    let mut engine = lk::game(
        SEED,
        &[],
        &[index::HILL_GIANT],
        &[card, plains(), island(), index::LIGHTNING_BOLT],
        &[],
    );
    let giant = lk::obj(&engine, lk::P1, index::HILL_GIANT);
    let land_a = in_hand(&engine, lk::P0, plains()).unwrap();
    let land_b = in_hand(&engine, lk::P0, island()).unwrap();
    let nonland = in_hand(&engine, lk::P0, index::LIGHTNING_BOLT).unwrap();
    let original_hand = engine
        .state()
        .zones
        .list(ZoneLocation::Hand(lk::P0))
        .clone();
    lk::float(
        &mut engine,
        lk::P0,
        &[
            (ManaColor::Green, 3),
            (ManaColor::Blue, 1),
            (ManaColor::Red, 1),
        ],
    );
    cast_with_floating(&mut engine, lk::P0, card);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards {
        player, options, ..
    } = engine.pending().clone()
    else {
        unreachable!();
    };
    let drawn = *options
        .iter()
        .find(|id| !original_hand.contains(id))
        .expect("the trigger drew a land");
    assert_eq!(player, lk::P0);
    assert!(options.contains(&land_a) && options.contains(&land_b) && options.contains(&drawn));
    assert!(!options.contains(&nonland));
    engine
        .apply(
            lk::P0,
            PlayerAction::ChooseObjects {
                objects: vec![land_a, land_b],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    let Pending::ChooseTargets {
        player,
        options,
        min,
        max,
        ..
    } = engine.pending().clone()
    else {
        unreachable!();
    };
    assert_eq!((player, min, max), (lk::P0, 1, 1));
    assert!(options.contains(&giant));
    engine
        .apply(
            lk::P0,
            PlayerAction::ChooseTargets {
                objects: vec![giant],
                players: vec![],
            },
        )
        .unwrap();
    lk::settle(&mut engine);
    assert!(
        engine
            .state()
            .zones
            .list(ZoneLocation::Graveyard(lk::P1))
            .contains(&giant)
    );
    assert!(
        engine
            .state()
            .zones
            .list(ZoneLocation::Hand(lk::P0))
            .contains(&drawn)
    );
}

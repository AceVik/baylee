//! Miasma Demon's reflexive ability uses the actual number discarded.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn demon() -> CardIndex {
    card_index("b1df6475-e1e8-4ef3-a7b2-919d5f121c57")
}

#[test]
fn miasma_demon_can_affect_creatures_of_both_players_up_to_the_discard_count() {
    let mut engine = lk::game(
        SEED,
        &[index::GRIZZLY_BEARS, index::LLANOWAR_ELVES],
        &[index::GRAY_OGRE],
        &[demon(), forest(), index::LIGHTNING_BOLT],
        &[],
    );
    let bears = lk::obj(&engine, lk::P0, index::GRIZZLY_BEARS);
    let elves = lk::obj(&engine, lk::P0, index::LLANOWAR_ELVES);
    let ogre = lk::obj(&engine, lk::P1, index::GRAY_OGRE);
    let land = in_hand(&engine, lk::P0, forest()).unwrap();
    let spell = in_hand(&engine, lk::P0, index::LIGHTNING_BOLT).unwrap();
    lk::float(&mut engine, lk::P0, &[(ManaColor::Black, 6)]);
    cast_with_floating(&mut engine, lk::P0, demon());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards {
        player, options, ..
    } = engine.pending().clone()
    else {
        unreachable!();
    };
    assert_eq!(player, lk::P0);
    assert!(options.contains(&land) && options.contains(&spell));
    engine
        .apply(
            lk::P0,
            PlayerAction::ChooseObjects {
                objects: vec![land, spell],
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
    assert_eq!((player, min, max), (lk::P0, 0, 2));
    assert!(options.contains(&bears) && options.contains(&ogre) && options.contains(&elves));
    assert!(
        engine
            .apply(
                lk::P0,
                PlayerAction::ChooseTargets {
                    objects: vec![bears, ogre, elves],
                    players: vec![],
                },
            )
            .is_err()
    );
    engine
        .apply(
            lk::P0,
            PlayerAction::ChooseTargets {
                objects: vec![bears, ogre],
                players: vec![],
            },
        )
        .unwrap();
    lk::settle(&mut engine);
    assert!(
        engine
            .state()
            .zones
            .list(ZoneLocation::Graveyard(lk::P0))
            .contains(&bears)
    );
    assert!(
        engine
            .state()
            .zones
            .list(ZoneLocation::Graveyard(lk::P1))
            .contains(&ogre)
    );
    assert_eq!(
        engine.state().object(elves).unwrap().zone,
        Zone::Battlefield
    );
}

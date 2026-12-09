//! `cards/sets/2006/src/tsp/nether_traitor.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn nether_traitor() -> CardIndex {
    card_index("6f16c3ac-a9b8-47e6-b18b-ae37c74d44a0")
}

#[test]
fn nether_traitor_returns_from_graveyard_on_other_death_and_has_shadow_haste() {
    let mut e = lk::game(
        SEED,
        &[
            nether_traitor(),
            index::RAGING_GOBLIN,
            index::CARRION_FEEDER,
        ],
        &[grizzly_bears()],
        &[],
        &[],
    );
    let traitor = lk::obj(&e, lk::P0, nether_traitor());
    let goblin = lk::obj(&e, lk::P0, index::RAGING_GOBLIN);
    let bear = lk::obj(&e, lk::P1, grizzly_bears());

    // Put Nether Traitor into graveyard first.
    activate(&mut e, lk::P0, index::CARRION_FEEDER, 0);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: vec![traitor],
        },
    )
    .unwrap();
    lk::settle(&mut e);
    assert!(in_graveyard(&e, lk::P0, nether_traitor()).is_some());

    // Sacrifice Raging Goblin -> Nether Traitor triggers; pay {B} to return it.
    lk::float(&mut e, lk::P0, &[(ManaColor::Black, 1)]);
    activate(&mut e, lk::P0, index::CARRION_FEEDER, 0);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: vec![goblin],
        },
    )
    .unwrap();
    pass_until(&mut e, |e| {
        matches!(
            e.pending(),
            Pending::YesNo {
                prompt: YesNoPrompt::PayMana { .. },
                ..
            }
        )
    });
    lk::yes_no(&mut e, true);
    lk::settle(&mut e);

    let returned = lk::obj(&e, lk::P0, nether_traitor());
    assert!(keywords(&e, returned).contains(KeywordSet::HASTE));
    assert!(keywords(&e, returned).contains(KeywordSet::SHADOW));
    let offer = lk::attack(&mut e, &[returned]);
    assert!(!lk::may_block(&offer, bear, returned));
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, lk::P1), 19);
}

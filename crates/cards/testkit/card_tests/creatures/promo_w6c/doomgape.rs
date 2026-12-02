//! `cards/sets/2008/src/eve/doomgape.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn doomgape() -> CardIndex {
    card_index("ab94d8f7-f811-436a-9a22-9a12bd929e98")
}

#[test]
fn doomgape_sacrifices_creature_on_upkeep_and_gains_its_toughness() {
    let mut e = lk::game(
        SEED,
        &[doomgape(), index::WALL_OF_ICE],
        &[],
        &[],
        &[],
    );
    let gap = lk::obj(&e, lk::P0, doomgape());
    let wall = lk::obj(&e, lk::P0, index::WALL_OF_ICE);
    assert!(keywords(&e, gap).contains(KeywordSet::TRAMPLE));
    assert_eq!(pt(&e, gap), (10, 10));

    reach_their_main_phase(&mut e, lk::P1);
    pass_until(&mut e, |e| matches!(e.pending(), Pending::ChooseCards { .. }));
    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: vec![wall],
        },
    )
    .unwrap();
    reach_their_main_phase(&mut e, lk::P0);
    assert!(in_graveyard(&e, lk::P0, index::WALL_OF_ICE).is_some());
    assert_eq!(lk::life(&e, lk::P0), 27, "gained Wall of Ice's 7 toughness");

    // Next upkeep: Doomgape is the only creature left, so it sacrifices itself for 10.
    reach_their_main_phase(&mut e, lk::P1);
    pass_until(&mut e, |e| matches!(e.pending(), Pending::ChooseCards { .. }));
    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: vec![gap],
        },
    )
    .unwrap();
    reach_their_main_phase(&mut e, lk::P0);
    assert!(in_graveyard(&e, lk::P0, doomgape()).is_some());
    assert_eq!(lk::life(&e, lk::P0), 37);
}

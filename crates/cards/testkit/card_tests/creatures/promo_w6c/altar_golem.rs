//! `cards/sets/2008/src/eve/altar_golem.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn altar_golem() -> CardIndex {
    card_index("ac143b8e-f993-4989-8833-e26dc9faffa4")
}

#[test]
fn altar_golem_scales_with_creatures_skips_untap_and_untaps_by_tapping_five() {
    let mut e = lk::game(
        SEED,
        &[
            altar_golem(),
            llanowar_elves(),
            llanowar_elves(),
            llanowar_elves(),
            llanowar_elves(),
            llanowar_elves(),
        ],
        &[grizzly_bears()],
        &[],
        &[],
    );
    let golem = lk::obj(&e, lk::P0, altar_golem());
    let bear = lk::obj(&e, lk::P1, grizzly_bears());
    let elves: Vec<ObjectId> = e
        .state()
        .battlefield_view()
        .iter()
        .copied()
        .filter(|id| *id != golem && *id != bear)
        .collect();
    assert_eq!(elves.len(), 5);
    assert!(keywords(&e, golem).contains(KeywordSet::TRAMPLE));
    assert_eq!(pt(&e, golem), (7, 7));

    let _ = lk::attack(&mut e, &[golem]);
    lk::block(&mut e, &[(bear, golem)]);
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, lk::P1), 15);
    assert_eq!(pt(&e, golem), (6, 6), "updates after blocker died");

    reach_their_main_phase(&mut e, lk::P1);
    reach_their_main_phase(&mut e, lk::P0);
    assert!(lk::tapped(&e, golem), "does not untap during untap step");

    activate(&mut e, lk::P0, altar_golem(), 2);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    e.apply(lk::P0, PlayerAction::ChooseObjects { objects: elves })
        .unwrap();
    lk::settle(&mut e);

    assert!(!lk::tapped(&e, golem));
}

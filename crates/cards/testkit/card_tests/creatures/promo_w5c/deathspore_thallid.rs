//! `cards/sets/2006/src/tsp/deathspore_thallid.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_cards_dsl::counters;

fn deathspore_thallid() -> CardIndex {
    card_index("3a2a6904-219a-4d16-b11a-1e0e2826814e")
}

#[test]
fn deathspore_thallid_accumulates_spores_makes_saproling_and_shrinks() {
    let mut e = lk::game(SEED, &[deathspore_thallid()], &[grizzly_bears()], &[], &[]);
    let thallid = lk::obj(&e, lk::P0, deathspore_thallid());
    let bear = lk::obj(&e, lk::P1, grizzly_bears());

    for round in 1..=3 {
        reach_their_main_phase(&mut e, lk::P1);
        reach_their_main_phase(&mut e, lk::P0);
        assert_eq!(counters_on(&e, thallid, counters::SPORE), round);
    }

    activate(&mut e, lk::P0, deathspore_thallid(), 1);
    lk::settle(&mut e);
    assert_eq!(counters_on(&e, thallid, counters::SPORE), 0);

    let saproling = e
        .state()
        .battlefield_view()
        .iter()
        .copied()
        .find(|id| *id != thallid && *id != bear)
        .expect("1/1 green Saproling token created");
    assert_eq!(pt(&e, saproling), (1, 1));

    activate(&mut e, lk::P0, deathspore_thallid(), 2);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    lk::aim(&mut e, &[bear], &[]);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: vec![saproling],
        },
    )
    .unwrap();
    lk::settle(&mut e);

    assert_eq!(pt(&e, bear), (1, 1));
    assert!(on_battlefield(&e, lk::P0, deathspore_thallid()).is_some());
}

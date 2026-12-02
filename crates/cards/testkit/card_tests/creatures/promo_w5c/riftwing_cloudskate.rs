//! `cards/sets/2006/src/tsp/riftwing_cloudskate.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn riftwing_cloudskate() -> CardIndex {
    card_index("ae2e6ffd-fb93-4c47-88e7-e84460eefbe5")
}

#[test]
fn riftwing_cloudskate_suspends_three_bounces_on_etb_and_has_haste() {
    let mut e = lk::game(SEED, &[], &[sol_ring()], &[riftwing_cloudskate()], &[]);
    let card = in_hand(&e, lk::P0, riftwing_cloudskate()).unwrap();
    let ring = lk::obj(&e, lk::P1, sol_ring());

    lk::float(&mut e, lk::P0, &[(ManaColor::Blue, 2)]);
    e.apply(lk::P0, PlayerAction::Suspend { card }).unwrap();
    assert_eq!(counters_on(&e, card, CounterKind::Time), 3);

    for _ in 0..2 {
        reach_their_main_phase(&mut e, lk::P1);
        reach_their_main_phase(&mut e, lk::P0);
    }
    reach_their_main_phase(&mut e, lk::P1);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    lk::aim(&mut e, &[ring], &[]);
    reach_their_main_phase(&mut e, lk::P0);

    let skate = lk::obj(&e, lk::P0, riftwing_cloudskate());
    assert_eq!(pt(&e, skate), (2, 2));
    assert!(keywords(&e, skate).contains(KeywordSet::FLYING));
    assert!(keywords(&e, skate).contains(KeywordSet::HASTE));
    assert!(in_hand(&e, lk::P1, sol_ring()).is_some());

    let _ = lk::attack(&mut e, &[skate]);
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, lk::P1), 18);
}

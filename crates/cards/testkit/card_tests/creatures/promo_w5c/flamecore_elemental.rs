//! `cards/sets/2006/src/tsp/flamecore_elemental.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_engine::turn::Step;

fn flamecore_elemental() -> CardIndex {
    card_index("ad3a649f-1a79-45c7-b761-9d7a26cdd0c1")
}

#[test]
fn flamecore_elemental_sacrifices_when_echo_is_declined() {
    let mut e = lk::game(SEED, &[], &[], &[flamecore_elemental()], &[]);
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 4)]);
    cast_with_floating(&mut e, lk::P0, flamecore_elemental());
    lk::settle(&mut e);
    let elem = lk::obj(&e, lk::P0, flamecore_elemental());
    assert_eq!(pt(&e, elem), (5, 4));

    reach_their_main_phase(&mut e, lk::P1);
    pass_until(&mut e, |e| {
        e.state().turn.active == lk::P0
            && e.state().turn.step == Step::Upkeep
            && matches!(e.pending(), Pending::Priority { .. })
    });
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, false);
    lk::settle(&mut e);
    assert!(in_graveyard(&e, lk::P0, flamecore_elemental()).is_some());
}

#[test]
fn flamecore_elemental_survives_when_echo_is_paid() {
    let mut e = lk::game(SEED, &[], &[], &[flamecore_elemental()], &[]);
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 4)]);
    cast_with_floating(&mut e, lk::P0, flamecore_elemental());
    lk::settle(&mut e);

    reach_their_main_phase(&mut e, lk::P1);
    pass_until(&mut e, |e| {
        e.state().turn.active == lk::P0
            && e.state().turn.step == Step::Upkeep
            && matches!(e.pending(), Pending::Priority { .. })
    });
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 4)]);
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, true);
    reach_their_main_phase(&mut e, lk::P0);
    assert!(on_battlefield(&e, lk::P0, flamecore_elemental()).is_some());
}

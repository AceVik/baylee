//! `cards/sets/2006/src/tsp/basalt_gargoyle.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_engine::turn::Step;

fn basalt_gargoyle() -> CardIndex {
    card_index("83a38c8d-e2f6-404b-83be-9cfce037d6e2")
}

#[test]
fn basalt_gargoyle_pumps_toughness_and_sacrifices_when_echo_is_declined() {
    let mut e = lk::game(SEED, &[], &[], &[basalt_gargoyle()], &[]);
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 4)]);
    cast_with_floating(&mut e, lk::P0, basalt_gargoyle());
    lk::settle(&mut e);

    let garg = lk::obj(&e, lk::P0, basalt_gargoyle());
    assert!(keywords(&e, garg).contains(KeywordSet::FLYING));
    assert_eq!(pt(&e, garg), (3, 2));

    activate(&mut e, lk::P0, basalt_gargoyle(), 1);
    lk::settle(&mut e);
    assert_eq!(pt(&e, garg), (3, 3));

    // Next P0 upkeep: decline Echo -> sacrificed.
    reach_their_main_phase(&mut e, lk::P1);
    pass_until(&mut e, |e| {
        e.state().turn.active == lk::P0
            && e.state().turn.step == Step::Upkeep
            && matches!(e.pending(), Pending::Priority { .. })
    });
    assert_eq!(pt(&e, garg), (3, 2), "+0/+1 wore off at end of turn");
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, false);
    lk::settle(&mut e);
    assert!(in_graveyard(&e, lk::P0, basalt_gargoyle()).is_some());
}

#[test]
fn basalt_gargoyle_survives_when_echo_is_paid() {
    let mut e = lk::game(SEED, &[], &[], &[basalt_gargoyle()], &[]);
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 3)]);
    cast_with_floating(&mut e, lk::P0, basalt_gargoyle());
    lk::settle(&mut e);

    reach_their_main_phase(&mut e, lk::P1);
    pass_until(&mut e, |e| {
        e.state().turn.active == lk::P0
            && e.state().turn.step == Step::Upkeep
            && matches!(e.pending(), Pending::Priority { .. })
    });
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 3)]);
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, true);
    reach_their_main_phase(&mut e, lk::P0);

    assert!(on_battlefield(&e, lk::P0, basalt_gargoyle()).is_some());
}

//! `csp/kjeldoran_javelineer.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_cards_dsl::counters;
use baylee_engine::turn::Step;

fn kjeldoran_javelineer() -> CardIndex {
    card_index("95921d1e-0487-4274-b797-8652e94fc4bc")
}

/// Cumulative upkeep {1} adds age counters each upkeep; `{T}` deals damage equal to
/// its age counters to target attacking or blocking creature; declining sacrifices it.
#[test]
fn kjeldoran_javelineer_tracks_age_counters_pings_blocker_and_sacrifices_when_unpaid() {
    let mut e = lk::game(
        SEED,
        &[grizzly_bears()],
        &[grizzly_bears()],
        &[kjeldoran_javelineer()],
        &[],
    );
    lk::float(&mut e, lk::P0, &[(ManaColor::White, 1)]);
    lk::cast_at(&mut e, lk::P0, kjeldoran_javelineer(), &[], &[]);
    let jav = lk::obj(&e, lk::P0, kjeldoran_javelineer());
    let my_bear = lk::obj(&e, lk::P0, grizzly_bears());
    let their_bear = lk::obj(&e, lk::P1, grizzly_bears());

    // First upkeep: 1 age counter, pay {1}.
    let t = e.state().turn.number;
    pass_until(&mut e, |e| {
        e.state().turn.number > t
            && e.state().turn.active == lk::P0
            && e.state().turn.step == Step::Upkeep
            && !stack_is_empty(e)
    });
    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 1)]);
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    assert_eq!(counters_on(&e, jav, counters::AGE), 1);
    lk::yes_no(&mut e, true);
    lk::settle(&mut e);

    // Second upkeep: 2 age counters, pay {2}.
    let t = e.state().turn.number;
    pass_until(&mut e, |e| {
        e.state().turn.number > t
            && e.state().turn.active == lk::P0
            && e.state().turn.step == Step::Upkeep
            && !stack_is_empty(e)
    });
    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 2)]);
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    assert_eq!(counters_on(&e, jav, counters::AGE), 2);
    lk::yes_no(&mut e, true);
    lk::settle(&mut e);

    // In combat, P1 blocks my_bear with their_bear; Javelineer pings blocking their_bear for 2.
    let _ = lk::attack(&mut e, &[my_bear]);
    lk::block(&mut e, &[(their_bear, my_bear)]);
    lk::use_ability(
        &mut e,
        lk::P0,
        kjeldoran_javelineer(),
        1,
        &[their_bear],
        &[],
    );
    assert_eq!(lk::zone_of(&e, their_bear), Zone::Graveyard);

    // Third upkeep: 3 age counters, decline to pay -> sacrificed.
    let t = e.state().turn.number;
    pass_until(&mut e, |e| {
        e.state().turn.number > t
            && e.state().turn.active == lk::P0
            && e.state().turn.step == Step::Upkeep
            && matches!(e.pending(), Pending::YesNo { .. })
    });
    assert_eq!(counters_on(&e, jav, counters::AGE), 3);
    lk::yes_no(&mut e, false);
    lk::settle(&mut e);
    assert_eq!(lk::zone_of(&e, jav), Zone::Graveyard);
}

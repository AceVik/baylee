//! `cards/sets/2006/src/tsp/firemaw_kavu.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_engine::turn::Step;

fn firemaw_kavu() -> CardIndex {
    card_index("7ac09735-f05c-4e28-83d6-262cddc9eeb3")
}

#[test]
fn firemaw_kavu_deals_two_on_etb_and_four_on_ltb_when_echo_declined() {
    let mut e = lk::game(
        SEED,
        &[],
        &[grizzly_bears(), serra_angel()],
        &[firemaw_kavu()],
        &[],
    );
    let bear = lk::obj(&e, lk::P1, grizzly_bears());
    let angel = lk::obj(&e, lk::P1, serra_angel());

    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 6)]);
    cast_with_floating(&mut e, lk::P0, firemaw_kavu());
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    lk::aim(&mut e, &[bear], &[]);
    lk::settle(&mut e);
    assert!(in_graveyard(&e, lk::P1, grizzly_bears()).is_some());

    // Decline Echo on next upkeep -> sacrificed -> LTB deals 4 damage to Serra Angel.
    reach_their_main_phase(&mut e, lk::P1);
    pass_until(&mut e, |e| {
        e.state().turn.active == lk::P0
            && e.state().turn.step == Step::Upkeep
            && matches!(e.pending(), Pending::Priority { .. })
    });
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, false);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    lk::aim(&mut e, &[angel], &[]);
    lk::settle(&mut e);
    assert!(in_graveyard(&e, lk::P0, firemaw_kavu()).is_some());
    assert!(in_graveyard(&e, lk::P1, serra_angel()).is_some());
}

#[test]
fn firemaw_kavu_survives_when_echo_is_paid() {
    let mut e = lk::game(SEED, &[], &[grizzly_bears()], &[firemaw_kavu()], &[]);
    let bear = lk::obj(&e, lk::P1, grizzly_bears());
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 6)]);
    cast_with_floating(&mut e, lk::P0, firemaw_kavu());
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    lk::aim(&mut e, &[bear], &[]);
    lk::settle(&mut e);

    reach_their_main_phase(&mut e, lk::P1);
    pass_until(&mut e, |e| {
        e.state().turn.active == lk::P0
            && e.state().turn.step == Step::Upkeep
            && matches!(e.pending(), Pending::Priority { .. })
    });
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 6)]);
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, true);
    reach_their_main_phase(&mut e, lk::P0);
    assert!(on_battlefield(&e, lk::P0, firemaw_kavu()).is_some());
}

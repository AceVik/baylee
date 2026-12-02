//! `cards/sets/2006/src/tsp/brass_gnat.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_engine::turn::Step;

fn brass_gnat() -> CardIndex {
    card_index("7f6ddfa2-31ba-4cb7-83e7-1f099e3e8dc3")
}

#[test]
fn brass_gnat_skips_untap_step_and_untaps_only_if_upkeep_mana_paid() {
    let mut e = lk::game(SEED, &[brass_gnat()], &[], &[], &[]);
    let gnat = lk::obj(&e, lk::P0, brass_gnat());
    assert!(keywords(&e, gnat).contains(KeywordSet::FLYING));

    let _ = lk::attack(&mut e, &[gnat]);
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert!(lk::tapped(&e, gnat));

    // Next upkeep: still tapped, decline {1} -> remains tapped.
    reach_their_main_phase(&mut e, lk::P1);
    pass_until(&mut e, |e| {
        e.state().turn.active == lk::P0
            && e.state().turn.step == Step::Upkeep
            && matches!(e.pending(), Pending::Priority { .. })
    });
    assert!(lk::tapped(&e, gnat), "did not untap during untap step");
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, false);
    lk::settle(&mut e);
    assert!(lk::tapped(&e, gnat));

    // Following upkeep: pay {1} -> untaps.
    reach_their_main_phase(&mut e, lk::P1);
    pass_until(&mut e, |e| {
        e.state().turn.active == lk::P0
            && e.state().turn.step == Step::Upkeep
            && matches!(e.pending(), Pending::Priority { .. })
    });
    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 1)]);
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, true);
    lk::settle(&mut e);
    assert!(!lk::tapped(&e, gnat));
}

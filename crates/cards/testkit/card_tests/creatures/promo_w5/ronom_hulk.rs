//! `csp/ronom_hulk.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_cards_dsl::counters;
use baylee_core::generated::index;
use baylee_engine::turn::Step;

fn ronom_hulk() -> CardIndex {
    card_index("d3fb83af-8fc4-4f26-b2df-be5dd3ac56b2")
}

/// Protection from snow blocks snow creatures from blocking it; cumulative upkeep
/// `{1}` keeps it when paid and sacrifices it when declined.
#[test]
fn ronom_hulk_has_protection_from_snow_and_cumulative_upkeep_one() {
    let mut e = lk::game(
        SEED,
        &[],
        &[index::ICEHIDE_GOLEM, grizzly_bears()],
        &[ronom_hulk()],
        &[],
    );
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Colorless, 4), (ManaColor::Green, 1)],
    );
    lk::cast_at(&mut e, lk::P0, ronom_hulk(), &[], &[]);
    let hulk = lk::obj(&e, lk::P0, ronom_hulk());
    let golem = lk::obj(&e, lk::P1, index::ICEHIDE_GOLEM);
    let bear = lk::obj(&e, lk::P1, grizzly_bears());
    assert_eq!(pt(&e, hulk), (5, 6));

    // Next P0 upkeep: 1 age counter, pay {1}.
    let t = e.state().turn.number;
    pass_until(&mut e, |e| {
        e.state().turn.number > t
            && e.state().turn.active == lk::P0
            && e.state().turn.step == Step::Upkeep
            && !stack_is_empty(e)
    });
    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 1)]);
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    assert_eq!(counters_on(&e, hulk, counters::AGE), 1);
    lk::yes_no(&mut e, true);
    lk::settle(&mut e);

    // Protection from snow: snow Icehide Golem cannot block, Grizzly Bears can.
    let offer = lk::attack(&mut e, &[hulk]);
    assert!(!lk::may_block(&offer, golem, hulk));
    assert!(lk::may_block(&offer, bear, hulk));
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);

    // Following P0 upkeep: 2nd age counter, decline -> sacrificed.
    let t = e.state().turn.number;
    pass_until(&mut e, |e| {
        e.state().turn.number > t
            && e.state().turn.active == lk::P0
            && e.state().turn.step == Step::Upkeep
            && matches!(e.pending(), Pending::YesNo { .. })
    });
    assert_eq!(counters_on(&e, hulk, counters::AGE), 2);
    lk::yes_no(&mut e, false);
    lk::settle(&mut e);
    assert_eq!(lk::zone_of(&e, hulk), Zone::Graveyard);
}

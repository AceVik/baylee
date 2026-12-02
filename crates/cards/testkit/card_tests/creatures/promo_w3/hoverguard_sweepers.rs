//! `cards/creatures/promo_w3/hoverguard_sweepers.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn hoverguard_sweepers() -> CardIndex {
    card_index("853ef032-a2f7-4e6b-a210-03e96855d062")
}

/// Hoverguard Sweepers ({6}{U}{U} 5/6 Flying Drone):
/// "When this creature enters, you may return up to two target creatures to
/// their owners' hands."
#[test]
fn hoverguard_sweepers_etb_bounces_two_target_creatures_when_accepted() {
    let mut e = lk::game(
        SEED,
        &[],
        &[grizzly_bears(), llanowar_elves()],
        &[hoverguard_sweepers()],
        &[],
    );
    let opp_bear = lk::obj(&e, lk::P1, grizzly_bears());
    let opp_elf = lk::obj(&e, lk::P1, llanowar_elves());

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Colorless, 6), (ManaColor::Blue, 2)],
    );
    cast_with_floating(&mut e, lk::P0, hoverguard_sweepers());
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    lk::aim(&mut e, &[opp_bear, opp_elf], &[]);
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, true);
    lk::settle(&mut e);

    let sweepers = lk::obj(&e, lk::P0, hoverguard_sweepers());
    assert_eq!(pt(&e, sweepers), (5, 6));
    assert!(keywords(&e, sweepers).contains(KeywordSet::FLYING));
    assert_eq!(lk::zone_of(&e, opp_bear), Zone::Hand);
    assert_eq!(lk::zone_of(&e, opp_elf), Zone::Hand);
}

#[test]
fn hoverguard_sweepers_etb_may_decline_bouncing() {
    let mut e = lk::game(
        SEED,
        &[],
        &[grizzly_bears(), llanowar_elves()],
        &[hoverguard_sweepers()],
        &[],
    );
    let opp_bear = lk::obj(&e, lk::P1, grizzly_bears());
    let opp_elf = lk::obj(&e, lk::P1, llanowar_elves());

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Colorless, 6), (ManaColor::Blue, 2)],
    );
    cast_with_floating(&mut e, lk::P0, hoverguard_sweepers());
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    lk::aim(&mut e, &[opp_bear, opp_elf], &[]);
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, false);
    lk::settle(&mut e);

    assert_eq!(lk::zone_of(&e, opp_bear), Zone::Battlefield);
    assert_eq!(lk::zone_of(&e, opp_elf), Zone::Battlefield);
}

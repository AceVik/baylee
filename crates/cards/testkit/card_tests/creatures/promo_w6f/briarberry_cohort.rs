//! `cards/creatures/promo_w6f/briarberry_cohort.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn briarberry_cohort() -> CardIndex {
    card_index("598283f3-ae29-43b9-8743-6c065136dcad")
}

fn merfolk_looter() -> CardIndex {
    card_index("67362406-b1ca-49e2-800d-9050bfe8742a")
}

/// Briarberry Cohort ({1}{U} 1/1 Faerie Soldier):
/// "Flying"
/// "This creature gets +1/+1 as long as you control another blue creature."
#[test]
fn briarberry_cohort_gets_plus_one_only_with_another_blue_creature_you_control() {
    let mut e = lk::game(
        SEED,
        &[briarberry_cohort(), grizzly_bears()],
        &[air_elemental()],
        &[merfolk_looter()],
        &[],
    );
    let cohort = lk::obj(&e, lk::P0, briarberry_cohort());

    assert!(keywords(&e, cohort).contains(KeywordSet::FLYING));
    // Neither itself, your green creature, nor the opponent's blue creature qualifies.
    assert_eq!(pt(&e, cohort), (1, 1));

    // Casting another blue creature under your control turns on +1/+1.
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Colorless, 1), (ManaColor::Blue, 1)],
    );
    cast_with_floating(&mut e, lk::P0, merfolk_looter());
    lk::settle(&mut e);
    let looter = lk::obj(&e, lk::P0, merfolk_looter());
    assert_eq!(pt(&e, cohort), (2, 2));

    // Once that other blue creature dies, the bonus goes away.
    kill(&mut e, looter);
    assert_eq!(pt(&e, cohort), (1, 1));
}

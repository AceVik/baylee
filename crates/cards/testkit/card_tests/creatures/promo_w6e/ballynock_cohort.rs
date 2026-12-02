//! `crates/cards/sets/2008/src/shm/ballynock_cohort.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn ballynock_cohort() -> CardIndex {
    card_index("7c415180-c179-474b-8c58-e7096bd2c763")
}

fn mosquito_guard() -> CardIndex {
    card_index("6beaeec2-b4e9-4904-b817-c0118549d4a9")
}

#[test]
fn ballynock_cohort_has_first_strike_and_white_ally_bonus() {
    let (mut e, p0, _p1) = cr_start(
        Duel::new(SEED, plains())
            .battlefield(0, &[ballynock_cohort()])
            .hand(0, &[mosquito_guard()]),
    );
    let cohort = on_battlefield(&e, p0, ballynock_cohort()).expect("Cohort");
    assert_eq!(pt(&e, cohort), (2, 2));
    assert!(keywords(&e, cohort).contains(KeywordSet::FIRST_STRIKE));

    float_all_mana(&mut e, p0, 1);
    cast_with_floating(&mut e, p0, mosquito_guard());
    pass_until(&mut e, stack_is_empty);
    assert_eq!(pt(&e, cohort), (3, 3));
}

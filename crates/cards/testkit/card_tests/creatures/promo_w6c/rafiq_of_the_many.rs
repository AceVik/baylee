//! `cards/sets/2008/src/ala/rafiq_of_the_many.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn rafiq_of_the_many() -> CardIndex {
    card_index("c6e17443-2379-419d-8c32-13ea9bf52993")
}

#[test]
fn rafiq_gives_lone_attacker_exalted_and_double_strike_until_eot() {
    let mut e = lk::game(
        SEED,
        &[rafiq_of_the_many(), grizzly_bears()],
        &[grizzly_bears()],
        &[],
        &[],
    );
    let p0_bear = lk::obj(&e, lk::P0, grizzly_bears());
    let p1_bear = lk::obj(&e, lk::P1, grizzly_bears());

    let _ = lk::attack(&mut e, &[p0_bear]);
    assert_eq!(pt(&e, p0_bear), (3, 3));
    assert!(keywords(&e, p0_bear).contains(KeywordSet::DOUBLE_STRIKE));

    lk::block(&mut e, &[(p1_bear, p0_bear)]);
    lk::through_combat(&mut e);
    assert!(in_graveyard(&e, lk::P1, grizzly_bears()).is_some());
    assert!(on_battlefield(&e, lk::P0, grizzly_bears()).is_some());
    assert_eq!(
        lk::damage_on(&e, p0_bear),
        0,
        "blocker died to first strike"
    );

    reach_their_main_phase(&mut e, lk::P1);
    assert_eq!(pt(&e, p0_bear), (2, 2));
    assert!(!keywords(&e, p0_bear).contains(KeywordSet::DOUBLE_STRIKE));
}

//! `cards/sets/2008/src/eve/duergar_cave_guard.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn duergar_cave_guard() -> CardIndex {
    card_index("79d7950b-92c1-4431-a69e-26544eb0c7f0")
}

#[test]
fn duergar_cave_guard_pumps_power_and_deals_wither_counters_in_combat() {
    let mut e = lk::game(SEED, &[duergar_cave_guard()], &[serra_angel()], &[], &[]);
    let guard = lk::obj(&e, lk::P0, duergar_cave_guard());
    let angel = lk::obj(&e, lk::P1, serra_angel());
    assert!(keywords(&e, guard).contains(KeywordSet::WITHER));

    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    activate(&mut e, lk::P0, duergar_cave_guard(), 0);
    lk::settle(&mut e);
    assert_eq!(pt(&e, guard), (2, 3));

    let _ = lk::attack(&mut e, &[guard]);
    lk::block(&mut e, &[(angel, guard)]);
    lk::through_combat(&mut e);

    assert_eq!(counters_on(&e, angel, CounterKind::M1M1), 2);
    assert_eq!(pt(&e, angel), (2, 2));
}

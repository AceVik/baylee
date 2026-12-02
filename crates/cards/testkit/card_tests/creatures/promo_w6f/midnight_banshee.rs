//! `cards/creatures/promo_w6f/midnight_banshee.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn midnight_banshee() -> CardIndex {
    card_index("dd8b6067-a97f-402f-bba1-70ebc6ee1599")
}

fn scathe_zombies() -> CardIndex {
    card_index("e0fefaf0-da20-4d58-8db7-019dba16c780")
}

/// Midnight Banshee ({3}{B}{B}{B} 5/5 Spirit):
/// "Wither"
/// "At the beginning of your upkeep, put a -1/-1 counter on each nonblack creature."
#[test]
fn midnight_banshee_puts_minus_one_counters_on_nonblack_creatures_each_of_your_upkeeps() {
    let mut e = lk::game(
        SEED,
        &[scathe_zombies(), grizzly_bears()],
        &[serra_angel()],
        &[midnight_banshee()],
        &[],
    );
    let my_zombie = lk::obj(&e, lk::P0, scathe_zombies());
    let my_bear = lk::obj(&e, lk::P0, grizzly_bears());
    let opp_angel = lk::obj(&e, lk::P1, serra_angel());

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Colorless, 3), (ManaColor::Black, 3)],
    );
    cast_with_floating(&mut e, lk::P0, midnight_banshee());
    lk::settle(&mut e);

    let banshee = lk::obj(&e, lk::P0, midnight_banshee());
    assert_eq!(pt(&e, banshee), (5, 5));
    assert!(keywords(&e, banshee).contains(KeywordSet::WITHER));

    // Opponent's upkeep does not trigger Midnight Banshee.
    reach_their_main_phase(&mut e, lk::P1);
    assert_eq!(counters_on(&e, my_bear, CounterKind::M1M1), 0);
    assert_eq!(counters_on(&e, opp_angel, CounterKind::M1M1), 0);

    // Your next upkeep puts a -1/-1 counter on each nonblack creature only.
    assert!(walk_to_own_main(&mut e, lk::P0));
    assert_eq!(counters_on(&e, banshee, CounterKind::M1M1), 0);
    assert_eq!(counters_on(&e, my_zombie, CounterKind::M1M1), 0);
    assert_eq!(counters_on(&e, my_bear, CounterKind::M1M1), 1);
    assert_eq!(pt(&e, my_bear), (1, 1));
    assert_eq!(counters_on(&e, opp_angel, CounterKind::M1M1), 1);
    assert_eq!(pt(&e, opp_angel), (3, 3));
}

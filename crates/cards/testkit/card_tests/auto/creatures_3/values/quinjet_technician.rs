//! Quinjet Technician (MSC), played.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

/// "{T}: Add {R}. {T}: Add {R}{R}. Spend this mana only to activate power-up
/// abilities."
#[test]
fn quinjet_technician_makes_two_red_for_a_power_up_alone() {
    let technician = index::QUINJET_TECHNICIAN;
    let villain_card = index::VOLCANIC_VILLAIN;
    let board = || lk::game_now(SEED, &[technician, villain_card], &[], &[index::SHOCK], &[]);

    let mut e = board();
    activate(&mut e, lk::P0, technician, 0);
    assert!(lk::castable(&e, lk::P0, index::SHOCK), "mana for anything");

    let mut e = board();
    let villain = lk::obj(&e, lk::P0, villain_card);
    activate(&mut e, lk::P0, technician, 1);
    assert!(!lk::castable(&e, lk::P0, index::SHOCK), "no spell");
    assert!(!lk::offered(&e, villain_card, lk::P0, 0), "two of six");
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 4)]);
    lk::use_ability(&mut e, lk::P0, villain_card, 0, &[], &[]);
    assert_eq!(counters_on(&e, villain, CounterKind::P1P1), 2);
    assert_eq!(lk::pool_total(&e, lk::P0), 0);
}

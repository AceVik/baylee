//! `cards/creatures/promo_w2a/stag_beetle.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn stag_beetle() -> CardIndex {
    card_index("75b2da25-e551-4add-a252-6d4789366b5f")
}

/// Stag Beetle ({3}{G}{G} 0/0 Insect):
/// "This creature enters with X +1/+1 counters on it, where X is the number of
/// other creatures on the battlefield."
#[test]
fn stag_beetle_enters_with_counters_equal_to_other_creatures_on_both_sides() {
    let mut e = lk::game(
        SEED,
        &[grizzly_bears(), llanowar_elves()],
        &[scathe_zombies()],
        &[stag_beetle()],
        &[],
    );
    lk::float(&mut e, lk::P0, &[(ManaColor::Green, 5)]);
    cast_with_floating(&mut e, lk::P0, stag_beetle());
    lk::settle(&mut e);

    let beetle = lk::obj(&e, lk::P0, stag_beetle());
    assert_eq!(
        counters_on(&e, beetle, CounterKind::P1P1),
        3,
        "entered with 3 counters for the 3 other creatures on the battlefield"
    );
    assert_eq!(pt(&e, beetle), (3, 3));
}

#[test]
fn stag_beetle_dies_immediately_when_no_other_creatures_are_on_battlefield() {
    let mut e = lk::game(SEED, &[], &[], &[stag_beetle()], &[]);
    lk::float(&mut e, lk::P0, &[(ManaColor::Green, 5)]);
    cast_with_floating(&mut e, lk::P0, stag_beetle());
    lk::settle(&mut e);

    assert!(on_battlefield(&e, lk::P0, stag_beetle()).is_none());
    assert!(
        in_graveyard(&e, lk::P0, stag_beetle()).is_some(),
        "0/0 Stag Beetle with 0 counters dies to state-based actions"
    );
}

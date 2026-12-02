//! `dis/rakdos_pit_dragon.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn rakdos_pit_dragon() -> CardIndex {
    card_index("63dd611e-1c36-4e5d-ba45-87c7f629cd54")
}

/// `{R}{R}` grants flying, `{R}` gives +1/+0, and Hellbent grants double strike
/// when your hand is empty.
#[test]
fn rakdos_pit_dragon_gains_flying_pumps_and_has_hellbent_double_strike() {
    let mut e = lk::game(
        SEED,
        &[rakdos_pit_dragon()],
        &[grizzly_bears()],
        &[forest()],
        &[],
    );
    let dragon = lk::obj(&e, lk::P0, rakdos_pit_dragon());
    let bear = lk::obj(&e, lk::P1, grizzly_bears());

    assert!(!keywords(&e, dragon).contains(KeywordSet::FLYING));
    assert!(!keywords(&e, dragon).contains(KeywordSet::DOUBLE_STRIKE));

    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 3)]);
    lk::use_ability(&mut e, lk::P0, rakdos_pit_dragon(), 0, &[], &[]);
    lk::use_ability(&mut e, lk::P0, rakdos_pit_dragon(), 1, &[], &[]);
    assert!(keywords(&e, dragon).contains(KeywordSet::FLYING));
    assert_eq!(pt(&e, dragon), (4, 3));

    play_land(&mut e, lk::P0, forest());
    assert!(keywords(&e, dragon).contains(KeywordSet::DOUBLE_STRIKE));

    let offer = lk::attack(&mut e, &[dragon]);
    assert!(!lk::may_block(&offer, bear, dragon));
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(
        lk::life(&e, lk::P1),
        12,
        "4 power with double strike deals 8"
    );
}

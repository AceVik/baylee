//! `cards/creatures/promo_w2a/gloomdrifter.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn gloomdrifter() -> CardIndex {
    card_index("cfc1156c-b787-4212-96e0-a8e3609069b7")
}

/// Gloomdrifter ({3}{B} 2/2 Flying Zombie Minion):
/// "Threshold — As long as there are seven or more cards in your graveyard, this
/// creature has 'When this creature enters, nonblack creatures get -2/-2 until
/// end of turn.'"
#[test]
fn gloomdrifter_below_threshold_has_flying_and_does_not_shrink_creatures() {
    let mut e = lk::game(
        SEED,
        &[grizzly_bears()],
        &[grizzly_bears()],
        &[gloomdrifter()],
        &[],
    );
    seed_graveyard(&mut e, lk::P0, 6);
    lk::float(&mut e, lk::P0, &[(ManaColor::Black, 4)]);
    cast_with_floating(&mut e, lk::P0, gloomdrifter());
    lk::settle(&mut e);

    let drifter = lk::obj(&e, lk::P0, gloomdrifter());
    let my_bear = lk::obj(&e, lk::P0, grizzly_bears());
    let opp_bear = lk::obj(&e, lk::P1, grizzly_bears());
    assert!(keywords(&e, drifter).contains(KeywordSet::FLYING));
    assert_eq!(pt(&e, drifter), (2, 2));
    assert_eq!(pt(&e, my_bear), (2, 2));
    assert_eq!(pt(&e, opp_bear), (2, 2));
}

#[test]
fn gloomdrifter_at_threshold_gives_nonblack_creatures_minus_2_minus_2() {
    let mut e = lk::game(
        SEED,
        &[scathe_zombies()],
        &[grizzly_bears(), giant_spider(), scathe_zombies()],
        &[gloomdrifter()],
        &[],
    );
    seed_graveyard(&mut e, lk::P0, 7);
    let opp_bear = lk::obj(&e, lk::P1, grizzly_bears());
    let opp_spider = lk::obj(&e, lk::P1, giant_spider());
    let opp_zombie = lk::obj(&e, lk::P1, scathe_zombies());
    let my_zombie = lk::obj(&e, lk::P0, scathe_zombies());

    lk::float(&mut e, lk::P0, &[(ManaColor::Black, 4)]);
    cast_with_floating(&mut e, lk::P0, gloomdrifter());
    lk::settle(&mut e);

    let drifter = lk::obj(&e, lk::P0, gloomdrifter());
    assert_eq!(
        lk::zone_of(&e, opp_bear),
        Zone::Graveyard,
        "2/2 nonblack creature dies to -2/-2"
    );
    assert_eq!(pt(&e, opp_spider), (0, 2), "2/4 nonblack shrinks to 0/2");
    assert_eq!(pt(&e, opp_zombie), (2, 2), "black creature is unaffected");
    assert_eq!(
        pt(&e, my_zombie),
        (2, 2),
        "own black creature is unaffected"
    );
    assert_eq!(pt(&e, drifter), (2, 2), "Gloomdrifter itself is black");
}

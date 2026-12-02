//! `cards/creatures/promo_w6f/cragganwick_cremator.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn cragganwick_cremator() -> CardIndex {
    card_index("f8ea46e2-84ca-4dcb-b675-a2374bc967bc")
}

/// Cragganwick Cremator ({2}{R}{R} 5/4 Giant Shaman):
/// "When this creature enters, discard a card at random. If you discard a
/// creature card this way, this creature deals damage equal to that card's
/// power to target player or planeswalker."
#[test]
fn cragganwick_cremator_deals_discarded_creature_power_and_none_for_noncreature() {
    // Only Serra Angel (power 4) remains in hand after casting Cremator -> deals 4.
    let mut e = lk::game(
        SEED,
        &[],
        &[],
        &[cragganwick_cremator(), serra_angel()],
        &[],
    );
    let angel_card = in_hand(&e, lk::P0, serra_angel()).unwrap();
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Colorless, 2), (ManaColor::Red, 2)],
    );
    cast_with_floating(&mut e, lk::P0, cragganwick_cremator());
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    lk::aim(&mut e, &[], &[lk::P1]);
    lk::settle(&mut e);

    let cremator = lk::obj(&e, lk::P0, cragganwick_cremator());
    assert_eq!(pt(&e, cremator), (5, 4));
    assert_eq!(lk::zone_of(&e, angel_card), Zone::Graveyard);
    assert_eq!(lk::life(&e, lk::P1), 16);

    // Only a noncreature (Forest) remains in hand -> discards it and deals 0 damage.
    let mut e2 = lk::game(SEED, &[], &[], &[cragganwick_cremator(), forest()], &[]);
    let forest_card = in_hand(&e2, lk::P0, forest()).unwrap();
    lk::float(
        &mut e2,
        lk::P0,
        &[(ManaColor::Colorless, 2), (ManaColor::Red, 2)],
    );
    cast_with_floating(&mut e2, lk::P0, cragganwick_cremator());
    pass_until(&mut e2, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    lk::aim(&mut e2, &[], &[lk::P1]);
    lk::settle(&mut e2);

    assert_eq!(lk::zone_of(&e2, forest_card), Zone::Graveyard);
    assert_eq!(lk::life(&e2, lk::P1), 20);
}

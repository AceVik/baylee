//! `cards/instants/promo_w2b/wipe_away.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn wipe_away() -> CardIndex {
    card_index("ad9b6737-22c4-45cc-976b-32743ed48462")
}

#[test]
fn wipe_away_split_second_bounces_any_permanent_without_responses() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[grizzly_bears(), forest()],
        &[wipe_away(), wipe_away()],
        &[shock()],
    );
    let bears = lk::obj(&engine, lk::P1, grizzly_bears());
    let their_forest = lk::obj(&engine, lk::P1, forest());
    let p1_shock = in_hand(&engine, lk::P1, shock()).unwrap();

    lk::float(&mut engine, lk::P0, &[(ManaColor::Blue, 6)]);
    cast_with_floating(&mut engine, lk::P0, wipe_away());
    lk::aim(&mut engine, &[bears], &[]);

    // Split second forbids P1 from casting Shock while Wipe Away is on the stack.
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::Priority { player, .. } if *player == lk::P1)
    });
    lk::float(&mut engine, lk::P1, &[(ManaColor::Red, 1)]);
    assert!(!lk::castable(&engine, lk::P1, p1_shock));
    lk::settle(&mut engine);
    assert!(in_hand(&engine, lk::P1, grizzly_bears()).is_some());

    // Lands are also legal permanent targets.
    lk::cast_at(&mut engine, lk::P0, wipe_away(), &[their_forest], &[]);
    assert!(in_hand(&engine, lk::P1, forest()).is_some());
}

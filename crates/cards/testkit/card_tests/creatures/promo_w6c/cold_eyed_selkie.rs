//! `cards/sets/2008/src/eve/cold_eyed_selkie.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn cold_eyed_selkie() -> CardIndex {
    card_index("f33cd975-ab70-4209-a6d8-e0d727772bf2")
}

#[test]
fn cold_eyed_selkie_has_islandwalk_and_draws_cards_equal_to_damage() {
    let mut e = lk::game(
        SEED,
        &[cold_eyed_selkie()],
        &[island(), grizzly_bears()],
        &[giant_growth()],
        &[],
    );
    let selkie = lk::obj(&e, lk::P0, cold_eyed_selkie());
    let bear = lk::obj(&e, lk::P1, grizzly_bears());

    lk::float(&mut e, lk::P0, &[(ManaColor::Green, 1)]);
    lk::cast_at(&mut e, lk::P0, giant_growth(), &[selkie], &[]);
    assert_eq!(pt(&e, selkie), (4, 4));

    let offer = lk::attack(&mut e, &[selkie]);
    assert!(
        !lk::may_block(&offer, bear, selkie),
        "islandwalk evades Bear"
    );
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);

    assert_eq!(lk::life(&e, lk::P1), 16);
    assert_eq!(e.state().zones.list(ZoneLocation::Hand(lk::P0)).len(), 4);
}

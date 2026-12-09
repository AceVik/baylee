//! `cards/sets/2008/src/eve/creakwood_ghoul.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_engine::event::Cause;

fn creakwood_ghoul() -> CardIndex {
    card_index("94c47804-bb64-4a91-85c5-9241c39685aa")
}

#[test]
fn creakwood_ghoul_exiles_card_from_graveyard_and_gains_one_life() {
    let mut e = lk::game(SEED, &[creakwood_ghoul()], &[], &[], &[plains()]);
    let card = in_hand(&e, lk::P1, plains()).unwrap();
    e.dev_state_mut(lk::P0)
        .unwrap()
        .move_object(
            card,
            ZoneLocation::Graveyard(lk::P1),
            ZonePosition::Top,
            Cause::Effect,
        )
        .unwrap();
    e.refresh_offer();

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Black, 1), (ManaColor::Green, 1)],
    );
    lk::use_ability(&mut e, lk::P0, creakwood_ghoul(), 0, &[card], &[]);

    assert_eq!(lk::zone_of(&e, card), Zone::Exile);
    assert_eq!(lk::life(&e, lk::P0), 21);
}

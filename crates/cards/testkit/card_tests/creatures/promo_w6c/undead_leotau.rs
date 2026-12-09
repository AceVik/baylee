//! `cards/sets/2008/src/ala/undead_leotau.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_engine::event::Cause;

fn undead_leotau() -> CardIndex {
    card_index("dd7df06c-9434-46ce-893c-80081fbc2df7")
}

#[test]
fn undead_leotau_pumps_plus_one_minus_one_and_unearths() {
    let mut e = lk::game(SEED, &[undead_leotau()], &[], &[undead_leotau()], &[]);
    let leo = lk::obj(&e, lk::P0, undead_leotau());
    assert_eq!(pt(&e, leo), (3, 4));

    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 2)]);
    activate(&mut e, lk::P0, undead_leotau(), 1);
    lk::settle(&mut e);
    activate(&mut e, lk::P0, undead_leotau(), 1);
    lk::settle(&mut e);
    assert_eq!(pt(&e, leo), (5, 2));

    let hand_copy = in_hand(&e, lk::P0, undead_leotau()).unwrap();
    e.dev_state_mut(lk::P0)
        .unwrap()
        .move_object(
            hand_copy,
            ZoneLocation::Graveyard(lk::P0),
            ZonePosition::Top,
            Cause::Effect,
        )
        .unwrap();
    e.refresh_offer();

    reach_their_main_phase(&mut e, lk::P1);
    assert_eq!(pt(&e, leo), (3, 4), "pump wore off at end of turn");

    reach_their_main_phase(&mut e, lk::P0);
    lk::float(&mut e, lk::P0, &[(ManaColor::Black, 3)]);
    e.apply(
        lk::P0,
        PlayerAction::ActivateAbility {
            source: hand_copy,
            ability_index: 0,
        },
    )
    .unwrap();
    lk::settle(&mut e);
    assert_eq!(lk::zone_of(&e, hand_copy), Zone::Battlefield);
    assert!(keywords(&e, hand_copy).contains(KeywordSet::HASTE));

    let _ = lk::attack(&mut e, &[hand_copy]);
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, lk::P1), 17);

    reach_their_main_phase(&mut e, lk::P1);
    assert_eq!(lk::zone_of(&e, hand_copy), Zone::Exile);
}

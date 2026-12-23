//! Livio, Oathsworn Sentinel, played: the controller decides, and all shielded cards return.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("53c6f2cf-ed3e-4c0c-ad42-56a6ce1622b6")
}

#[test]
fn both_sides_shielded_creatures_come_back_to_their_owners() {
    let mut e = kit::game_now(SEED, &[card(), ornithopter()], &[gray_ogre()], &[], &[]);
    let thopter = kit::obj(&e, P0, ornithopter());
    let ogre = kit::obj(&e, P1, gray_ogre());
    for (target, controller) in [(thopter, P0), (ogre, P1)] {
        kit::float(&mut e, P0, &[(ManaColor::White, 2)]);
        activate(&mut e, P0, card(), 0);
        kit::aim(&mut e, &[target], &[]);
        assert_eq!(kit::until_asked(&mut e), controller, "its controller may");
        kit::yes_no(&mut e, true);
        kit::settle(&mut e);
        assert_eq!(kit::zone_of(&e, target), Zone::Exile);
        assert_eq!(
            counters_on(&e, target, baylee_cards_dsl::counters::AEGIS),
            1
        );
    }
    kit::next_main(&mut e, P0);
    kit::float(&mut e, P0, &[(ManaColor::White, 3)]);
    kit::use_ability(&mut e, P0, card(), 1, &[], &[]);
    assert_eq!(
        e.state()
            .object(kit::obj(&e, P0, ornithopter()))
            .unwrap()
            .controller,
        P0
    );
    assert_eq!(
        e.state()
            .object(kit::obj(&e, P1, gray_ogre()))
            .unwrap()
            .controller,
        P1
    );
}

#[test]
fn the_controller_may_refuse() {
    let mut e = kit::game_now(SEED, &[card()], &[gray_ogre()], &[], &[]);
    let ogre = kit::obj(&e, P1, gray_ogre());
    kit::float(&mut e, P0, &[(ManaColor::White, 2)]);
    activate(&mut e, P0, card(), 0);
    kit::aim(&mut e, &[ogre], &[]);
    kit::until_asked(&mut e);
    kit::yes_no(&mut e, false);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, ogre), Zone::Battlefield);
}

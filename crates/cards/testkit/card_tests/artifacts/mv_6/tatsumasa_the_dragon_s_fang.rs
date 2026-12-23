//! Tatsumasa, the Dragon's Fang, played: the blade becomes a Dragon and is a blade again when it falls.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::P0;

fn card() -> CardIndex {
    card_index("ab739c7e-246a-45ac-bbec-ba44d044dd03")
}

#[test]
fn the_blade_returns_when_its_dragon_dies() {
    let mut e = kit::game_now(
        SEED,
        &[card(), gray_ogre()],
        &[],
        &[index::MURDER, index::MURDER],
        &[],
    );
    let blade = kit::obj(&e, P0, card());
    let ogre = kit::obj(&e, P0, gray_ogre());
    kit::float(&mut e, P0, &[(ManaColor::Black, 15)]);
    kit::use_ability(&mut e, P0, card(), 2, &[ogre], &[]);
    assert_eq!(pt(&e, ogre), (7, 7));
    kit::use_ability(&mut e, P0, card(), 1, &[], &[]);
    assert_eq!(kit::zone_of(&e, blade), Zone::Exile);
    assert_eq!(pt(&e, ogre), (2, 2));
    let dragon = tokens_of(&e, P0)[0];
    assert_eq!(pt(&e, dragon), (5, 5));
    kit::cast_at(&mut e, P0, index::MURDER, &[ogre], &[]);
    assert_eq!(
        kit::zone_of(&e, blade),
        Zone::Exile,
        "another creature died"
    );
    kit::cast_at(&mut e, P0, index::MURDER, &[dragon], &[]);
    assert_eq!(kit::zone_of(&e, blade), Zone::Battlefield);
}

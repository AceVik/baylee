//! Angel of Jubilation: other nonblack creatures you control grow, and
//! neither life nor creatures pay for spells and abilities.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("36c2fc4c-7d8b-47c2-91c3-e356df60b219")
}

/// "Other nonblack creatures you control get +1/+1."
#[test]
fn other_nonblack_creatures_of_yours_grow() {
    let own = [card(), index::GRIZZLY_BEARS, index::BLACK_KNIGHT];
    let e = kit::game_now(SEED, &own, &[index::GRAY_OGRE], &[], &[]);
    assert_eq!(pt(&e, kit::obj(&e, P0, card())), (3, 3));
    assert_eq!(pt(&e, kit::obj(&e, P0, index::GRIZZLY_BEARS)), (3, 3));
    assert_eq!(pt(&e, kit::obj(&e, P0, index::BLACK_KNIGHT)), (2, 2));
    assert_eq!(pt(&e, kit::obj(&e, P1, index::GRAY_OGRE)), (2, 2));
}

/// "Players can't pay life or sacrifice creatures to cast spells or activate
/// abilities": an artifact or a land is still a fair sacrifice.
#[test]
fn life_and_creatures_pay_for_nothing() {
    let own = [
        card(),
        index::MANA_CONFLUENCE,
        index::VISCERA_SEER,
        index::PHYREXIAN_ALTAR,
        index::ZURAN_ORB,
    ];
    let hand = [index::MUTAGENIC_GROWTH, index::VILLAGE_RITES];
    let mut e = kit::game_now(SEED, &own, &[], &hand, &[]);
    kit::float(&mut e, P0, &[(ManaColor::Black, 1)]);
    for (source, may) in [
        (index::MANA_CONFLUENCE, false),
        (index::VISCERA_SEER, false),
        (index::PHYREXIAN_ALTAR, false),
        (index::ZURAN_ORB, true),
    ] {
        assert_eq!(kit::offered(&e, source, P0, 0), may, "{source:?}");
    }
    assert!(!kit::castable(&e, P0, index::MUTAGENIC_GROWTH));
    assert!(!kit::castable(&e, P0, index::VILLAGE_RITES));
}

/// What a resolving spell makes a player sacrifice is no cost (CR 118.3).
#[test]
fn an_edict_still_takes_a_creature() {
    let mut e = kit::game_now(SEED, &[card()], &[], &[index::DIABOLIC_EDICT], &[]);
    let angel = kit::obj(&e, P0, card());
    kit::float(&mut e, P0, &[(ManaColor::Black, 2)]);
    cast_with_floating(&mut e, P0, index::DIABOLIC_EDICT);
    kit::aim(&mut e, &[], &[P0]);
    kit::resolve_with(&mut e, &[angel]);
    assert_eq!(kit::zone_of(&e, angel), Zone::Graveyard);
}

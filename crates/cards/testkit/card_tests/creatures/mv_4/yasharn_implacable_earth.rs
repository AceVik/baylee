//! Yasharn, Implacable Earth: two basics on entering, and neither life nor
//! nonland permanents pay for spells and abilities.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("6dc23410-4d8f-4c8a-92b4-a8b3fae1af4e")
}

/// "Search your library for a basic Forest card and a basic Plains card, reveal
/// those cards, put them into your hand": one of each.
#[test]
fn it_finds_one_forest_and_one_plains() {
    let hand = [card(), index::PLAINS, index::PLAINS];
    let mut e = kit::game_now(SEED, &[], &[], &hand, &[]);
    kit::put_on_top(&mut e, P0, index::PLAINS);
    kit::put_on_top(&mut e, P0, index::PLAINS);
    kit::float(&mut e, P0, &[(ManaColor::Green, 2), (ManaColor::White, 2)]);
    cast_with_floating(&mut e, P0, card());
    let library: Vec<ObjectId> = kit::top_of(&e, P0, 3);
    kit::resolve_with(&mut e, &library);
    assert_eq!(kit::cards_in_hand(&e, P0), 2);
    assert!(in_hand(&e, P0, index::PLAINS).is_some());
    assert!(in_hand(&e, P0, index::FOREST).is_some());
}

/// "Players can't pay life or sacrifice nonland permanents to cast spells or
/// activate abilities": mana abilities are abilities too, and a land may still
/// be sacrificed.
#[test]
fn life_and_nonland_permanents_pay_for_nothing() {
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
    kit::use_ability(&mut e, P0, index::ZURAN_ORB, 0, &[], &[]);
}

/// The ban is on both players, and without Yasharn everything is as printed.
#[test]
fn an_opponent_is_held_to_it_and_nobody_once_it_is_gone() {
    let theirs = [index::VISCERA_SEER];
    let mut e = kit::game_now(SEED, &[card()], &theirs, &[], &[index::UNSUMMON]);
    let boar = kit::obj(&e, P0, card());
    kit::pass_once(&mut e);
    assert!(!kit::offered(&e, index::VISCERA_SEER, P1, 0));
    kit::float(&mut e, P1, &[(ManaColor::Blue, 1)]);
    kit::cast_at(&mut e, P1, index::UNSUMMON, &[boar], &[]);
    pass_until(
        &mut e,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == P1),
    );
    assert!(kit::offered(&e, index::VISCERA_SEER, P1, 0));
}

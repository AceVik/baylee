//! Hundred-Battle Veteran, played: kinds of counters are counted, not counters, and
//! only on its controller's creatures; cast from the graveyard it dies once.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_card_testkit::card_tests::seats_kit::{cast_card, may_cast};
use baylee_cards_dsl::CounterKind;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("9ed6aa5b-4369-42f7-9853-aae1ac9b17e2")
}

#[test]
fn three_kinds_among_your_creatures_make_it_bigger() {
    let mut e = kit::game_now(
        SEED,
        &[card(), gray_ogre(), index::GRIZZLY_BEARS],
        &[serra_angel()],
        &[],
        &[],
    );
    let veteran = kit::obj(&e, P0, card());
    let ogre = kit::obj(&e, P0, gray_ogre());
    let bears = kit::obj(&e, P0, index::GRIZZLY_BEARS);
    let angel = kit::obj(&e, P1, serra_angel());
    kit::set_counters(&mut e, ogre, CounterKind::P1P1, 3);
    kit::set_counters(&mut e, bears, CounterKind::P1P1, 1);
    kit::set_counters(&mut e, bears, CounterKind::Stun, 2);
    assert_eq!(pt(&e, veteran), (4, 2), "six counters of two kinds");
    kit::set_counters(&mut e, angel, CounterKind::Shield, 1);
    assert_eq!(pt(&e, veteran), (4, 2), "theirs do not count");
    kit::set_counters(&mut e, veteran, CounterKind::Shield, 1);
    assert_eq!(pt(&e, veteran), (6, 6), "its own does");
    kit::set_counters(&mut e, bears, CounterKind::Stun, 0);
    assert_eq!(pt(&e, veteran), (4, 2), "and back");
}

#[test]
fn from_the_graveyard_it_costs_the_same_and_enters_with_a_finality_counter() {
    let mut e = kit::game_now(SEED, &[], &[], &[card()], &[]);
    let veteran = kit::into_graveyard(&mut e, P0, card());
    assert!(!may_cast(&e, P0, veteran), "it is not free");
    kit::float(&mut e, P0, &[(ManaColor::Black, 4)]);
    cast_card(&mut e, P0, veteran);
    kit::settle(&mut e);
    assert_eq!(kit::pool_total(&e, P0), 0, "its whole mana cost");
    let veteran = kit::obj(&e, P0, card());
    assert_eq!(counters_on(&e, veteran, CounterKind::Finality), 1);
}

#[test]
fn from_the_hand_it_enters_without_one() {
    let mut e = kit::game_now(SEED, &[], &[], &[card()], &[]);
    kit::float(&mut e, P0, &[(ManaColor::Black, 4)]);
    kit::cast_at(&mut e, P0, card(), &[], &[]);
    let veteran = kit::obj(&e, P0, card());
    assert_eq!(counters_on(&e, veteran, CounterKind::Finality), 0);
}

#[test]
fn it_cannot_come_back_a_second_time() {
    let mut e = kit::game_now(SEED, &[], &[], &[card(), index::MURDER], &[]);
    let veteran = kit::into_graveyard(&mut e, P0, card());
    kit::float(&mut e, P0, &[(ManaColor::Black, 7)]);
    cast_card(&mut e, P0, veteran);
    kit::settle(&mut e);
    let veteran = kit::obj(&e, P0, card());
    kit::cast_at(&mut e, P0, index::MURDER, &[veteran], &[]);
    assert!(
        e.state().zones.list(ZoneLocation::Graveyard(P0)).len() == 1,
        "Murder alone"
    );
    assert_eq!(e.state().zones.list(ZoneLocation::Exile(P0)).len(), 1);
}

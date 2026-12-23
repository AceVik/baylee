//! Tergrid, God of Fright, and Tergrid's Lantern, played.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("8485cfaa-1dbf-432b-b5d0-92a6aa6a329b")
}

fn lantern_lit(b1: &[CardIndex], h1: &[CardIndex]) -> Engine<RegistryLookup> {
    let mut e = kit::game_now(SEED, &[], b1, &[card()], h1);
    kit::float(&mut e, P0, &[(ManaColor::Black, 4)]);
    cast_with_floating(&mut e, P0, card());
    if matches!(e.pending(), Pending::ChooseCastMode { .. }) {
        let way = choose_cast_kind(&e, baylee_engine::choice::CastModeKind::Face(1));
        e.apply(P0, PlayerAction::ChooseMode(way)).unwrap();
    }
    kit::settle(&mut e);
    e
}

#[test]
fn a_discarded_permanent_card_changes_sides() {
    let mut e = kit::game_now(
        SEED,
        &[card()],
        &[],
        &[index::MIND_ROT],
        &[gray_ogre(), index::LIGHTNING_BOLT],
    );
    let ogre = in_hand(&e, P1, gray_ogre()).unwrap();
    let bolt = in_hand(&e, P1, index::LIGHTNING_BOLT).unwrap();
    kit::float(&mut e, P0, &[(ManaColor::Black, 3)]);
    cast_with_floating(&mut e, P0, index::MIND_ROT);
    kit::aim(&mut e, &[], &[P1]);
    kit::resolve_with(&mut e, &[ogre, bolt]);
    assert_eq!(kit::zone_of(&e, bolt), Zone::Graveyard);
    let taken = kit::obj(&e, P0, gray_ogre());
    assert_eq!(e.state().object(taken).unwrap().owner, P1);
    assert_eq!(e.state().object(taken).unwrap().controller, P0);
}

#[test]
fn a_sacrificed_permanent_changes_sides() {
    let mut e = kit::game_now(
        SEED,
        &[card()],
        &[gray_ogre()],
        &[index::DIABOLIC_EDICT],
        &[],
    );
    let ogre = kit::obj(&e, P1, gray_ogre());
    kit::float(&mut e, P0, &[(ManaColor::Black, 2)]);
    cast_with_floating(&mut e, P0, index::DIABOLIC_EDICT);
    kit::aim(&mut e, &[], &[P1]);
    kit::resolve_with(&mut e, &[ogre]);
    let taken = kit::obj(&e, P0, gray_ogre());
    assert_eq!(e.state().object(taken).unwrap().controller, P0);
}

#[test]
fn your_own_sacrifice_brings_nothing() {
    let mut e = kit::game_now(
        SEED,
        &[card(), gray_ogre()],
        &[],
        &[index::DIABOLIC_EDICT],
        &[],
    );
    let ogre = kit::obj(&e, P0, gray_ogre());
    kit::float(&mut e, P0, &[(ManaColor::Black, 2)]);
    cast_with_floating(&mut e, P0, index::DIABOLIC_EDICT);
    kit::aim(&mut e, &[], &[P0]);
    kit::resolve_with(&mut e, &[ogre]);
    assert_eq!(kit::zone_of(&e, ogre), Zone::Graveyard);
}

#[test]
fn the_lantern_takes_three_life_from_a_player_with_nothing() {
    let mut e = lantern_lit(&[], &[]);
    for held in e.state().zones.list(ZoneLocation::Hand(P1)).clone() {
        let held = e.state().object(held).unwrap().card.unwrap().index;
        kit::into_graveyard(&mut e, P1, held);
    }
    kit::use_ability(&mut e, P0, card(), 0, &[], &[P1]);
    assert_eq!(kit::life(&e, P1), 17);
    let lantern = kit::obj(&e, P0, card());
    assert!(kit::tapped(&e, lantern));
    kit::float(&mut e, P0, &[(ManaColor::Black, 4)]);
    kit::use_ability(&mut e, P0, card(), 1, &[], &[]);
    assert!(!kit::tapped(&e, lantern));
}

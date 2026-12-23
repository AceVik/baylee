//! Hezrou, played: one trigger for a whole combat of blocks, and the smell afterwards.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("65d257c2-b3be-4244-a74c-bc4b5d7cedc3")
}

#[test]
fn several_attackers_blocked_are_one_trigger() {
    let mut e = kit::game_now(
        SEED,
        &[card(), index::CENTAUR_COURSER],
        &[craw_wurm(), index::AEGIS_TURTLE, gray_ogre()],
        &[],
        &[],
    );
    let hezrou = kit::obj(&e, P0, card());
    let courser = kit::obj(&e, P0, index::CENTAUR_COURSER);
    let wurm = kit::obj(&e, P1, craw_wurm());
    let turtle = kit::obj(&e, P1, index::AEGIS_TURTLE);
    let ogre = kit::obj(&e, P1, gray_ogre());
    kit::attack(&mut e, &[hezrou, courser]);
    kit::block(&mut e, &[(wurm, hezrou), (turtle, courser)]);
    kit::settle(&mut e);
    assert_eq!(
        pt(&e, wurm),
        (5, 3),
        "once, though two creatures were blocked"
    );
    assert_eq!(pt(&e, turtle), (-1, 4));
    assert_eq!(pt(&e, ogre), (2, 2), "it does not block");
    assert_eq!(pt(&e, courser), (3, 3));
}

#[test]
fn the_stench_reaches_who_blocked_earlier_in_the_turn() {
    let mut e = kit::game_now(
        SEED,
        &[index::CENTAUR_COURSER],
        &[index::AEGIS_TURTLE, gray_ogre()],
        &[card()],
        &[],
    );
    let courser = kit::obj(&e, P0, index::CENTAUR_COURSER);
    let turtle = kit::obj(&e, P1, index::AEGIS_TURTLE);
    let ogre = kit::obj(&e, P1, gray_ogre());
    kit::attack(&mut e, &[courser]);
    kit::block(&mut e, &[(turtle, courser)]);
    kit::through_combat(&mut e);
    kit::float(&mut e, P0, &[(ManaColor::Black, 1)]);
    let id = in_hand(&e, P0, card()).unwrap();
    e.apply(P0, PlayerAction::CastSpell { card: id }).unwrap();
    if matches!(e.pending(), Pending::ChooseCastMode { .. }) {
        let stench = choose_cast_kind(&e, baylee_engine::choice::CastModeKind::Face(1));
        e.apply(P0, PlayerAction::ChooseMode(stench)).unwrap();
    }
    kit::settle(&mut e);
    assert_eq!(pt(&e, turtle), (-1, 4), "it blocked this turn");
    assert_eq!(pt(&e, ogre), (2, 2));
    assert_eq!(kit::zone_of(&e, id), Zone::Exile, "on an adventure");
}

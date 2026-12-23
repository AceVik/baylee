//! Egon, God of Death, and Throne of Death, played.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("8fa7bd8f-f712-4dd1-9ffb-e30dfe744389")
}

#[test]
fn two_cards_a_turn_keep_egon() {
    let mut e = kit::game_now(
        SEED,
        &[card()],
        &[],
        &[gray_ogre(), plains(), ornithopter()],
        &[],
    );
    let egon = kit::obj(&e, P0, card());
    let ogre = kit::into_graveyard(&mut e, P0, gray_ogre());
    let land = kit::into_graveyard(&mut e, P0, plains());
    let thopter = kit::into_graveyard(&mut e, P0, ornithopter());
    pass_until(&mut e, |e| e.state().turn.active == P1);
    pass_until(&mut e, |e| e.state().turn.active == P0);
    let (chooser, offer) = kit::card_choice(&mut e);
    assert_eq!((chooser, offer.len()), (P0, 3));
    kit::choose(&mut e, &[ogre, land]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, ogre), Zone::Exile);
    assert_eq!(kit::zone_of(&e, land), Zone::Exile);
    assert_eq!(kit::zone_of(&e, thopter), Zone::Graveyard);
    assert_eq!(kit::zone_of(&e, egon), Zone::Battlefield);
}

#[test]
fn an_empty_graveyard_costs_egon_and_gives_a_card() {
    let mut e = kit::game_now(SEED, &[card()], &[], &[], &[]);
    let egon = kit::obj(&e, P0, card());
    pass_until(&mut e, |e| e.state().turn.active == P1);
    pass_until(&mut e, |e| e.state().turn.active == P0);
    let before = kit::cards_in_hand(&e, P0);
    pass_until(&mut e, |e| e.state().turn.phase == Phase::FirstMain);
    assert_eq!(kit::zone_of(&e, egon), Zone::Graveyard);
    assert_eq!(
        kit::cards_in_hand(&e, P0),
        before + 2,
        "one for Egon, one for the turn"
    );
}

#[test]
fn the_throne_turns_a_creature_card_into_a_card() {
    let mut e = kit::game_now(SEED, &[], &[], &[card(), gray_ogre()], &[]);
    let throne = in_hand(&e, P0, card()).unwrap();
    let ogre = kit::into_graveyard(&mut e, P0, gray_ogre());
    kit::float(&mut e, P0, &[(ManaColor::Black, 1)]);
    cast_with_floating(&mut e, P0, card());
    if matches!(e.pending(), Pending::ChooseCastMode { .. }) {
        let way = choose_cast_kind(&e, baylee_engine::choice::CastModeKind::Face(1));
        e.apply(P0, PlayerAction::ChooseMode(way)).unwrap();
    }
    kit::settle(&mut e);
    assert!(
        e.state()
            .object(throne)
            .unwrap()
            .characteristics()
            .types
            .contains(TypeSet::ARTIFACT)
    );
    kit::float(&mut e, P0, &[(ManaColor::Black, 3)]);
    let before = kit::cards_in_hand(&e, P0);
    activate(&mut e, P0, card(), 1);
    kit::resolve_with(&mut e, &[ogre]);
    assert_eq!(kit::zone_of(&e, ogre), Zone::Exile);
    assert_eq!(kit::cards_in_hand(&e, P0), before + 1);
}

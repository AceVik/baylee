//! Jacob Hauken: a card of the hand laid aside, and one a turn for nothing
//! once he understood.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("16d2a56a-7181-4ef3-866b-10dd8615d9e9")
}

/// The Hill Giant exiled with Jacob, who then transforms, and the game at
/// player 0's next main phase.
fn insight() -> (Engine<RegistryLookup>, ObjectId) {
    let giant = index::HILL_GIANT;
    let mut e = kit::game_now(SEED, &[card()], &[], &[giant], &[]);
    kit::float(&mut e, P0, &[(ManaColor::Blue, 6)]);
    activate(&mut e, P0, card(), 0);
    let (player, offered) = kit::card_choice(&mut e);
    let laid = in_hand(&e, P0, giant).unwrap();
    assert_eq!(player, P0);
    assert_eq!(offered.len(), 2, "the card just drawn is among them");
    kit::choose(&mut e, &[laid]);
    assert_eq!(kit::until_asked(&mut e), P0);
    kit::yes_no(&mut e, true);
    kit::settle(&mut e);
    assert_eq!(
        e.state()
            .object(kit::obj(&e, P0, card()))
            .unwrap()
            .face_index,
        1
    );
    let object = e.state().object(laid).unwrap();
    assert_eq!(object.zone, Zone::Exile);
    assert_eq!([P0, P1].map(|p| object.may_look_at_exile(p)), [true, false]);
    kit::next_main(&mut e, P0);
    (e, laid)
}

/// "Once during each of your turns, you may play a land or cast a spell from
/// among the cards exiled with this permanent without paying its mana cost."
#[test]
fn one_card_a_turn_is_free_whichever_face_exiled_it() {
    let (mut e, giant) = insight();
    let upkeep: Vec<_> = e
        .state()
        .zones
        .list(ZoneLocation::Exile(P0))
        .iter()
        .copied()
        .filter(|id| *id != giant)
        .collect();
    assert_eq!(upkeep.len(), 1, "the upkeep exiled the top card");
    assert!(kit::playable(&e, P0, giant) && kit::playable(&e, P0, upkeep[0]));
    kit::cast_from(&mut e, P0, giant, &[], &[]);
    assert_eq!(kit::zone_of(&e, giant), Zone::Battlefield);
    assert!(!kit::playable(&e, P0, upkeep[0]), "once each turn");
}

/// "You may pay {4}{U}{U}": without it he stays a creature.
#[test]
fn without_the_payment_he_does_not_transform() {
    let mut e = kit::game_now(SEED, &[card()], &[], &[index::HILL_GIANT], &[]);
    activate(&mut e, P0, card(), 0);
    let (_, offered) = kit::card_choice(&mut e);
    kit::choose(&mut e, &offered[..1]);
    kit::settle(&mut e);
    let jacob = e.state().object(kit::obj(&e, P0, card())).unwrap();
    assert_eq!(jacob.face_index, 0);
}

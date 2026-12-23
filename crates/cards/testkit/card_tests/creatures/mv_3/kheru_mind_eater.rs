//! Kheru Mind-Eater: a card the bitten player chose, seen and played by its
//! controller.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("dfea918b-5702-4c12-ba36-e6aa4ace09c7")
}

/// "Whenever this creature deals combat damage to a player, that player exiles
/// a card from their hand face down. You may look at cards exiled with this
/// creature, and you may play lands and cast spells from among those cards."
#[test]
fn the_player_chooses_and_the_controller_plays_it() {
    let (bolt, ogre) = (index::LIGHTNING_BOLT, index::GRAY_OGRE);
    let mut e = kit::game_now(SEED, &[card()], &[], &[], &[bolt, ogre]);
    let eater = kit::obj(&e, P0, card());
    kit::attack(&mut e, &[eater]);
    kit::block(&mut e, &[]);
    let (player, offered) = kit::card_choice(&mut e);
    let lost = in_hand(&e, P1, bolt).unwrap();
    assert_eq!(
        (player, offered.len()),
        (P1, 2),
        "the player who was hit chooses"
    );
    kit::choose(&mut e, &[lost]);
    kit::through_combat(&mut e);
    let object = e.state().object(lost).unwrap();
    assert_eq!(
        (object.zone, object.may_look_at_exile(P0)),
        (Zone::Exile, true)
    );
    kit::float(&mut e, P0, &[(ManaColor::Red, 1)]);
    kit::cast_from(&mut e, P0, lost, &[], &[P1]);
    assert_eq!(kit::life(&e, P1), 20 - 1 - 3);
}

/// The permission is the creature's: once it is gone the card stays in exile.
#[test]
fn without_the_creature_the_card_cannot_be_played() {
    let bolt = index::LIGHTNING_BOLT;
    let mut e = kit::game_now(SEED, &[card()], &[], &[], &[bolt]);
    let eater = kit::obj(&e, P0, card());
    let lost = in_hand(&e, P1, bolt).unwrap();
    kit::attack(&mut e, &[eater]);
    kit::block(&mut e, &[]);
    kit::card_choice(&mut e);
    kit::choose(&mut e, &[lost]);
    kit::through_combat(&mut e);
    bury(&mut e, &[eater]);
    kit::float(&mut e, P0, &[(ManaColor::Red, 1)]);
    assert!(!kit::playable(&e, P0, lost));
    assert!(
        e.state().object(lost).unwrap().may_look_at_exile(P0),
        "who looked may go on looking"
    );
}

//! Elkin Lair: a card is torn from the hand, to be played today or never.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::P1;

fn card() -> CardIndex {
    card_index("b3488947-7142-4e6c-9c92-2728469b3ad9")
}

/// The upkeep of P1, whose one card in hand is a Grizzly Bears: it is in exile now.
fn exiled() -> (Engine<RegistryLookup>, ObjectId) {
    let bears = index::GRIZZLY_BEARS;
    let mut e = kit::game_now(SEED, &[card()], &[], &[], &[bears]);
    let bear = in_hand(&e, P1, bears).unwrap();
    kit::to_step(&mut e, P1, Step::Upkeep);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, bear), Zone::Exile);
    (e, bear)
}

/// "At the beginning of each player's upkeep, that player exiles a card at random from their hand.
/// The player may play that card this turn."
#[test]
fn its_player_may_cast_it_from_exile_and_keeps_it() {
    let (mut e, bear) = exiled();
    kit::to_step(&mut e, P1, Step::Main);
    kit::float(&mut e, P1, &[(ManaColor::Green, 2)]);
    e.apply(P1, PlayerAction::CastSpell { card: bear }).unwrap();
    kit::settle(&mut e);
    let bears = on_battlefield(&e, P1, index::GRIZZLY_BEARS);
    assert!(bears.is_some());
    kit::to_step(&mut e, P1, Step::End);
    kit::settle(&mut e);
    assert_eq!(on_battlefield(&e, P1, index::GRIZZLY_BEARS), bears);
}

/// "At the beginning of the next end step, if the player hasn't played the card, they put it into
/// their graveyard."
#[test]
fn a_card_left_unplayed_goes_to_the_graveyard() {
    let (mut e, bear) = exiled();
    kit::to_step(&mut e, P1, Step::Main);
    assert_eq!(kit::zone_of(&e, bear), Zone::Exile);
    kit::to_step(&mut e, P1, Step::End);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, bear), Zone::Graveyard);
    assert!(in_graveyard(&e, P1, index::GRIZZLY_BEARS).is_some());
}

/// Until rules revision 5 the card was a stub, and a game below 6 plays it as
/// one (`COMPAT(rules_revision 6)`).
#[test]
fn a_game_at_revision_five_plays_the_stub() {
    assert!(kit::silent_at(5, card()));
}

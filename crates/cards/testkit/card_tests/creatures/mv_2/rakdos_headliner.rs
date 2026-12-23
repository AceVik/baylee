//! Rakdos Headliner, played: its echo is a card from your hand, once.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use kit::P0;

fn card() -> CardIndex {
    card_index("a8828c17-190b-4e64-a0f2-8d14c013d692")
}

fn at_the_echo() -> (Engine<RegistryLookup>, ObjectId, Vec<ObjectId>) {
    let mut e = kit::game_now(SEED, &[], &[], &[card(), gray_ogre()], &[]);
    kit::float(&mut e, P0, &[(ManaColor::Black, 1), (ManaColor::Red, 1)]);
    cast_with_floating(&mut e, P0, card());
    kit::settle(&mut e);
    let headliner = kit::obj(&e, P0, card());
    let (player, hand) = kit::card_choice(&mut e);
    assert_eq!(player, P0);
    assert_eq!(e.state().turn.step, Step::Upkeep);
    (e, headliner, hand)
}

#[test]
fn a_discarded_card_keeps_it_for_good() {
    let (mut e, headliner, hand) = at_the_echo();
    kit::choose(&mut e, &hand[..1]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, hand[0]), Zone::Graveyard);
    assert_eq!(kit::zone_of(&e, headliner), Zone::Battlefield);
    kit::next_main(&mut e, P0);
    assert_eq!(
        kit::zone_of(&e, headliner),
        Zone::Battlefield,
        "echo asks once"
    );
}

#[test]
fn without_a_discard_it_is_sacrificed() {
    let (mut e, headliner, _) = at_the_echo();
    kit::choose(&mut e, &[]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, headliner), Zone::Graveyard);
}

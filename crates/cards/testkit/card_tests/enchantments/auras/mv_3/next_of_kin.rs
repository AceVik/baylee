//! Next of Kin: a smaller relative steps in, from the hand or the command
//! zone, and the Aura follows it.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("5b079914-1302-40b5-8060-7c3e5b6e9eae")
}

/// The Aura on a Hill Giant that has just died, and the question who comes.
fn the_giant_has_died() -> (Engine<RegistryLookup>, ObjectId, ObjectId) {
    let (giant, ogre, bears) = (index::HILL_GIANT, index::GRAY_OGRE, index::GRIZZLY_BEARS);
    let hand = [card(), giant, ogre, bears];
    let mut e = kit::game_now(SEED, &[giant], &[], &hand, &[]);
    let commander = kit::in_command_zone(&mut e, P0, ogre);
    let host = kit::obj(&e, P0, giant);
    kit::float(&mut e, P0, &[(ManaColor::Green, 3)]);
    kit::cast_at(&mut e, P0, card(), &[host], &[]);
    let aura = kit::obj(&e, P0, card());
    assert_eq!(e.state().object(aura).unwrap().attached_to, Some(host));
    kill(&mut e, host);
    let (player, mut offered) = kit::card_choice(&mut e);
    assert_eq!(player, P0);
    offered.sort_unstable();
    let mut smaller = vec![commander, in_hand(&e, P0, bears).unwrap()];
    smaller.sort_unstable();
    assert_eq!(offered, smaller, "the other Hill Giant is no smaller");
    (e, aura, commander)
}

/// "You may put a creature card you own with lesser mana value from your hand
/// or from the command zone onto the battlefield. If you do, return this card
/// to the battlefield attached to that creature at the beginning of the next
/// end step."
#[test]
fn a_smaller_commander_steps_in_and_the_aura_comes_back_on_it() {
    let (mut e, aura, commander) = the_giant_has_died();
    kit::choose(&mut e, &[commander]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, commander), Zone::Battlefield);
    assert_eq!(
        kit::zone_of(&e, aura),
        Zone::Graveyard,
        "not before the end step"
    );
    kit::to_step(&mut e, P0, baylee_engine::turn::Step::End);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, aura), Zone::Battlefield);
    assert_eq!(e.state().object(aura).unwrap().attached_to, Some(commander));
}

/// Nobody comes, so the Aura stays in the graveyard.
#[test]
fn without_a_relative_the_aura_stays_away() {
    let (mut e, aura, _) = the_giant_has_died();
    kit::choose(&mut e, &[]);
    kit::settle(&mut e);
    kit::next_main(&mut e, P1);
    assert_eq!(kit::zone_of(&e, aura), Zone::Graveyard);
}

//! Raiyuu, Storm's Edge, played: a lone Samurai untaps, and only the first combat is followed by another.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("9028f726-50c7-49f3-8386-e584415dcba2")
}

/// "Whenever a Samurai or Warrior you control attacks alone, untap it. If it's the first combat
/// phase of the turn, there is an additional combat phase after this phase."
#[test]
fn a_lone_samurai_untaps_twice_and_gets_one_more_combat() {
    let mut e = kit::game_now(SEED, &[card()], &[], &[], &[]);
    let raiyuu = kit::obj(&e, P0, card());
    kit::attack(&mut e, &[raiyuu]);
    assert!(!kit::tapped(&e, raiyuu), "untapped as it attacked alone");
    kit::block(&mut e, &[]);

    kit::attack(&mut e, &[raiyuu]);
    assert_eq!(e.state().turn.active, P0, "the additional combat phase");
    assert_eq!(kit::life(&e, P1), 17);
    assert!(!kit::tapped(&e, raiyuu), "it untaps in every combat");
    kit::block(&mut e, &[]);

    kit::attackers_offered(&mut e);
    assert_eq!(kit::life(&e, P1), 14);
    assert_eq!(e.state().turn.active, P1, "the second combat adds no third");
}

/// A creature that is no Samurai or Warrior does nothing, and neither does a pair.
#[test]
fn others_and_pairs_do_not_untap() {
    let mut e = kit::game_now(SEED, &[card(), gray_ogre()], &[], &[], &[]);
    let raiyuu = kit::obj(&e, P0, card());
    let ogre = kit::obj(&e, P0, gray_ogre());
    kit::attack(&mut e, &[raiyuu, ogre]);
    assert!(kit::tapped(&e, raiyuu) && kit::tapped(&e, ogre));
    kit::block(&mut e, &[]);
    kit::attackers_offered(&mut e);
    assert_eq!(e.state().turn.active, P1, "no additional combat phase");
}

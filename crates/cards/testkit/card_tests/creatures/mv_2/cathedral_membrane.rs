//! Cathedral Membrane: 6 damage to what it blocked, and nothing after combat.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("0297eeb2-47ec-4f9a-b1ad-4e7286994f00")
}

/// The Giant it blocked dies with it; the attacker beside him lives.
#[test]
fn it_takes_what_it_blocked_with_it() {
    let (giant, angel) = (index::HILL_GIANT, index::SERRA_ANGEL);
    let mut e = kit::game_now(SEED, &[card()], &[giant, angel], &[], &[]);
    let membrane = kit::obj(&e, P0, card());
    let attackers = [kit::obj(&e, P1, giant), kit::obj(&e, P1, angel)];
    kit::next_main(&mut e, P1);
    kit::attack(&mut e, &attackers);
    kit::block(&mut e, &[(membrane, attackers[0])]);
    kit::through_combat(&mut e);
    assert_eq!(kit::zone_of(&e, membrane), Zone::Graveyard);
    assert_eq!(kit::zone_of(&e, attackers[0]), Zone::Graveyard);
    assert_eq!(kit::zone_of(&e, attackers[1]), Zone::Battlefield);
}

/// Killed in a main phase it does nothing.
#[test]
fn outside_of_combat_nothing_happens() {
    let mut e = kit::game_now(SEED, &[card()], &[index::HILL_GIANT], &[], &[]);
    let membrane = kit::obj(&e, P0, card());
    bury(&mut e, &[membrane]);
    kit::pass_once(&mut e);
    assert!(stack_is_empty(&e), "no trigger");
}

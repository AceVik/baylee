//! Choking Vines: attackers are caught as though they had been blocked.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("3b6b565e-c0b5-48f9-b3e0-4d5d4b065402")
}

/// "Cast this spell only during the declare blockers step. X target attacking creatures become
/// blocked. Choking Vines deals 1 damage to each of those creatures. (This spell works on creatures
/// that can't be blocked.)"
#[test]
fn two_unblocked_attackers_are_stopped_and_scratched() {
    let (bears, giant, ogre) = (index::GRIZZLY_BEARS, index::HILL_GIANT, gray_ogre());
    let mine = [bears, giant, ogre];
    let mut e = kit::game_now(SEED, &mine, &[bears], &[], &[card()]);
    let [bear, giant, ogre] = mine.map(|c| kit::obj(&e, P0, c));
    let mana = [(ManaColor::Green, 3)];

    kit::attack(&mut e, &[bear, giant, ogre]);
    kit::block(&mut e, &[]);
    kit::to_step(&mut e, P1, Step::DeclareBlockers);
    kit::float(&mut e, P1, &mana);
    kit::announce(&mut e, P1, card(), 0, 2, &[bear, giant], &[]);
    kit::settle(&mut e);
    assert_eq!(kit::damage_on(&e, bear), 1);
    assert_eq!(kit::damage_on(&e, giant), 1);
    assert_eq!(kit::damage_on(&e, ogre), 0);

    kit::through_combat(&mut e);
    assert_eq!(kit::life(&e, P1), 18, "only the ogre came through");
}

/// Outside that step it stays in hand.
#[test]
fn it_waits_for_the_declare_blockers_step() {
    let bears = index::GRIZZLY_BEARS;
    let mut e = kit::game_now(SEED, &[bears], &[bears], &[], &[card()]);
    let bear = kit::obj(&e, P0, bears);
    kit::attackers_offered(&mut e);
    let attackers = vec![(bear, Defender::Player(P1))];
    e.apply(P0, PlayerAction::DeclareAttackers { attackers })
        .unwrap();
    kit::to_step(&mut e, P1, Step::DeclareAttackers);
    kit::float(&mut e, P1, &[(ManaColor::Green, 2)]);
    assert!(!kit::castable(&e, P1, card()));
}

/// Until rules revision 5 it scratched them and they came through
/// (`COMPAT(rules_revision 6)`).
#[test]
fn a_game_at_revision_five_stops_nobody() {
    let giant = index::HILL_GIANT;
    let mut e = kit::game_at(5, SEED, &[giant], &[gray_ogre()], &[], &[card()]);
    let giant = kit::obj(&e, P0, giant);
    kit::attack(&mut e, &[giant]);
    kit::block(&mut e, &[]);
    kit::to_step(&mut e, P1, Step::DeclareBlockers);
    kit::float(&mut e, P1, &[(ManaColor::Green, 2)]);
    kit::announce(&mut e, P1, card(), 0, 1, &[giant], &[]);
    kit::settle(&mut e);
    assert_eq!(kit::damage_on(&e, giant), 1);
    kit::through_combat(&mut e);
    assert_eq!(kit::life(&e, P1), 17);
}

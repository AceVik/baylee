//! Outmaneuver: X target blocked creatures hit what they attacked.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use baylee_engine::turn::Step;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("42b44108-4a03-4333-bf5a-e42493f4d5e4")
}

/// Two of three attackers are aimed at: they deal their damage to the player
/// and none to their blockers, who strike them all the same.
#[test]
fn the_targets_deal_their_damage_past_their_blockers() {
    let own = [index::GRIZZLY_BEARS, index::CRAW_WURM, index::GRAY_OGRE];
    let theirs = [index::WALL_OF_STONE, index::GIANT_SPIDER, index::HILL_GIANT];
    let mut e = kit::game_now(SEED, &own, &theirs, &[card()], &[]);
    let [bears, wurm, ogre] = own.map(|c| kit::obj(&e, P0, c));
    let [wall, spider, giant] = theirs.map(|c| kit::obj(&e, P1, c));
    kit::attack(&mut e, &[bears, wurm, ogre]);
    kit::block(&mut e, &[(wall, bears), (spider, wurm), (giant, ogre)]);
    kit::to_step(&mut e, P0, Step::DeclareBlockers);
    kit::float(&mut e, P0, &[(ManaColor::Red, 3)]);
    kit::cast_modal(&mut e, P0, card(), 0, 2, &[bears, wurm], &[]);
    kit::through_combat(&mut e);
    assert_eq!(kit::life(&e, P1), 12, "2 and 6 damage");
    assert_eq!(kit::damage_on(&e, wall), 0);
    assert_eq!(kit::damage_on(&e, spider), 0);
    assert_eq!(kit::damage_on(&e, wurm), 2, "its blocker strikes it");
    assert_eq!(kit::damage_on(&e, giant), 2, "the ogre was not aimed at");
}

/// A creature nobody blocked is no target.
#[test]
fn only_blocked_creatures_are_targets() {
    let own = [index::GRIZZLY_BEARS, index::CRAW_WURM];
    let mut e = kit::game_now(SEED, &own, &[index::WALL_OF_STONE], &[card()], &[]);
    let [bears, wurm] = own.map(|c| kit::obj(&e, P0, c));
    let wall = kit::obj(&e, P1, index::WALL_OF_STONE);
    kit::attack(&mut e, &[bears, wurm]);
    kit::block(&mut e, &[(wall, bears)]);
    kit::to_step(&mut e, P0, Step::DeclareBlockers);
    kit::float(&mut e, P0, &[(ManaColor::Red, 2)]);
    cast_with_floating(&mut e, P0, card());
    e.apply(P0, PlayerAction::ChooseNumber(1)).unwrap();
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("a target is chosen, got {:?}", e.pending())
    };
    assert_eq!(options, vec![bears]);
}

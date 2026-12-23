//! Ace's Baseball Bat: +3/+0, first strike and a block a Dalek owes while the
//! wearer attacks, and a cheaper Equip for legendary creatures.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("3f47ec32-4ee9-4bc0-96f2-310a939cb973")
}

fn first_strike(e: &Engine<RegistryLookup>, id: ObjectId) -> bool {
    let object = e.state().object(id).expect("object exists");
    let keywords = object.characteristics().keywords;
    keywords.contains(KeywordSet::FIRST_STRIKE)
}

/// Equip legendary creature {1} takes no other creature; Equip {3} takes any.
#[test]
fn the_cheap_equip_wants_a_legendary_creature() {
    let own = [card(), index::GRIZZLY_BEARS, index::ISAMARU_HOUND_OF_KONDA];
    let mut e = kit::game_now(SEED, &own, &[], &[], &[]);
    let bears = kit::obj(&e, P0, index::GRIZZLY_BEARS);
    let isamaru = kit::obj(&e, P0, index::ISAMARU_HOUND_OF_KONDA);
    kit::float(&mut e, P0, &[(ManaColor::Colorless, 4)]);
    activate(&mut e, P0, card(), 3);
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("a target is chosen, got {:?}", e.pending())
    };
    assert_eq!(options, vec![isamaru]);
    kit::aim(&mut e, &[isamaru], &[]);
    kit::settle(&mut e);
    assert_eq!(pt(&e, isamaru), (5, 2));
    assert!(!first_strike(&e, isamaru), "it is not attacking");
    kit::use_ability(&mut e, P0, card(), 4, &[bears], &[]);
    assert_eq!((pt(&e, bears), pt(&e, isamaru)), ((5, 2), (2, 2)));
    assert_eq!(kit::pool_total(&e, P0), 0);
}

/// "As long as equipped creature is attacking, it has first strike and must be
/// blocked by a Dalek if able."
#[test]
fn a_dalek_has_to_block_the_attacker_and_is_struck_first() {
    let own = [card(), index::GRIZZLY_BEARS, index::GRAY_OGRE];
    let mut e = kit::game_now(SEED, &own, &[index::DALEK_SQUADRON], &[], &[]);
    let bears = kit::obj(&e, P0, index::GRIZZLY_BEARS);
    let ogre = kit::obj(&e, P0, index::GRAY_OGRE);
    let dalek = kit::obj(&e, P1, index::DALEK_SQUADRON);
    kit::float(&mut e, P0, &[(ManaColor::Colorless, 3)]);
    kit::use_ability(&mut e, P0, card(), 4, &[bears], &[]);
    kit::must_be_blocked(&mut e, bears, ogre, dalek);
    assert!(first_strike(&e, bears));
    kit::through_combat(&mut e);
    assert_eq!(kit::zone_of(&e, dalek), Zone::Graveyard);
    assert_eq!(kit::zone_of(&e, bears), Zone::Battlefield);
    assert_eq!(kit::damage_on(&e, bears), 0, "the Dalek never struck back");
    assert!(!first_strike(&e, bears), "combat is over");
}

//! Dwindle: -6/-0, and a blocker that is destroyed before damage.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("48a8fce6-b493-4b1d-8ac8-2a4f4b4781b5")
}

#[test]
fn an_enchanted_blocker_is_destroyed_and_the_attacker_stays_blocked() {
    let (bears, wall) = (index::GRIZZLY_BEARS, index::WALL_OF_STONE);
    let mut e = kit::game_now(SEED, &[bears], &[wall], &[card()], &[]);
    let (bears, wall) = (kit::obj(&e, P0, bears), kit::obj(&e, P1, wall));
    kit::float(&mut e, P0, &[(ManaColor::Blue, 3)]);
    kit::cast_at(&mut e, P0, card(), &[wall], &[]);
    assert_eq!(pt(&e, wall), (-6, 8));
    kit::attack(&mut e, &[bears]);
    kit::block(&mut e, &[(wall, bears)]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, wall), Zone::Graveyard);
    kit::through_combat(&mut e);
    assert_eq!(kit::life(&e, P1), 20, "it remains blocked");
}

/// Attacking is not blocking, and another creature's block is none of its own.
#[test]
fn neither_its_attack_nor_another_block_destroys_it() {
    let (bears, wall) = (index::GRIZZLY_BEARS, index::WALL_OF_STONE);
    let mut e = kit::game_now(SEED, &[bears], &[wall], &[card()], &[]);
    let (bears, wall) = (kit::obj(&e, P0, bears), kit::obj(&e, P1, wall));
    kit::float(&mut e, P0, &[(ManaColor::Blue, 3)]);
    kit::cast_at(&mut e, P0, card(), &[bears], &[]);
    kit::attack(&mut e, &[bears]);
    kit::block(&mut e, &[(wall, bears)]);
    kit::through_combat(&mut e);
    assert_eq!(kit::zone_of(&e, bears), Zone::Battlefield);
    assert_eq!(kit::damage_on(&e, wall), 0, "a 2/2 with -6/-0");
}

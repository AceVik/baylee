//! Tangled Colony: it can't block, and dies into a Rat for each damage dealt
//! to it that turn.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("3f01c327-ba50-4fc3-a930-fa1fb02e34b9")
}

fn rats(e: &Engine<RegistryLookup>) -> Vec<ObjectId> {
    let all = e.state().zones.list(ZoneLocation::Battlefield);
    all.iter()
        .copied()
        .filter(|id| e.state().object(*id).is_some_and(|o| !o.is_card()))
        .collect()
}

/// "When this creature dies, create X 1/1 black Rat creature tokens with 'This
/// token can't block,' where X is the amount of damage dealt to it this turn."
/// All of the damage: three from the bolt, though it had two toughness.
#[test]
fn it_dies_into_as_many_rats_as_it_was_dealt_damage() {
    let bolt = index::LIGHTNING_BOLT;
    let mut e = kit::game_now(SEED, &[card()], &[], &[bolt], &[]);
    let colony = kit::obj(&e, P0, card());
    kit::float(&mut e, P0, &[(ManaColor::Red, 1)]);
    kit::cast_at(&mut e, P0, bolt, &[colony], &[]);
    assert_eq!(kit::zone_of(&e, colony), Zone::Graveyard);
    let made = rats(&e);
    assert_eq!(made.len(), 3);
    for rat in made {
        assert_eq!(pt(&e, rat), (1, 1));
        assert!(keywords(&e, rat).contains(KeywordSet::CANT_BLOCK));
        assert_eq!(e.state().object(rat).unwrap().controller, P0);
    }
}

/// Destroyed without damage it leaves nothing.
#[test]
fn destroyed_undamaged_it_leaves_no_rat() {
    let murder = index::MURDER;
    let mut e = kit::game_now(SEED, &[card()], &[], &[murder], &[]);
    let colony = kit::obj(&e, P0, card());
    kit::float(&mut e, P0, &[(ManaColor::Black, 3)]);
    kit::cast_at(&mut e, P0, murder, &[colony], &[]);
    assert_eq!(kit::zone_of(&e, colony), Zone::Graveyard);
    assert!(rats(&e).is_empty());
}

/// "This creature can't block."
#[test]
fn it_can_t_block() {
    let bears = index::GRIZZLY_BEARS;
    let mut e = kit::game_now(SEED, &[bears], &[card(), bears], &[], &[]);
    let (mine, colony, theirs) = (
        kit::obj(&e, P0, bears),
        kit::obj(&e, P1, card()),
        kit::obj(&e, P1, bears),
    );
    let blocks = kit::attack(&mut e, &[mine]);
    assert!(kit::may_block(&blocks, theirs, mine));
    assert!(!kit::may_block(&blocks, colony, mine));
}

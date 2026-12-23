//! Kindle the Inner Flame: a copy for one turn, and again for three Elementals.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

const KINDLE: CardIndex = index::KINDLE_THE_INNER_FLAME;
const BEARS: CardIndex = index::GRIZZLY_BEARS;
const AIR: CardIndex = index::AIR_ELEMENTAL;
const FIRE: CardIndex = index::FIRE_ELEMENTAL;

fn every(e: &Engine<RegistryLookup>, card: CardIndex) -> Vec<ObjectId> {
    let all = e.state().zones.list(ZoneLocation::Battlefield).to_vec();
    let is = |id: &ObjectId| {
        e.state()
            .object(*id)
            .unwrap()
            .card
            .is_some_and(|c| c.index == card)
    };
    all.into_iter().filter(is).collect()
}

/// "Create a token that's a copy of target creature you control, except it has
/// haste and "At the beginning of the end step, sacrifice this token.""
#[test]
fn the_copy_has_haste_and_is_gone_at_the_end_step() {
    let mut e = kit::game_now(SEED, &[BEARS], &[BEARS], &[KINDLE], &[]);
    let bears = kit::obj(&e, P0, BEARS);
    kit::float(&mut e, P0, &[(ManaColor::Red, 4)]);
    kit::cast_at(&mut e, P0, KINDLE, &[bears], &[]);
    let copies = tokens_of(&e, P0);
    assert_eq!(copies.len(), 1);
    assert_eq!(pt(&e, copies[0]), (2, 2));
    kit::attack(&mut e, &copies);
    kit::through_combat(&mut e);
    assert_eq!(kit::life(&e, P1), 18);
    kit::next_main(&mut e, P1);
    assert!(tokens_of(&e, P0).is_empty());
    assert_eq!(kit::zone_of(&e, bears), Zone::Battlefield);
}

fn offered(e: &mut Engine<RegistryLookup>, spell: ObjectId) -> bool {
    kit::float(e, P0, &[(ManaColor::Red, 2)]);
    let Pending::Priority { legal, .. } = e.pending() else {
        panic!("priority expected, got {:?}", e.pending());
    };
    legal.castable.contains(&spell)
}

/// "Flashback—{1}{R}, Behold three Elementals": two on the battlefield and one
/// in hand will do, and the card is an Elemental that is not in hand itself.
#[test]
fn flashback_beholds_three_different_elementals() {
    let mut e = kit::game_now(SEED, &[AIR, AIR], &[], &[KINDLE, FIRE], &[]);
    let spell = kit::into_graveyard(&mut e, P0, KINDLE);
    let airs = every(&e, AIR);
    let fire = in_hand(&e, P0, FIRE).unwrap();
    assert!(offered(&mut e, spell));
    e.apply(P0, PlayerAction::CastSpell { card: spell })
        .unwrap();
    kit::resolve_with(&mut e, &[airs[0], airs[1], fire]);
    assert_eq!(tokens_of(&e, P0).len(), 1);
    assert_eq!(kit::zone_of(&e, spell), Zone::Exile);
    assert_eq!(kit::zone_of(&e, fire), Zone::Hand, "it was only shown");
    assert_eq!(kit::pool_total(&e, P0), 0);
}

#[test]
fn two_elementals_are_not_enough() {
    let mut e = kit::game_now(SEED, &[AIR], &[AIR], &[KINDLE, FIRE], &[]);
    let spell = kit::into_graveyard(&mut e, P0, KINDLE);
    assert!(!offered(&mut e, spell));
}

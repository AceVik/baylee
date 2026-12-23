//! Siren Stormtamer, played: it answers what is aimed at you or at a creature of yours, and nothing else.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("59c7496b-19a2-478b-b28f-6f153c2458ae")
}

/// Player 1 casts a Bolt at these; player 0 is asked next, with {U} floating.
fn bolted(
    mine: &[CardIndex],
    objects: impl Fn(&Engine<RegistryLookup>) -> Vec<ObjectId>,
    players: &[PlayerId],
) -> (Engine<RegistryLookup>, ObjectId) {
    let mut e = kit::game_now(SEED, mine, &[gray_ogre()], &[], &[lightning_bolt()]);
    let bolt = in_hand(&e, P1, lightning_bolt()).unwrap();
    kit::pass_once(&mut e);
    kit::float(&mut e, P1, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut e, P1, lightning_bolt());
    let aimed = objects(&e);
    kit::aim(&mut e, &aimed, players);
    kit::pass_once(&mut e);
    kit::float(&mut e, P0, &[(ManaColor::Blue, 1)]);
    (e, bolt)
}

#[test]
fn a_spell_at_you_is_countered() {
    let (mut e, bolt) = bolted(&[card()], |_| Vec::new(), &[P0]);
    let siren = kit::obj(&e, P0, card());
    activate(&mut e, P0, card(), 0);
    kit::aim(&mut e, &[bolt], &[]);
    assert_eq!(kit::zone_of(&e, siren), Zone::Graveyard, "a cost");
    kit::settle(&mut e);
    assert_eq!(kit::life(&e, P0), 20);
    assert_eq!(kit::zone_of(&e, bolt), Zone::Graveyard);
}

#[test]
fn a_spell_at_your_creature_is_countered() {
    let (mut e, bolt) = bolted(
        &[card(), index::GRIZZLY_BEARS],
        |e| vec![kit::obj(e, P0, index::GRIZZLY_BEARS)],
        &[],
    );
    let bears = kit::obj(&e, P0, index::GRIZZLY_BEARS);
    activate(&mut e, P0, card(), 0);
    kit::aim(&mut e, &[bolt], &[]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, bears), Zone::Battlefield);
}

/// "If the creature you control targeted by the target spell or ability
/// leaves the battlefield, that spell or ability is no longer a legal
/// target": sacrificed for its own rescue, the Siren counters nothing. The
/// Bolt has no target left either.
#[test]
fn what_is_aimed_elsewhere_is_no_target() {
    let theirs = |e: &Engine<RegistryLookup>| vec![kit::obj(e, P1, gray_ogre())];
    let (e, _) = bolted(&[card()], theirs, &[]);
    assert!(!kit::offered(&e, card(), P0, 0), "their own creature");
    let (e, _) = bolted(&[card()], |_| Vec::new(), &[P1]);
    assert!(!kit::offered(&e, card(), P0, 0), "their own face");
}

/// "Or ability": a Pyromancer's ping at you is answered the same way.
#[test]
fn an_ability_at_you_is_countered() {
    let tim = index::PRODIGAL_SORCERER;
    let mut e = kit::game_now(SEED, &[card()], &[tim], &[], &[]);
    kit::next_main(&mut e, P1);
    activate(&mut e, P1, tim, 0);
    kit::aim(&mut e, &[], &[P0]);
    let ping = *e.state().zones.list(ZoneLocation::Stack).last().unwrap();
    kit::pass_once(&mut e);
    kit::float(&mut e, P0, &[(ManaColor::Blue, 1)]);
    activate(&mut e, P0, card(), 0);
    kit::aim(&mut e, &[ping], &[]);
    kit::settle(&mut e);
    assert_eq!(kit::life(&e, P0), 20);
}

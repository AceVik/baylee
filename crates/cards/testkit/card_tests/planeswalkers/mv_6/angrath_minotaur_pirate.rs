//! Angrath, Minotaur Pirate: a broadside, a returning Pirate, and the crew's own
//! power against its captain.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("2737a78c-77ed-4bd0-ac0d-39ca2d816e83")
}

fn summon(e: &mut Engine<RegistryLookup>, loyalty: u16) -> ObjectId {
    kit::float(e, P0, &[(ManaColor::Black, 5), (ManaColor::Red, 1)]);
    kit::cast_at(e, P0, card(), &[], &[]);
    let angrath = kit::obj(e, P0, card());
    kit::set_counters(e, angrath, CounterKind::Loyalty, loyalty);
    angrath
}

/// "+2: 1 damage to target opponent or planeswalker and each creature that
/// player or that planeswalker's controller controls."
#[test]
fn the_plus_two_hits_an_opponent_and_their_creatures() {
    let (elf, giant) = (llanowar_elves(), index::HILL_GIANT);
    let mut e = kit::game_now(SEED, &[elf], &[elf, giant], &[card()], &[]);
    let (mine, theirs) = (kit::obj(&e, P0, elf), kit::obj(&e, P1, elf));
    let giant = kit::obj(&e, P1, giant);
    summon(&mut e, 5);
    kit::use_ability(&mut e, P0, card(), 0, &[], &[P1]);
    assert_eq!((kit::life(&e, P0), kit::life(&e, P1)), (20, 19));
    assert_eq!(kit::zone_of(&e, theirs), Zone::Graveyard);
    assert_eq!(kit::damage_on(&e, giant), 1);
    assert_eq!(kit::zone_of(&e, mine), Zone::Battlefield);
}

/// The same aimed at a planeswalker: the creatures are its controller's, here
/// your own, and no player is hurt.
#[test]
fn aimed_at_a_planeswalker_it_hits_its_controllers_creatures() {
    let elf = llanowar_elves();
    let mut e = kit::game_now(SEED, &[elf], &[elf], &[card()], &[]);
    let (mine, theirs) = (kit::obj(&e, P0, elf), kit::obj(&e, P1, elf));
    let angrath = summon(&mut e, 5);
    kit::use_ability(&mut e, P0, card(), 0, &[angrath], &[]);
    assert_eq!(
        e.state()
            .object(angrath)
            .unwrap()
            .counters
            .get(CounterKind::Loyalty),
        6
    );
    assert_eq!(kit::zone_of(&e, mine), Zone::Graveyard);
    assert_eq!(kit::zone_of(&e, theirs), Zone::Battlefield);
    assert_eq!((kit::life(&e, P0), kit::life(&e, P1)), (20, 20));
}

/// "−3: Return target Pirate card from your graveyard to the battlefield."
#[test]
fn the_minus_three_returns_a_pirate() {
    let (pirate, bears) = (index::WARKITE_MARAUDER, index::GRIZZLY_BEARS);
    let mut e = kit::game_now(SEED, &[], &[], &[card(), pirate, bears], &[]);
    let pirate = kit::into_graveyard(&mut e, P0, pirate);
    kit::into_graveyard(&mut e, P0, bears);
    summon(&mut e, 5);
    activate(&mut e, P0, card(), 1);
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("a target was expected: {:?}", e.pending());
    };
    assert_eq!(options, [pirate]);
    kit::aim(&mut e, &[pirate], &[]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, pirate), Zone::Battlefield);
}

/// "−11": the damage is the destroyed creatures' power, read as they were.
#[test]
fn the_minus_eleven_turns_their_power_on_them() {
    let (bears, giant) = (index::GRIZZLY_BEARS, index::HILL_GIANT);
    let mut e = kit::game_now(SEED, &[bears], &[bears, giant], &[card()], &[]);
    let (mine, giant) = (kit::obj(&e, P0, bears), kit::obj(&e, P1, giant));
    let theirs = kit::obj(&e, P1, bears);
    summon(&mut e, 11);
    activate(&mut e, P0, card(), 2);
    kit::aim_player(&mut e, P1);
    kit::settle(&mut e);
    for id in [theirs, giant] {
        assert_eq!(kit::zone_of(&e, id), Zone::Graveyard);
    }
    assert_eq!(kit::zone_of(&e, mine), Zone::Battlefield);
    assert_eq!(kit::life(&e, P1), 15);
}

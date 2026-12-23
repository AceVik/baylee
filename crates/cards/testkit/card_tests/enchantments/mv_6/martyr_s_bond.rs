//! Martyr's Bond: a creature costs a creature, the Bond itself an
//! enchantment.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("7de8ffa5-f6e5-4987-b3f8-6d6fc83f8fa8")
}

/// "Each opponent sacrifices a permanent of their choice that shares a card
/// type with it": only creatures are offered for a creature.
#[test]
fn a_dead_creature_costs_them_a_creature() {
    let (bears, giant, ring) = (index::GRIZZLY_BEARS, index::HILL_GIANT, index::SOL_RING);
    let mut e = kit::game_now(SEED, &[card(), bears], &[giant, bears, ring], &[], &[]);
    let own = kit::obj(&e, P0, bears);
    let theirs = [kit::obj(&e, P1, giant), kit::obj(&e, P1, bears)];
    bury(&mut e, &[own]);
    let (chooser, mut offered) = kit::card_choice(&mut e);
    offered.sort_unstable();
    let mut creatures = theirs.to_vec();
    creatures.sort_unstable();
    assert_eq!((chooser, offered), (P1, creatures), "and not the Sol Ring");
    kit::choose(&mut e, &[theirs[0]]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, theirs[0]), Zone::Graveyard);
    assert_eq!(kit::zone_of(&e, theirs[1]), Zone::Battlefield);
}

/// "This enchantment": the last thing it does is ask for an enchantment, which
/// player 1 has not got.
#[test]
fn the_bond_itself_asks_for_an_enchantment() {
    let mut e = kit::game_now(SEED, &[card()], &[index::HILL_GIANT], &[], &[]);
    let (bond, giant) = (
        kit::obj(&e, P0, card()),
        kit::obj(&e, P1, index::HILL_GIANT),
    );
    bury(&mut e, &[bond]);
    kit::pass_once(&mut e);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, giant), Zone::Battlefield);
}

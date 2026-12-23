//! Curse of Echoes, played: every other player decides, then the copies are made.

use super::*;
use baylee_card_testkit::card_tests::{legends_kit as kit, seats_kit as seats};
use baylee_core::generated::index;
use kit::{P0, P1};
use seats::P2;

fn card() -> CardIndex {
    card_index("c99bac4b-7eec-4fdf-b344-0cf9639ff073")
}

/// Player 1 is enchanted, holds two spells and has the turn.
fn cursed() -> Engine<RegistryLookup> {
    let mut e = seats::table(
        SEED,
        &[
            (&[], &[card(), index::LIGHTNING_BOLT]),
            (&[], &[index::LIGHTNING_BOLT, index::GRIZZLY_BEARS]),
            (&[], &[]),
        ],
    );
    kit::float(&mut e, P0, &[(ManaColor::Blue, 5)]);
    kit::cast_at(&mut e, P0, card(), &[], &[P1]);
    seats::main_of(&mut e, P1);
    e
}

#[test]
fn each_other_player_may_copy_and_aim_again() {
    let mut e = cursed();
    kit::float(&mut e, P1, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut e, P1, index::LIGHTNING_BOLT);
    kit::aim(&mut e, &[], &[P0]);
    assert_eq!(
        kit::until_asked(&mut e),
        P2,
        "next in turn order after the caster"
    );
    seats::answer(&mut e, P2, true);
    seats::answer(&mut e, P0, true);
    let Pending::ChooseTargets { player, .. } = e.pending() else {
        panic!("new targets for the copy: {:?}", e.pending());
    };
    assert_eq!(*player, P2);
    kit::aim(&mut e, &[], &[P1]);
    let Pending::ChooseTargets { player, .. } = e.pending() else {
        panic!("new targets for the copy: {:?}", e.pending());
    };
    assert_eq!(*player, P0);
    kit::aim(&mut e, &[], &[P2]);
    kit::settle(&mut e);
    assert_eq!(seats::lives(&e), [17, 17, 17]);
}

#[test]
fn a_player_who_declines_gets_no_copy() {
    let mut e = cursed();
    kit::float(&mut e, P1, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut e, P1, index::LIGHTNING_BOLT);
    kit::aim(&mut e, &[], &[P0]);
    kit::until_asked(&mut e);
    seats::answer(&mut e, P2, false);
    seats::answer(&mut e, P0, false);
    kit::settle(&mut e);
    assert_eq!(seats::lives(&e), [17, 20, 20], "the bolt alone");
}

#[test]
fn neither_a_creature_spell_nor_another_players_spell_wakes_it() {
    let mut e = cursed();
    kit::float(&mut e, P1, &[(ManaColor::Green, 2)]);
    kit::cast_at(&mut e, P1, index::GRIZZLY_BEARS, &[], &[]);
    assert!(stack_is_empty(&e));
    seats::priority_of(&mut e, P0);
    kit::float(&mut e, P0, &[(ManaColor::Red, 1)]);
    kit::cast_at(&mut e, P0, index::LIGHTNING_BOLT, &[], &[P1]);
    assert_eq!(seats::lives(&e), [20, 17, 20]);
}

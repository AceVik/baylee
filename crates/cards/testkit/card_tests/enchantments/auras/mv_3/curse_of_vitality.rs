//! Curse of Vitality, played: you are paid, and so is an opponent who attacks that player.

use super::*;
use baylee_card_testkit::card_tests::{legends_kit as kit, seats_kit as seats};
use baylee_core::generated::index;
use kit::{P0, P1};
use seats::P2;

fn card() -> CardIndex {
    card_index("6d2eb412-e09b-4ab3-8653-b458e9f38eff")
}

/// Player 1 is enchanted and attacked by player 2.
fn attacked() -> (Engine<RegistryLookup>, ObjectId) {
    seats::cursed_and_attacked(
        card(),
        &[(ManaColor::White, 3)],
        [&[], &[], &[]],
        &[index::LIGHTNING_BOLT],
    )
}

#[test]
fn you_and_the_attacking_opponent_each_do_it() {
    let (mut e, _) = attacked();
    let before = seats::lives(&e);
    kit::settle(&mut e);
    let after = seats::lives(&e);
    assert_eq!(after, [before[0] + 2, before[1], before[2] + 2]);
}

#[test]
fn an_opponent_whose_attacker_is_gone_does_nothing() {
    let (mut e, bears) = attacked();
    let before = seats::lives(&e);
    seats::priority_of(&mut e, P2);
    kit::float(&mut e, P2, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut e, P2, index::LIGHTNING_BOLT);
    kit::aim(&mut e, &[bears], &[]);
    kit::settle(&mut e);
    let after = seats::lives(&e);
    assert_eq!(after, [before[0] + 2, before[1], before[2]]);
}

#[test]
fn your_own_attack_pays_you_once() {
    let mut e = seats::table(
        SEED,
        &[(&[index::GRIZZLY_BEARS], &[card()]), (&[], &[]), (&[], &[])],
    );
    kit::float(&mut e, P0, &[(ManaColor::White, 3)]);
    kit::cast_at(&mut e, P0, card(), &[], &[P1]);
    let bears = kit::obj(&e, P0, index::GRIZZLY_BEARS);
    seats::attack(&mut e, &[(bears, Defender::Player(P1))]);
    let before = seats::lives(&e);
    kit::settle(&mut e);
    let after = seats::lives(&e);
    assert_eq!(after, [before[0] + 2, before[1], before[2]]);
}

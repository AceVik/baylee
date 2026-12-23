//! Valiant Rescuer, played: the first other card you cycle each turn, and only if it was there to see it.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use kit::P0;

fn card() -> CardIndex {
    card_index("c9de9f0b-bf07-4171-b54d-69033424a212")
}

#[test]
fn the_second_card_cycled_in_a_turn_is_silent() {
    let mut e = kit::game_now(SEED, &[card()], &[], &[card(), card(), card()], &[]);
    for expected in [1, 1] {
        kit::float(&mut e, P0, &[(ManaColor::White, 2)]);
        cycle(&mut e);
        assert_eq!(tokens_of(&e, P0).len(), expected);
    }
    kit::next_main(&mut e, P0);
    kit::float(&mut e, P0, &[(ManaColor::White, 2)]);
    cycle(&mut e);
    assert_eq!(tokens_of(&e, P0).len(), 2, "another turn");
}

#[test]
fn a_rescuer_who_comes_after_the_first_cycling_missed_it() {
    let mut e = kit::game_now(SEED, &[], &[], &[card(), card(), card()], &[]);
    kit::float(&mut e, P0, &[(ManaColor::White, 2)]);
    cycle(&mut e);
    kit::float(&mut e, P0, &[(ManaColor::White, 2)]);
    kit::cast_at(&mut e, P0, card(), &[], &[]);
    kit::float(&mut e, P0, &[(ManaColor::White, 2)]);
    cycle(&mut e);
    assert!(tokens_of(&e, P0).is_empty(), "the second card this turn");
}

/// Cycles a Rescuer from player 0's hand.
fn cycle(e: &mut Engine<RegistryLookup>) {
    let id = in_hand(e, P0, card()).unwrap();
    let Pending::Priority { legal, .. } = e.pending().clone() else {
        panic!("priority expected, got {:?}", e.pending())
    };
    let (source, ability_index) = *legal
        .abilities
        .iter()
        .find(|(object, _)| *object == id)
        .expect("cycling is offered");
    e.apply(
        P0,
        PlayerAction::ActivateAbility {
            source,
            ability_index,
        },
    )
    .unwrap();
    kit::settle(e);
}

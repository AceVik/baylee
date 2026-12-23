//! Archive Trap, played: free once an opponent has searched their own library.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_card_testkit::card_tests::seats_kit::{P2, main_of, priority_of, table};
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("d412b175-2365-4b2c-a8f5-3e4e9d06280d")
}

fn library(e: &Engine<RegistryLookup>, seat: PlayerId) -> usize {
    e.state().zones.list(ZoneLocation::Library(seat)).len()
}

/// Player 1 casts Rampant Growth in their own turn and finds nothing or something.
fn search(e: &mut Engine<RegistryLookup>, find: bool) {
    kit::float(e, P1, &[(ManaColor::Green, 2)]);
    cast_with_floating(e, P1, index::RAMPANT_GROWTH);
    kit::card_choice(e);
    let Pending::ChooseCards { options, .. } = e.pending().clone() else {
        unreachable!()
    };
    kit::choose(e, if find { &options[..1] } else { &[] });
    kit::settle(e);
}

#[test]
fn a_search_that_found_nothing_makes_it_free_and_the_target_need_not_have_searched() {
    let mut e = table(
        SEED,
        &[
            (&[], &[card()]),
            (&[], &[index::RAMPANT_GROWTH]),
            (&[], &[]),
        ],
    );
    main_of(&mut e, P1);
    search(&mut e, false);
    priority_of(&mut e, P0);
    let (second, third) = (library(&e, P1), library(&e, P2));
    cast_with_floating(&mut e, P0, card());
    kit::aim(&mut e, &[], &[P2]);
    kit::settle(&mut e);
    assert_eq!(library(&e, P2), third - 13);
    assert_eq!(library(&e, P1), second);
}

#[test]
fn your_own_search_does_not_count_nor_does_the_turn_before() {
    let mut e = kit::game_now(
        SEED,
        &[],
        &[],
        &[card(), index::RAMPANT_GROWTH],
        &[index::RAMPANT_GROWTH],
    );
    kit::float(&mut e, P0, &[(ManaColor::Green, 2)]);
    cast_with_floating(&mut e, P0, index::RAMPANT_GROWTH);
    kit::card_choice(&mut e);
    kit::choose(&mut e, &[]);
    kit::settle(&mut e);
    assert!(!kit::castable(&e, P0, card()), "you are not an opponent");
    kit::next_main(&mut e, P1);
    priority_of(&mut e, P0);
    assert!(
        !kit::castable(&e, P0, card()),
        "nobody has searched this turn"
    );
    main_of(&mut e, P1);
    kit::next_main(&mut e, P1);
    search(&mut e, true);
    priority_of(&mut e, P0);
    assert!(kit::castable(&e, P0, card()));
    kit::next_main(&mut e, P0);
    assert!(!kit::castable(&e, P0, card()), "that was last turn");
}

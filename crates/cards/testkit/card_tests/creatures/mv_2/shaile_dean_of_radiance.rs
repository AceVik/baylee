//! Shaile, Dean of Radiance and Embrose, Dean of Shadow: counters for the
//! newcomers, and a card for each that dies with one.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("b0907441-30fe-436a-b29c-585b57eabfc3")
}

/// Casts a half of the card in player 0's hand: 0 is the first.
#[track_caller]
fn cast_half(e: &mut Engine<RegistryLookup>, face: usize) {
    cast_with_floating(e, P0, card());
    if matches!(e.pending(), Pending::ChooseCastMode { .. }) {
        let half = choose_cast_kind(e, CastModeKind::Face(face));
        e.apply(P0, PlayerAction::ChooseMode(half)).unwrap();
    }
}

/// "Each creature that entered the battlefield under your control this turn":
/// the Elves cast now, not the Bears that were there.
#[test]
fn shaile_gives_the_newcomers_a_counter() {
    let bears = index::GRIZZLY_BEARS;
    let mut e = kit::game_now(SEED, &[card(), bears], &[], &[index::LLANOWAR_ELVES], &[]);
    kit::cast_at(&mut e, P0, index::LLANOWAR_ELVES, &[], &[]);
    kit::use_ability(&mut e, P0, card(), 0, &[], &[]);
    let on = |c| counters_on(&e, kit::obj(&e, P0, c), CounterKind::P1P1);
    assert_eq!(on(index::LLANOWAR_ELVES), 1);
    assert_eq!((on(bears), on(card())), (0, 0));
}

/// Embrose's 2 damage kills the Elves with their counter on, and that draws;
/// the Bears live.
#[test]
fn embrose_draws_for_the_dead_with_a_counter() {
    let board = [index::LLANOWAR_ELVES, index::GRIZZLY_BEARS];
    for (victim, dies) in [(index::LLANOWAR_ELVES, true), (index::GRIZZLY_BEARS, false)] {
        let mut e = kit::game_now(SEED, &board, &[], &[card()], &[]);
        cast_half(&mut e, 1);
        kit::settle(&mut e);
        kit::next_main(&mut e, P0);
        let target = kit::obj(&e, P0, victim);
        let held = kit::cards_in_hand(&e, P0);
        kit::use_ability(&mut e, P0, card(), 0, &[target], &[]);
        assert_eq!(kit::zone_of(&e, target) == Zone::Graveyard, dies);
        assert_eq!(kit::cards_in_hand(&e, P0), held + usize::from(dies));
        if !dies {
            assert_eq!(pt(&e, target), (3, 3));
        }
    }
}

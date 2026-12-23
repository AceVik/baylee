//! Malik: two secret choices among one player's creatures, and a Treasure for
//! each creature that goes.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

const BEARS: CardIndex = index::GRIZZLY_BEARS;
const WURM: CardIndex = index::CRAW_WURM;
const RING: CardIndex = index::SOL_RING;

fn card() -> CardIndex {
    card_index("416608a1-89a4-44ce-8fd0-fab6b023d3d4")
}

/// Malik enters under seat 0 over a Bears, a Wurm and a Sol Ring of seat 1's;
/// seat 0 names `mine` and seat 1 `theirs`, and both are carried out.
#[track_caller]
fn scheme(mine: CardIndex, theirs: CardIndex) -> Engine<RegistryLookup> {
    let mut e = kit::game_now(SEED, &[], &[BEARS, WURM, RING], &[card()], &[]);
    kit::float(
        &mut e,
        P0,
        &[
            (ManaColor::Red, 3),
            (ManaColor::White, 1),
            (ManaColor::Black, 1),
        ],
    );
    cast_with_floating(&mut e, P0, card());
    pass_until(&mut e, |e| !matches!(e.pending(), Pending::Priority { .. }));
    if matches!(e.pending(), Pending::ChooseTargets { .. }) {
        kit::aim(&mut e, &[], &[P1]);
        pass_until(&mut e, |e| {
            matches!(e.pending(), Pending::ChooseCards { .. })
        });
    }
    for (seat, pick) in [(P0, mine), (P1, theirs)] {
        let Pending::ChooseCards {
            player, options, ..
        } = e.pending().clone()
        else {
            panic!("{seat:?} was to choose: {:?}", e.pending());
        };
        assert_eq!((player, options.len()), (seat, 2), "creatures and no Ring");
        assert!(e.held_choices().is_empty());
        let pick = kit::obj(&e, P1, pick);
        e.apply(
            seat,
            PlayerAction::ChooseObjects {
                objects: vec![pick],
            },
        )
        .expect("the choice came out of the offer");
    }
    kit::settle(&mut e);
    e
}

fn treasures(e: &Engine<RegistryLookup>) -> usize {
    let board = e.state().battlefield_view();
    board
        .into_iter()
        .filter(|id| {
            e.state().object(*id).is_some_and(|o| {
                o.controller == P0
                    && o.characteristics()
                        .subtypes
                        .contains(&baylee_core::generated::subtypes::artifact::TREASURE)
            })
        })
        .count()
}

/// Different creatures: both are sacrificed, for two Treasures.
#[test]
fn two_choices_cost_two_creatures() {
    let e = scheme(WURM, BEARS);
    assert!(on_battlefield(&e, P1, WURM).is_none());
    assert!(on_battlefield(&e, P1, BEARS).is_none());
    kit::obj(&e, P1, RING);
    assert_eq!(treasures(&e), 2);
}

/// The same creature: one sacrifice, one Treasure.
#[test]
fn the_same_choice_costs_one() {
    let e = scheme(WURM, WURM);
    assert!(on_battlefield(&e, P1, WURM).is_none());
    kit::obj(&e, P1, BEARS);
    assert_eq!(treasures(&e), 1);
}

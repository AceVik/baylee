//! Wildfire Devils: a player picked at random gives up a spell, and its copy
//! is cast by the Devils' controller.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("b446b485-c10b-4175-bb49-16ac2f9e7718")
}

/// Answers one resolution of the trigger: whoever the dice named exiles a
/// Shock of their own, and the Devils' controller casts its copy at P1 (or
/// declines). Returns the exiled card.
#[track_caller]
fn one_trigger(e: &mut Engine<RegistryLookup>, casts: bool) -> ObjectId {
    let (named, options) = kit::card_choice(e);
    let shock = options[0];
    assert_eq!(options.len(), 1, "only instants and sorceries: {options:?}");
    assert_eq!(
        e.state().object(shock).unwrap().owner,
        named,
        "their own card"
    );
    kit::choose(e, &[shock]);
    let (caster, offered) = kit::card_choice(e);
    assert_eq!(
        (caster, offered),
        (P0, vec![shock]),
        "you may cast the copy"
    );
    kit::choose(
        e,
        if casts {
            std::slice::from_ref(&shock)
        } else {
            &[]
        },
    );
    if casts {
        kit::aim(e, &[], &[P1]);
    }
    kit::settle(e);
    assert_eq!(
        kit::zone_of(e, shock),
        Zone::Exile,
        "the card itself stays exiled"
    );
    shock
}

/// A game with a Shock and a creature card in each graveyard: whomever the
/// dice name, exactly one card may be exiled.
fn two_graveyards(board: &[CardIndex], hand: &[CardIndex]) -> Engine<RegistryLookup> {
    let (bears, shock) = (index::GRIZZLY_BEARS, index::SHOCK);
    let mine = [&[shock, bears], hand].concat();
    let mut e = kit::game_now(SEED, board, &[], &mine, &[shock, bears]);
    for seat in [P0, P1] {
        kit::into_graveyard(&mut e, seat, shock);
        kit::into_graveyard(&mut e, seat, bears);
    }
    e
}

/// "When this creature enters": the copy is cast for nothing and hurts P1.
#[test]
fn entering_copies_a_random_players_spell() {
    let mut e = two_graveyards(&[], &[card()]);
    kit::float(&mut e, P0, &[(ManaColor::Red, 4)]);
    cast_with_floating(&mut e, P0, card());
    one_trigger(&mut e, true);
    assert_eq!((kit::life(&e, P0), kit::life(&e, P1)), (20, 18));
}

/// "And at the beginning of your upkeep": not on the opponent's, and "you may
/// cast the copy" is a real choice.
#[test]
fn your_upkeep_does_it_again_and_the_copy_may_be_declined() {
    let mut e = two_graveyards(&[card()], &[]);
    reach_their_main_phase(&mut e, P1);
    for seat in [P0, P1] {
        assert!(
            in_graveyard(&e, seat, index::SHOCK).is_some(),
            "not their upkeep"
        );
    }
    one_trigger(&mut e, false);
    assert_eq!(e.state().turn.active, P0);
    assert_eq!((kit::life(&e, P0), kit::life(&e, P1)), (20, 20));
}

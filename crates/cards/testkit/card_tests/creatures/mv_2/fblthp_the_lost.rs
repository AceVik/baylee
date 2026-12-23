//! Fblthp, the Lost: two cards when he comes out of your library, and back
//! into it when a spell points at him.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("ba5a7ac0-b625-42e9-af05-2680a01a95ed")
}

/// How many cards P0 drew while `come` put him onto the battlefield; `hand` is
/// what the way itself takes from the hand.
fn drew(
    e: &mut Engine<RegistryLookup>,
    hand: usize,
    come: fn(&mut Engine<RegistryLookup>),
) -> usize {
    let before = kit::cards_in_hand(e, P0) - hand;
    come(e);
    kit::settle(e);
    assert!(on_battlefield(e, P0, card()).is_some());
    kit::cards_in_hand(e, P0) - before
}

fn cast_him(e: &mut Engine<RegistryLookup>) {
    kit::float(e, P0, &[(ManaColor::Blue, 2)]);
    let id = in_hand(e, P0, card()).unwrap_or_else(|| kit::top_of(e, P0, 1)[0]);
    e.apply(P0, PlayerAction::CastSpell { card: id }).unwrap();
}

/// Proteus Staff puts Squire under the library and Fblthp, on top of it, onto
/// the battlefield.
fn reveal_him(e: &mut Engine<RegistryLookup>) {
    let squire = kit::obj(e, P0, index::SQUIRE);
    kit::float(e, P0, &[(ManaColor::Blue, 3)]);
    activate(e, P0, index::PROTEUS_STAFF, 0);
    kit::aim(e, &[squire], &[]);
}

#[test]
fn he_draws_two_only_out_of_your_library() {
    let mut e = kit::game_now(SEED, &[], &[], &[card()], &[]);
    assert_eq!(drew(&mut e, 1, cast_him), 1, "cast from the hand");

    let mut e = kit::game_now(SEED, &[index::FUTURE_SIGHT], &[], &[card()], &[]);
    kit::put_on_top(&mut e, P0, card());
    assert_eq!(drew(&mut e, 0, cast_him), 2, "cast from the library");

    let staff = [index::PROTEUS_STAFF, index::SQUIRE];
    let mut e = kit::game_now(SEED, &staff, &[], &[card()], &[]);
    kit::put_on_top(&mut e, P0, card());
    assert_eq!(drew(&mut e, 0, reveal_him), 2, "entered from the library");
}

/// A spell that targets him loses him to the library before it resolves; an
/// ability that targets him does nothing of the kind.
#[test]
fn a_spell_that_targets_him_gets_lost() {
    let board = [card(), index::ICY_MANIPULATOR];
    let mut e = kit::game_now(SEED, &board, &[], &[index::SHOCK], &[]);
    let lost = kit::obj(&e, P0, card());
    kit::float(&mut e, P0, &[(ManaColor::Red, 2)]);
    activate(&mut e, P0, index::ICY_MANIPULATOR, 0);
    kit::aim(&mut e, &[lost], &[]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, lost), Zone::Battlefield, "an ability");

    let size = library_size(&e, P0);
    cast_with_floating(&mut e, P0, index::SHOCK);
    kit::aim(&mut e, &[lost], &[]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, lost), Zone::Library);
    assert_eq!(library_size(&e, P0), size + 1);
}

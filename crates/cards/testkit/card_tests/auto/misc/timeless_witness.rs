//! Timeless Witness, played: "When this creature enters, return target card
//! from your graveyard to your hand. Eternalize {5}{G}{G}".
//!
//! The return is no "may". Below rules revision 6 the card has no abilities.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::color::{Color, ColorSet};
use baylee_core::generated::{index, subtypes::creature};
use lk::{P0, P1};

fn timeless_witness() -> CardIndex {
    card_index("a52a06aa-56fc-4845-bbcd-a54f16369b34")
}

/// Player 0 in their main phase with mana, the Witness in hand and Grizzly
/// Bears in their graveyard; Serra Angel is in player 1's.
#[track_caller]
fn game(revision: u16) -> (Engine<RegistryLookup>, ObjectId) {
    let mut e = lk::game_at(
        revision,
        SEED,
        &[],
        &[],
        &[timeless_witness(), index::GRIZZLY_BEARS],
        &[index::SERRA_ANGEL],
    );
    lk::float(&mut e, P0, &ManaColor::ALL.map(|color| (color, 5)));
    let bears = lk::into_graveyard(&mut e, P0, index::GRIZZLY_BEARS);
    lk::into_graveyard(&mut e, P1, index::SERRA_ANGEL);
    (e, bears)
}

/// Passes to the trigger's target question, which has to be answered and
/// offers only cards of player 0's graveyard, and answers it with `card`.
#[track_caller]
fn returns(e: &mut Engine<RegistryLookup>, card: ObjectId) {
    pass_until(e, |e| matches!(e.pending(), Pending::ChooseTargets { .. }));
    let Pending::ChooseTargets {
        player,
        options,
        min,
        ..
    } = e.pending().clone()
    else {
        unreachable!()
    };
    assert_eq!((player, options, min), (P0, vec![card], 1));
    lk::aim(e, &[card], &[]);
    lk::settle(e);
    assert_eq!(lk::zone_of(e, card), Zone::Hand);
}

#[test]
fn timeless_witness_returns_a_card_of_your_graveyard() {
    let (mut e, bears) = game(6);
    cast_with_floating(&mut e, P0, timeless_witness());
    returns(&mut e, bears);

    let (mut e, bears) = game(5);
    lk::cast_at(&mut e, P0, timeless_witness(), &[], &[]);
    assert_eq!(lk::zone_of(&e, bears), Zone::Graveyard);
}

/// The token is a copy with both abilities, so it returns a card too.
#[test]
fn timeless_witness_eternalizes_into_a_black_four_four_zombie() {
    let (mut e, bears) = game(6);
    let card = lk::into_graveyard(&mut e, P0, timeless_witness());
    activate(&mut e, P0, timeless_witness(), 0);
    assert_eq!(lk::zone_of(&e, card), Zone::Exile, "the cost");
    returns(&mut e, bears);
    let [token] = tokens_of(&e, P0)[..] else {
        panic!("one token was expected");
    };
    let token = e.state().object(token).unwrap().characteristics();
    assert_eq!(pt(&e, tokens_of(&e, P0)[0]), (4, 4));
    assert_eq!(token.colors, ColorSet::from_slice(&[Color::Black]));
    for kind in [creature::ZOMBIE, creature::HUMAN, creature::SHAMAN] {
        assert!(token.subtypes.contains(kind), "{kind:?}");
    }

    let (mut e, _) = game(5);
    let card = lk::into_graveyard(&mut e, P0, timeless_witness());
    assert!(
        priority_offer(&e)
            .abilities
            .iter()
            .all(|(id, _)| *id != card),
        "no eternalize before the card was finished"
    );
}

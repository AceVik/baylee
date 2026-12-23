//! Costs in the card tests: one way of casting among several, and what a
//! question about a cost asks.
//!
//! Nothing here knows a card (see `legends_kit`).

use super::legends_kit as lk;
#[allow(clippy::wildcard_imports)] // the card tests' own vocabulary
use super::*;

/// Casts the card `spell` the way `kind` names. A cast with one way to pay
/// asks for no way; the next question is left open.
#[track_caller]
pub fn cast_object_as(
    e: &mut Engine<RegistryLookup>,
    seat: PlayerId,
    spell: ObjectId,
    kind: CastModeKind,
) {
    e.apply(seat, PlayerAction::CastSpell { card: spell })
        .expect("the card is castable");
    if matches!(e.pending(), Pending::ChooseCastMode { .. }) {
        let slot = choose_cast_kind(e, kind);
        e.apply(seat, PlayerAction::ChooseMode(slot))
            .expect("the way was offered");
    }
}

/// [`cast_object_as`] for a card of the hand; answers the card.
#[track_caller]
pub fn cast_as(
    e: &mut Engine<RegistryLookup>,
    seat: PlayerId,
    card: CardIndex,
    kind: CastModeKind,
) -> ObjectId {
    let spell = in_hand(e, seat, card).expect("the card is in hand");
    cast_object_as(e, seat, spell, kind);
    spell
}

/// The question about cards that is out: who, for what, how many, of which.
#[track_caller]
pub fn asked(e: &Engine<RegistryLookup>) -> (PlayerId, ChoicePrompt, (u8, u8), Vec<ObjectId>) {
    let Pending::ChooseCards {
        player,
        prompt,
        min,
        max,
        options,
        ..
    } = e.pending().clone()
    else {
        panic!("a question about cards was expected, got {:?}", e.pending());
    };
    (player, prompt, (min, max), options)
}

/// The question for a number that is out: who, why, and between what.
#[track_caller]
pub fn number(
    e: &Engine<RegistryLookup>,
) -> (PlayerId, baylee_engine::choice::NumberPrompt, (u32, u32)) {
    let Pending::ChooseNumber {
        player,
        reason,
        min,
        max,
    } = e.pending().clone()
    else {
        panic!("a number was expected, got {:?}", e.pending());
    };
    (player, reason, (min, max))
}

/// Answers the question for a number.
#[track_caller]
pub fn say(e: &mut Engine<RegistryLookup>, n: u32) {
    let (player, _, (min, max)) = number(e);
    assert!((min..=max).contains(&n), "{n} is not in {min}..={max}");
    e.apply(player, PlayerAction::ChooseNumber(n))
        .expect("the number was offered");
}

/// Passes priority until `seat` holds it.
#[track_caller]
pub fn priority_to(e: &mut Engine<RegistryLookup>, seat: PlayerId) {
    pass_until(
        e,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == seat),
    );
}

/// `spell` is on the stack and nothing is left to answer or in the pool.
#[track_caller]
pub fn is_cast(e: &Engine<RegistryLookup>, seat: PlayerId, spell: ObjectId) {
    assert!(
        matches!(e.pending(), Pending::Priority { player, .. } if *player == seat),
        "the cast is over: {:?}",
        e.pending()
    );
    assert_eq!(lk::zone_of(e, spell), Zone::Stack);
    assert_eq!(lk::pool_total(e, seat), 0, "all of the mana was spent");
}

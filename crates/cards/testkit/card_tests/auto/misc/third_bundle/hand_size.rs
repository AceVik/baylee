//! Cards that change how many cards a player may keep at the cleanup step
//! (CR 402.2, 514.1). Below rules revision 6 they were stubs.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;
use lk::{P0, P1};

/// How many of seven cards in hand player 0 discards at the cleanup step with
/// `card` on the battlefield.
fn discarded_of_seven(revision: u16, card: CardIndex) -> usize {
    let hand = [index::LIGHTNING_BOLT; 7];
    let mut e = lk::game_at(revision, SEED, &[card], &[], &hand, &[]);
    lk::walk_paying(&mut e, |e| lk::in_own_main(e, P1))
}

/// Thought Nibbler (ODY #109), Thought Eater (ODY #108) and Thought Devourer
/// (ODY #107): "Flying. Your maximum hand size is reduced by two", three and
/// four.
#[test]
fn thoughts_take_from_the_hand_size() {
    for (card, less) in [
        (index::THOUGHT_NIBBLER, 2),
        (index::THOUGHT_EATER, 3),
        (index::THOUGHT_DEVOURER, 4),
    ] {
        assert_eq!(discarded_of_seven(5, card), 0);
        let now = baylee_core::preset::RULES_REVISION;
        assert_eq!(discarded_of_seven(now, card), less);
    }
}

/// Recycle (TMP #247): "Skip your draw step. Whenever you play a card, draw a
/// card. Your maximum hand size is two." A land and a spell bring a card each;
/// of the four cards then held two are discarded, and no draw step adds one.
#[test]
fn recycle_draws_for_each_card_played() {
    let bolt = index::LIGHTNING_BOLT;
    let mut e = lk::game_now(
        SEED,
        &[index::RECYCLE],
        &[],
        &[plains(), index::MEMNITE, bolt, bolt],
        &[],
    );
    let land = in_hand(&e, P0, plains()).unwrap();
    e.apply(P0, PlayerAction::PlayLand { card: land }).unwrap();
    lk::settle(&mut e);
    assert_eq!(lk::cards_in_hand(&e, P0), 4, "one played, one drawn");
    cast_with_floating(&mut e, P0, index::MEMNITE);
    lk::settle(&mut e);
    assert_eq!(lk::cards_in_hand(&e, P0), 4);
    assert_eq!(lk::walk_paying(&mut e, |e| lk::in_own_main(e, P1)), 2);
    lk::walk_paying(&mut e, |e| lk::in_own_main(e, P0));
    assert_eq!(lk::cards_in_hand(&e, P0), 2, "the draw step was skipped");
}

/// Anvil of Bogardan (VIS #141): "Players have no maximum hand size. At the
/// beginning of each player's draw step, that player draws an additional card,
/// then discards a card."
#[test]
fn anvil_of_bogardan_turns_a_card_over_and_keeps_every_hand() {
    let bolt = index::LIGHTNING_BOLT;
    let draw_step = |e: &mut Engine<RegistryLookup>| {
        lk::walk_paying(e, |e| lk::in_own_main(e, P0));
    };
    let mut e = lk::game_at_with(
        baylee_core::preset::RULES_REVISION,
        SEED,
        &[index::ANVIL_OF_BOGARDAN],
        &[],
        &[bolt; 9],
        &[bolt],
        draw_step,
    );
    let graveyard = |e: &Engine<RegistryLookup>, seat| {
        e.state().zones.list(ZoneLocation::Graveyard(seat)).len()
    };
    // The first turn has a draw step with no draw of its own (CR 103.8a).
    assert_eq!((lk::cards_in_hand(&e, P0), graveyard(&e, P0)), (9, 1));
    assert_eq!(lk::walk_paying(&mut e, |e| lk::in_own_main(e, P1)), 0);
    assert_eq!((lk::cards_in_hand(&e, P1), graveyard(&e, P1)), (2, 1));

    let mut e = lk::game_at(5, SEED, &[index::ANVIL_OF_BOGARDAN], &[], &[bolt; 9], &[]);
    assert_eq!(lk::walk_paying(&mut e, |e| lk::in_own_main(e, P1)), 2);
}

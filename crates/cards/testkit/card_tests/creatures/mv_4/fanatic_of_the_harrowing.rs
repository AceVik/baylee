//! Fanatic of the Harrowing: everyone discards, and only your own discard
//! draws.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("878e5e0d-beb9-4f8d-a640-62140c907e52")
}

/// Casts it with these other cards in the two hands; the cards in hand after.
#[track_caller]
fn cards_left(yours: &[CardIndex], theirs: &[CardIndex]) -> (usize, usize) {
    let mut hand = yours.to_vec();
    hand.push(card());
    let mut e = kit::game_now(SEED, &[], &[], &hand, theirs);
    let pick: Vec<ObjectId> = [P0, P1]
        .iter()
        .filter_map(|p| in_hand(&e, *p, index::GRIZZLY_BEARS))
        .collect();
    kit::float(
        &mut e,
        P0,
        &[(ManaColor::Black, 1), (ManaColor::Colorless, 3)],
    );
    cast_with_floating(&mut e, P0, card());
    kit::resolve_with(&mut e, &pick);
    (kit::cards_in_hand(&e, P0), kit::cards_in_hand(&e, P1))
}

/// "Each player discards a card. If you discarded a card this way, draw a
/// card."
#[test]
fn only_your_discard_draws() {
    let bears = index::GRIZZLY_BEARS;
    assert_eq!(cards_left(&[bears], &[bears]), (1, 0));
    assert_eq!(cards_left(&[], &[bears]), (0, 0), "nothing discarded");
}

//! Fevered Visions: everybody draws at their end step, and an opponent with a
//! full hand burns for it.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("70763549-4b4e-4cb8-8c02-0639ba18bb1a")
}

/// Plays a round in which P1 starts with `hand` cards: P1's hand and the life
/// totals afterwards.
fn round(hand: usize) -> (usize, [i32; 2]) {
    let theirs = vec![index::HILL_GIANT; hand];
    let mine = [index::HILL_GIANT; 5];
    let mut e = kit::game_now(SEED, &[card()], &[], &mine, &theirs);
    reach_their_main_phase(&mut e, P1);
    assert_eq!(kit::cards_in_hand(&e, P0), 6, "your own end step draws too");
    assert_eq!(kit::cards_in_hand(&e, P1), hand + 1, "their draw step");
    kit::next_main(&mut e, P0);
    let lives = [P0, P1].map(|p| kit::life(&e, p));
    (kit::cards_in_hand(&e, P1), lives)
}

/// The fourth card may be the very one drawn from it; your own full hand costs
/// nothing.
#[test]
fn four_cards_after_the_draw_burn_an_opponent() {
    assert_eq!(round(2), (4, [20, 18]));
    assert_eq!(round(1), (3, [20, 20]), "three cards are safe");
}

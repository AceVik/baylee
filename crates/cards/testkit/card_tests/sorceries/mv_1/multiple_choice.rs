//! Multiple Choice, played: each X has its answer, and four or more is all of them.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("b4d23acf-ff1f-4a6a-9ede-2667a99e9665")
}

/// Casts it for `x`; returns the cards in hand, whether their creature stayed and your tokens.
fn answer(x: u32) -> (usize, bool, usize) {
    let mut e = kit::game_now(SEED, &[], &[gray_ogre()], &[card()], &[]);
    let ogre = kit::obj(&e, P1, gray_ogre());
    kit::float(&mut e, P0, &[(ManaColor::Blue, x + 1)]);
    kit::announce(&mut e, P0, card(), 0, x, &[], &[]);
    for _ in 0..60 {
        match e.pending().clone() {
            Pending::Priority { .. } if stack_is_empty(&e) => break,
            Pending::ChoosePlayer { player, .. } => {
                e.apply(player, PlayerAction::ChoosePlayer(P1)).unwrap();
            }
            Pending::ChooseCards {
                player, options, ..
            } if options.contains(&ogre) => {
                assert_eq!(player, P1, "the chosen player picks the creature");
                kit::choose(&mut e, &[ogre]);
            }
            Pending::YesNo { player, .. } => {
                e.apply(player, PlayerAction::YesNo(true)).unwrap();
            }
            Pending::Priority { .. } => kit::pass_once(&mut e),
            _ => {
                // The scry: the looked-at card stays.
                kit::arrange(&mut e, &[]);
            }
        }
    }
    (
        kit::cards_in_hand(&e, P0),
        kit::zone_of(&e, ogre) == Zone::Battlefield,
        tokens_of(&e, P0).len(),
    )
}

#[test]
fn every_x_does_its_own_part() {
    assert_eq!(answer(0), (0, true, 0));
    assert_eq!(answer(2), (0, false, 0));
    assert_eq!(answer(3), (0, true, 1));
}

#[test]
fn one_draws_and_four_does_everything() {
    assert_eq!(answer(1), (1, true, 0));
    assert_eq!(answer(4), (1, false, 1));
    assert_eq!(answer(5), (1, false, 1));
}

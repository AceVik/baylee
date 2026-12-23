//! Armored Kincaller — {2}{G} — Creature — Dinosaur (3/3)
//! Kin in the hand or kin on the table, either one will do.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_card_testkit::card_tests::partials_w1b_kit::drive;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("6aad6906-96ec-4994-bfc3-9a76f893bc8c")
}

/// Casts it with `board` out and `hand` held; `show` answers the reveal.
/// Returns the life gained and whether a reveal was asked for.
fn life_from(board: &[CardIndex], hand: &[CardIndex], show: bool) -> (i32, bool) {
    let mut held = vec![card()];
    held.extend_from_slice(hand);
    let mut e = kit::game_now(SEED, board, &[], &held, &[]);
    let before = kit::life(&e, P0);
    kit::float(
        &mut e,
        P0,
        &[(ManaColor::Green, 1), (ManaColor::Colorless, 2)],
    );
    cast_with_floating(&mut e, P0, card());
    let mut asked = false;
    drive(&mut e, stack_is_empty, |_, pending| match pending {
        Pending::ChooseCards {
            player,
            options,
            min,
            ..
        } => {
            assert_eq!((*player, *min), (P0, 0));
            asked = true;
            Some(PlayerAction::ChooseObjects {
                objects: if show { options.clone() } else { vec![] },
            })
        }
        _ => None,
    });
    (kit::life(&e, P0) - before, asked)
}

/// "When this creature enters, you may reveal a Dinosaur card from your hand.
/// If you do or if you control another Dinosaur, you gain 3 life."
#[test]
fn one_dinosaur_anywhere_is_enough_and_two_are_not_more() {
    let (dino, bears) = (index::COLOSSAL_DREADMAW, index::GRIZZLY_BEARS);
    assert_eq!(life_from(&[], &[dino], true), (3, true));
    assert_eq!(life_from(&[], &[dino], false), (0, true));
    assert_eq!(life_from(&[dino], &[dino], false), (3, true));
    assert_eq!(life_from(&[dino], &[dino], true), (3, true));
    assert_eq!(life_from(&[dino], &[bears], true).0, 3);
    assert_eq!(
        life_from(&[bears], &[bears], true).0,
        0,
        "it does not count itself"
    );
}

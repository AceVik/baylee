//! Intrude on the Mind, played: the pile you lose is the Thopter you get.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("eedb1527-548a-435a-a3e1-8ad7d9d6d8a9")
}

#[test]
fn the_thopter_is_as_big_as_the_pile_in_the_graveyard() {
    let mut e = kit::game_now(SEED, &[], &[], &[card()], &[]);
    kit::float(&mut e, P0, &[(ManaColor::Blue, 5)]);
    cast_with_floating(&mut e, P0, card());
    let mut separated = false;
    for _ in 0..40 {
        match e.pending().clone() {
            Pending::ChooseCards { options, .. } => {
                assert!(!separated, "one separation");
                separated = true;
                kit::choose(&mut e, &options[..2]);
            }
            Pending::ChoosePlayer { player, .. } => {
                e.apply(player, PlayerAction::ChoosePlayer(P1)).unwrap();
            }
            Pending::YesNo { player, .. } => {
                assert_eq!(player, P1, "an opponent chooses the pile");
                e.apply(player, PlayerAction::YesNo(true)).unwrap();
            }
            Pending::ChooseMode { player, .. } => {
                assert_eq!(player, P1, "an opponent chooses the pile");
                e.apply(player, PlayerAction::ChooseMode(0)).unwrap();
            }
            Pending::Priority { player, .. } => {
                if stack_is_empty(&e) {
                    break;
                }
                e.apply(player, PlayerAction::Pass).unwrap();
            }
            other => panic!("unexpected question {other:?}"),
        }
    }
    let hand = kit::cards_in_hand(&e, P0);
    let buried = e.state().zones.list(ZoneLocation::Graveyard(P0)).len() - 1;
    assert_eq!(hand + buried, 5);
    assert!(hand == 2 || hand == 3);
    let thopter = tokens_of(&e, P0)[0];
    let size = i16::try_from(buried).unwrap();
    assert_eq!(pt(&e, thopter), (size.into(), size.into()));
}

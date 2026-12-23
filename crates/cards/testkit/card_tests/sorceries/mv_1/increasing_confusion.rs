//! Increasing Confusion: X cards, and twice that from the graveyard.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

const CONFUSION: CardIndex = index::INCREASING_CONFUSION;

/// How many cards player 1 mills for X = 3 out of this zone.
fn milled(from_graveyard: bool) -> (usize, Zone) {
    let mut e = kit::game_now(SEED, &[], &[], &[CONFUSION], &[]);
    let spell = if from_graveyard {
        kit::into_graveyard(&mut e, P0, CONFUSION)
    } else {
        in_hand(&e, P0, CONFUSION).unwrap()
    };
    let before = library_size(&e, P1);
    kit::float(&mut e, P0, &[(ManaColor::Blue, 4)]);
    e.apply(P0, PlayerAction::CastSpell { card: spell })
        .unwrap();
    for _ in 0..40 {
        let (player, action) = match e.pending().clone() {
            Pending::Priority { .. } if e.state().zones.stack_is_empty() => break,
            Pending::Priority { player, .. } => (player, PlayerAction::PassPriority),
            Pending::ChooseCastMode { player, .. } => (player, PlayerAction::ChooseMode(0)),
            Pending::ChooseNumber { player, .. } => (player, PlayerAction::ChooseNumber(3)),
            Pending::ChoosePlayer { player, .. } => (player, PlayerAction::ChoosePlayer(P1)),
            Pending::ChooseTargets { player, .. } => (
                player,
                PlayerAction::ChooseTargets {
                    objects: vec![],
                    players: vec![P1],
                },
            ),
            other => panic!("unexpected: {other:?}"),
        };
        e.apply(player, action).unwrap();
    }
    (before - library_size(&e, P1), kit::zone_of(&e, spell))
}

/// "Target player mills X cards. If this spell was cast from a graveyard, that
/// player mills twice that many cards instead."
#[test]
fn the_flashback_mills_twice_as_many() {
    assert_eq!(milled(false), (3, Zone::Graveyard));
    assert_eq!(milled(true), (6, Zone::Exile));
}

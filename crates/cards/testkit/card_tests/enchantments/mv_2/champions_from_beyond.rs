//! Champions from Beyond: heroes, a light party and a full one.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

const CHAMPIONS: CardIndex = index::CHAMPIONS_FROM_BEYOND;

/// The Champions came for X heroes, and next turn `n` of them attack. Returns
/// the game when the triggers are done, and the attackers.
fn party(n: usize) -> (Engine<RegistryLookup>, Vec<ObjectId>, usize) {
    let mut e = kit::game_now(SEED, &[], &[], &[CHAMPIONS], &[]);
    kit::float(&mut e, P0, &[(ManaColor::White, 11)]);
    cast_with_floating(&mut e, P0, CHAMPIONS);
    e.apply(P0, PlayerAction::ChooseNumber(9)).unwrap();
    kit::settle(&mut e);
    let heroes = tokens_of(&e, P0);
    assert_eq!(heroes.len(), 9);
    kit::next_main(&mut e, P0);
    let before = kit::cards_in_hand(&e, P0);
    kit::attackers_offered(&mut e);
    let attackers = heroes[..n]
        .iter()
        .map(|a| (*a, Defender::Player(P1)))
        .collect();
    e.apply(P0, PlayerAction::DeclareAttackers { attackers })
        .unwrap();
    for _ in 0..40 {
        let (player, action) = match e.pending().clone() {
            Pending::Priority { .. } if e.state().zones.stack_is_empty() => break,
            Pending::Priority { player, .. } => (player, PlayerAction::PassPriority),
            Pending::Arrange {
                player,
                cards,
                piles,
                ..
            } => {
                let mut answer = vec![vec![]; piles.len()];
                answer[0] = cards;
                (player, PlayerAction::Arrange { piles: answer })
            }
            other => panic!("unexpected: {other:?}"),
        };
        e.apply(player, action).unwrap();
    }
    let drawn = kit::cards_in_hand(&e, P0) - before;
    (e, heroes, drawn)
}

/// "Whenever you attack with four or more creatures, scry 2, then draw a card."
#[test]
fn a_light_party_draws() {
    assert_eq!([3, 4].map(|n| party(n).2), [0, 1]);
}

/// "Whenever you attack with eight or more creatures, those creatures get +4/+4
/// until end of turn", and the ninth stayed home.
#[test]
fn a_full_party_is_strong() {
    let (e, heroes, drawn) = party(8);
    assert_eq!(drawn, 1);
    assert!(heroes[..8].iter().all(|hero| pt(&e, *hero) == (5, 5)));
    assert_eq!(pt(&e, heroes[8]), (1, 1));
    let (e, heroes, _) = party(7);
    assert_eq!(pt(&e, heroes[0]), (1, 1));
}

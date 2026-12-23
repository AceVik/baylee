//! Truth or Consequences: a card for each truth vote, three damage for each
//! consequences vote.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("58d944fb-d1ba-4141-baaf-37dd10978656")
}

/// Casts it and lets seat 0 and seat 1 name an option each; returns the cards
/// drawn by seat 0 and the life both have afterwards.
#[track_caller]
fn council(mine: usize, theirs: usize) -> (usize, i32, i32) {
    let mut e = kit::game_now(SEED, &[], &[], &[card()], &[]);
    kit::float(&mut e, P0, &[(ManaColor::Blue, 3), (ManaColor::Red, 1)]);
    cast_with_floating(&mut e, P0, card());
    let held = kit::cards_in_hand(&e, P0);
    let mut asked = Vec::new();
    for _ in 0..2 {
        pass_until(&mut e, |e| {
            matches!(e.pending(), Pending::ChooseCastMode { .. })
        });
        let Pending::ChooseCastMode { player, .. } = e.pending() else {
            unreachable!()
        };
        let player = *player;
        assert_eq!(
            kit::life(&e, P1),
            20,
            "nothing happens before the last vote"
        );
        let ballot = if player == P0 { mine } else { theirs };
        e.apply(player, PlayerAction::ChooseMode(ballot)).unwrap();
        asked.push(player);
    }
    assert_eq!(asked, [P0, P1], "each player votes once, starting with you");
    kit::settle(&mut e);
    (
        kit::cards_in_hand(&e, P0) - held,
        kit::life(&e, P0),
        kit::life(&e, P1),
    )
}

/// "You draw cards equal to the number of truth votes. Then choose an opponent
/// at random. Truth or Consequences deals 3 damage to that player for each
/// consequences vote."
#[test]
fn each_vote_counts_for_the_option_it_names() {
    assert_eq!(council(0, 1), (1, 20, 17));
    assert_eq!(council(1, 0), (1, 20, 17));
    assert_eq!(council(0, 0), (2, 20, 20));
    assert_eq!(council(1, 1), (0, 20, 14));
}

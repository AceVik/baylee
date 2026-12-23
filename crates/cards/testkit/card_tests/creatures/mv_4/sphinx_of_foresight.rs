//! Sphinx of Foresight: scry 3 out of the opening hand, scry 1 every upkeep.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("d1108bd1-87b2-4795-9690-54ff4504e04f")
}

/// Answers the two questions it asks: whether it is revealed, and each scry.
/// The scries are kept in `seen` as the number of cards looked at.
fn answer(e: &mut Engine<RegistryLookup>, reveal: bool, seen: &mut Vec<usize>) {
    use baylee_engine::choice::{ArrangePrompt, YesNoPrompt};
    let (player, action) = match e.pending().clone() {
        Pending::YesNo {
            player,
            prompt: YesNoPrompt::OpeningHandReveal,
            ..
        } => (player, PlayerAction::YesNo(reveal)),
        Pending::Arrange {
            player,
            cards,
            prompt: ArrangePrompt::Scry,
            ..
        } => {
            seen.push(cards.len());
            (player, look_answer(&cards, &[]))
        }
        other => panic!("unexpected: {other:?}"),
    };
    assert_eq!(player, P0);
    e.apply(player, action).unwrap();
}

/// "You may reveal this card from your opening hand. If you do, scry 3 at the
/// beginning of your first upkeep."
#[test]
fn revealed_from_the_opening_hand_it_scries_three_once() {
    for reveal in [true, false] {
        let mut seen = Vec::new();
        let mut e = kit::game_with(SEED, &[], &[], &[card()], &[], |e| {
            answer(e, reveal, &mut seen);
        });
        assert_eq!(seen, if reveal { vec![3] } else { vec![] });
        assert!(in_hand(&e, P0, card()).is_some(), "it stays in hand");
        // From the hand nothing more comes, in any later upkeep.
        kit::next_main(&mut e, P0);
    }
}

/// "At the beginning of your upkeep, scry 1" while it is on the battlefield.
#[test]
fn on_the_battlefield_it_scries_one_every_upkeep_of_yours() {
    let mut seen = Vec::new();
    let mut e = kit::game_with(SEED, &[card()], &[], &[], &[], |e| {
        answer(e, true, &mut seen);
    });
    reach_their_main_phase(&mut e, P1);
    let before = seen.len();
    pass_until(&mut e, |e| matches!(e.pending(), Pending::Arrange { .. }));
    assert_eq!(
        (e.state().turn.active, e.state().turn.step),
        (P0, Step::Upkeep)
    );
    answer(&mut e, true, &mut seen);
    assert_eq!(seen[before..], [1]);
}

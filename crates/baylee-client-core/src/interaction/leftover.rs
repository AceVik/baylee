//! A choice of cards for the hand whose other cards go to the graveyard
//! ("put it into your hand or graveyard", Dark Tutor).
//!
//! The engine asks which cards go to the hand and says nothing of the rest:
//! confirming none is an answer with a consequence, and the plain line did not
//! name it. Where the rest goes is in the definition of what resolves.

use baylee_cards_dsl::{ChooseMove, Effect, PeekPickDest};
use baylee_core::ids::{ObjectId, PlayerId};
use baylee_engine::choice::{ChoicePrompt, Pending};
use baylee_view::PlayerView;

use crate::choicewords::topmost_instructions;

/// Whether the cards that `pending` leaves out go to the graveyard of the
/// player who is asked. `false` where every card has to be taken, and where
/// the definition says nothing of the rest or several things.
#[must_use]
pub fn rest_to_graveyard(pending: &Pending, view: &PlayerView) -> bool {
    match pending {
        Pending::ChooseCards {
            player,
            options,
            min,
            prompt: ChoicePrompt::PutIntoHand,
            ..
        } => usize::from(*min) < options.len() && left_to_graveyard(view, *player, options),
        _ => false,
    }
}

/// [`rest_to_graveyard`] of a question that is known to be a choice of some
/// of `options` for a hand.
#[must_use]
pub fn left_to_graveyard(view: &PlayerView, player: PlayerId, options: &[ObjectId]) -> bool {
    let mut choices = topmost_instructions(view)
        .into_iter()
        .filter_map(|effect| match effect {
            Effect::ChooseCardEx {
                movement: ChooseMove::Hand,
                not_chosen_movement,
                ..
            } => Some(*not_chosen_movement == ChooseMove::Graveyard),
            // Another choice for the hand, whose rest is not read here.
            Effect::PeekAndReveal {
                picked: PeekPickDest::Hand,
                ..
            } => Some(false),
            _ => None,
        })
        .peekable();
    choices.peek().is_some()
        && choices.all(|graveyard| graveyard)
        && crate::decision::cards_owner(view, options) == Some(player)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::choicewords::pool::hand_questions;
    use crate::{Interaction, Lang, Turn};

    fn line(pending: &Pending, view: &PlayerView) -> String {
        Interaction::new(pending.clone(), view.seat)
            .prompt_in(view)
            .headline(Lang::En, Turn::Mine, None, false)
    }

    /// Every card of the pool that chooses cards for a hand says that the
    /// others go to the graveyard if they do, and nothing else.
    #[test]
    fn a_choice_for_the_hand_says_what_becomes_of_the_rest() {
        let (mut said, mut silent) = (Vec::new(), 0);
        for (asked, buried) in hand_questions() {
            let line = line(&asked.pending, &asked.view);
            assert_eq!(line.contains("graveyard"), buried, "{}: {line}", asked.name);
            if buried {
                said.push(asked.name);
            } else {
                silent += 1;
            }
        }
        assert!(said.contains(&"Dark Tutor"), "{said:?}");
        assert!(silent >= 5, "only {silent} that go elsewhere");
    }

    /// The whole sentence; and none of it for cards of another player, whose
    /// graveyard is not "yours", nor where every card has to be taken.
    #[test]
    fn dark_tutor_asks_for_hand_or_graveyard() {
        let (asked, _) = hand_questions()
            .into_iter()
            .find(|(asked, _)| asked.name == "Dark Tutor")
            .expect("the pool has Dark Tutor");
        let (mut pending, mut view) = (asked.pending, asked.view);
        assert_eq!(
            line(&pending, &view),
            "Choose up to 1 card to put into your hand; what you don't choose goes to your \
             graveyard"
        );
        if let Pending::ChooseCards { min, options, .. } = &mut pending {
            *min = u8::try_from(options.len()).unwrap();
        }
        assert!(!rest_to_graveyard(&pending, &view));
        if let Pending::ChooseCards { min, .. } = &mut pending {
            *min = 0;
        }
        assert!(rest_to_graveyard(&pending, &view));
        for object in &mut view.battlefield {
            object.owner = PlayerId::new(1);
        }
        assert!(!rest_to_graveyard(&pending, &view));
    }
}

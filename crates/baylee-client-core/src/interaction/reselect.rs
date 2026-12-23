//! "You may reselect which player or permanent that creature is attacking"
//! (CR 508.7) asks about objects twice in the same shape: which of several
//! creatures, none for no more of them, and which permanent it attacks
//! instead, none for the player. The engine's prompt says neither, so the
//! words are read off the ability that resolves and what the options are.

use baylee_cards_dsl::Effect;
use baylee_core::ids::ObjectId;
use baylee_engine::choice::{ChoicePrompt, Pending};
use baylee_view::PlayerView;

use crate::choicewords::topmost_instructions;

/// What one of the two questions is about.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Reselect {
    /// Which attacking creature is meant; none leaves the rest as they are.
    Creature,
    /// Which planeswalker or battle it attacks; none is the player.
    Attacked,
}

/// Which of the two `pending` is, if an ability that reselects what creatures
/// attack is resolving.
#[must_use]
pub fn reselects(pending: &Pending, view: &PlayerView) -> Option<Reselect> {
    let options = one_or_none(pending)?;
    topmost_instructions(view)
        .iter()
        .any(|effect| matches!(effect, Effect::ReselectAttacked { .. }))
        .then(|| about(options, view))
}

/// The options of a choice of one or none that says nothing more.
fn one_or_none(pending: &Pending) -> Option<&[ObjectId]> {
    match pending {
        Pending::ChooseCards {
            options,
            min: 0,
            max: 1,
            prompt: ChoicePrompt::Generic,
            total: None,
            ..
        } if !options.is_empty() => Some(options),
        _ => None,
    }
}

/// Nothing attacks and is attacked at once: what a creature may attack is an
/// opponent's of the player who attacks (CR 508.7c).
fn about(options: &[ObjectId], view: &PlayerView) -> Reselect {
    let attacks = |id: &ObjectId| {
        view.combat
            .attackers
            .iter()
            .any(|attacker| attacker.creature == *id)
    };
    if options.iter().all(attacks) {
        Reselect::Creature
    } else {
        Reselect::Attacked
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::choicewords::pool::reselect_questions;
    use crate::test_support::{ViewBuilder, token};
    use crate::{Interaction, Lang, Phrase, Prompt, Turn};
    use baylee_core::ids::{Defender, PlayerId};
    use baylee_view::AttackerView;

    fn ask(options: Vec<ObjectId>) -> Pending {
        Pending::ChooseCards {
            player: PlayerId::new(0),
            options,
            min: 0,
            max: 1,
            prompt: ChoicePrompt::Generic,
            total: None,
        }
    }

    /// Two creatures attack, and the player asked has a planeswalker of their
    /// own that one of them may be sent to: what a creature attacks is not
    /// always an opponent's of the player who is asked.
    #[test]
    fn which_creature_and_what_it_attacks_are_told_apart() {
        let (first, second) = (token(1, 1, "Bear", 2, 2), token(2, 1, "Cat", 2, 2));
        let walker = token(3, 0, "Walker", 0, 0);
        let attacks = |creature| AttackerView {
            creature,
            defending: Defender::Player(PlayerId::new(0)),
            blocked: false,
        };
        let view = ViewBuilder::new(3)
            .with_battlefield(0, vec![walker.clone()])
            .with_battlefield(1, vec![first.clone(), second.clone()])
            .with_combat(vec![attacks(first.id), attacks(second.id)], vec![])
            .build();
        let read = |options| about(one_or_none(&ask(options)).expect("one or none"), &view);
        assert_eq!(read(vec![first.id, second.id]), Reselect::Creature);
        assert_eq!(read(vec![second.id]), Reselect::Creature);
        assert_eq!(read(vec![walker.id]), Reselect::Attacked);
        // Without an ability that reselects on the stack neither is said.
        assert_eq!(reselects(&ask(vec![first.id]), &view), None);
        let question = Interaction::new(ask(vec![first.id]), view.seat);
        let line = question
            .prompt_in(&view)
            .headline(Lang::En, Turn::Theirs, None, false);
        assert!(!line.contains("attack"), "{line}");
    }

    /// Every ability of the pool that sends a creature at something else, as
    /// it resolves (Portal Mage): each of the two questions is said then, and
    /// neither once it has resolved.
    #[test]
    fn a_reselecting_ability_of_the_pool_words_both_questions() {
        for (mut asked, about) in reselect_questions() {
            let words = match about {
                Reselect::Creature => Phrase::ReselectCreature,
                Reselect::Attacked => Phrase::ReselectAttacked,
            }
            .text(Lang::En);
            let line = |view: &PlayerView| {
                Interaction::new(asked.pending.clone(), view.seat)
                    .prompt_in(view)
                    .headline(Lang::En, Turn::Theirs, None, false)
            };
            assert_eq!(line(&asked.view), words, "{}", asked.name);
            // Another seat is told whom it waits for.
            let waiting = Interaction::new(asked.pending.clone(), PlayerId::new(2));
            let waiting = waiting.prompt_in(&asked.view);
            assert!(matches!(waiting, Prompt::Waiting { .. }), "{waiting:?}");
            asked.view.stack.clear();
            assert_ne!(line(&asked.view), words, "{}", asked.name);
        }
    }

    /// A choice of more than one, or one that must be made, is another
    /// question.
    #[test]
    fn only_a_choice_of_one_or_none_is_read() {
        let id = token(1, 1, "Bear", 2, 2).id;
        let Pending::ChooseCards {
            player,
            options,
            prompt,
            total,
            ..
        } = ask(vec![id])
        else {
            unreachable!()
        };
        for (min, max) in [(1, 1), (0, 2)] {
            let other = Pending::ChooseCards {
                player,
                options: options.clone(),
                min,
                max,
                prompt,
                total: total.clone(),
            };
            assert_eq!(one_or_none(&other), None);
        }
        assert_eq!(one_or_none(&ask(Vec::new())), None);
    }
}

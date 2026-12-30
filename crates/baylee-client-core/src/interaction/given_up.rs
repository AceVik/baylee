//! "Sacrifice a creature" of an effect: the engine asks for one of the
//! player's permanents and says nothing of why, and the plain line read
//! "Choose 1 card". That it is given up is in the definition of what resolves.

use baylee_cards_dsl::Effect;
use baylee_core::ids::ObjectId;
use baylee_engine::choice::{ChoicePrompt, Pending};
use baylee_view::PlayerView;

use crate::choicewords::topmost_instructions;

/// Whether what `pending` has the player choose is sacrificed. `false` where
/// what resolves may ask for one of their permanents for something else too.
#[must_use]
pub fn sacrifices(pending: &Pending, view: &PlayerView) -> bool {
    let Pending::ChooseCards {
        player,
        options,
        min: 1..,
        prompt: ChoicePrompt::Generic,
        total: None,
        ..
    } = pending
    else {
        return false;
    };
    let theirs = |id: &ObjectId| view.battlefield_of(*player).any(|object| object.id == *id);
    if options.is_empty() || !options.iter().all(theirs) {
        return false;
    }
    let mut given_up = false;
    for effect in topmost_instructions(view) {
        match effect {
            Effect::SacrificeFilter { .. } | Effect::SacrificeOneThen { .. } => given_up = true,
            Effect::ReturnChosenToHand { .. } | Effect::ChooseYoursThen { .. } => return false,
            _ => {}
        }
    }
    given_up
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::choicewords::pool::sacrifice_questions;
    use crate::{Interaction, Lang, Turn};

    fn line(pending: &Pending, view: &PlayerView) -> String {
        Interaction::new(pending.clone(), view.seat)
            .prompt_in(view)
            .headline(Lang::En, Turn::Mine, None, false)
    }

    /// Every card of the pool that has a player sacrifice a permanent of their
    /// choice says so, but for those that ask for one in another way too.
    #[test]
    fn a_sacrifice_says_that_it_is_one() {
        let (mut said, mut silent) = (0, Vec::new());
        for asked in sacrifice_questions() {
            match line(&asked.pending, &asked.view).as_str() {
                "Choose 1 permanent to sacrifice" => said += 1,
                other => silent.push((asked.name, other.to_string())),
            }
        }
        assert!(said >= 100, "only {said}");
        assert!(silent.len() * 20 < said, "{silent:?}");
    }

    /// What may be left alone is no order, and a card that is not on the
    /// player's battlefield is not sacrificed.
    #[test]
    fn what_may_be_refused_or_is_not_theirs_stays_plain() {
        let asked = sacrifice_questions().remove(0);
        let (mut pending, mut view) = (asked.pending, asked.view);
        assert!(sacrifices(&pending, &view), "{}", asked.name);
        if let Pending::ChooseCards { min, .. } = &mut pending {
            *min = 0;
        }
        assert!(!sacrifices(&pending, &view));
        if let Pending::ChooseCards { min, .. } = &mut pending {
            *min = 1;
        }
        view.battlefield.clear();
        assert!(!sacrifices(&pending, &view));
    }
}

//! A question whose words the engine's prompt does not carry, read off what it
//! asks about: what a creature that enters attacking attacks. The prompt
//! itself stays as it is: a new one would move the frozen protocol.

use baylee_core::types::TypeSet;
use baylee_engine::choice::{ChoicePrompt, Pending};
use baylee_view::{Phase, PlayerView};

/// Whether this asks which planeswalker or battle a creature that enters
/// attacking attacks, where none means the player (CR 508.4): during combat,
/// at most one of permanents that are all of these kinds and not the asked
/// player's own planeswalkers.
#[must_use]
pub fn asks_what_it_attacks(pending: &Pending, view: &PlayerView) -> bool {
    let Pending::ChooseCards {
        player,
        options,
        min: 0,
        max: 1,
        prompt: ChoicePrompt::Generic,
        total: None,
    } = pending
    else {
        return false;
    };
    view.phase == Phase::Combat
        && !options.is_empty()
        && options.iter().all(|id| {
            view.battlefield
                .iter()
                .find(|object| object.id == *id)
                .is_some_and(|object| {
                    object.types.contains(TypeSet::BATTLE)
                        || (object.types.contains(TypeSet::PLANESWALKER)
                            && object.controller != *player)
                })
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::{ViewBuilder, token};
    use crate::{Interaction, Lang, Turn};
    use baylee_core::ids::PlayerId;

    fn line(pending: Pending, view: &PlayerView) -> String {
        let interaction = Interaction::new(pending, view.seat);
        interaction
            .prompt_in(view)
            .headline(Lang::En, Turn::Mine, None, false)
    }

    /// Only the choice among an opponent's planeswalkers and battles in
    /// combat is about an attack.
    #[test]
    fn what_a_creature_attacks_is_asked_in_combat_only() {
        let mut walker = token(1, 1, "Walker", 0, 0);
        walker.types = TypeSet::PLANESWALKER;
        let bear = token(2, 1, "Bear", 2, 2);
        let mut view = ViewBuilder::new(2)
            .with_battlefield(1, vec![walker.clone(), bear.clone()])
            .build();
        let ask = |options| Pending::ChooseCards {
            player: PlayerId::new(0),
            options,
            min: 0,
            max: 1,
            prompt: ChoicePrompt::Generic,
            total: None,
        };
        assert!(!asks_what_it_attacks(&ask(vec![walker.id]), &view));
        view.phase = Phase::Combat;
        assert!(asks_what_it_attacks(&ask(vec![walker.id]), &view));
        assert!(!asks_what_it_attacks(&ask(vec![walker.id, bear.id]), &view));
        assert_eq!(
            line(ask(vec![walker.id]), &view),
            "What does it attack? Choose one of these, or none to attack the player."
        );
    }
}

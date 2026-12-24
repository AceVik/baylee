//! Five questions whose words the engine's prompt does not carry, read off
//! what it asks about: the card that would replace a destruction, the one that
//! says what unspent mana becomes, what a creature that enters attacking
//! attacks, which counters an ability would put again, and whether a commander
//! leaves an exile that ends by itself. The prompts themselves stay as they are: a new one would move the
//! frozen protocol.

use baylee_core::ids::AbilityRef;
use baylee_core::types::TypeSet;
use baylee_engine::choice::{ChoicePrompt, Pending, YesNoPrompt};
use baylee_view::{CounterEntry, PermanentMark, Phase, PlayerView, StackItem};

use super::Prompt;

/// The question a card asks by being named: what it does instead of a
/// destruction, what it says becomes of unspent mana.
pub(super) fn named_by_its_card(pending: &Pending) -> Option<Prompt> {
    turns_unspent_mana(pending)
        .map(|card| Prompt::UnspentMana { card })
        .or_else(|| replaces_destruction(pending).map(|card| Prompt::ReplaceDestruction { card }))
}

/// The counters the ability asking "you may" is about ("the same number and
/// kind of counters"), off its row on the stack: without them the answer is a
/// guess between a gift and a wound.
pub(super) fn about_counters<'a>(
    pending: &Pending,
    view: &'a PlayerView,
) -> Option<&'a [CounterEntry]> {
    // A price with life in it is what the question has to say first.
    let asks = matches!(
        pending,
        Pending::YesNo {
            prompt: YesNoPrompt::MayDo,
            source,
            ..
        } if source.and_then(super::may_cost_life).is_none()
    ) && named_by_its_card(pending).is_none();
    view.stack
        .last()
        .filter(|top| asks && matches!(top.stack_item, Some(StackItem::Ability { .. })))
        .map(|top| top.counters.as_slice())
        .filter(|counters| !counters.is_empty())
}

/// The card that does something instead of the destruction this question is
/// about (CR 616.1): the Aura with umbra armor, say. `None` for the effect
/// that only removes the damage, which names nothing.
fn replaces_destruction(pending: &Pending) -> Option<&'static str> {
    let Pending::YesNo {
        prompt: YesNoPrompt::UseDamageClearingReplacement { .. },
        source: Some(source),
        ..
    } = pending
    else {
        return None;
    };
    let def = baylee_cards::by_index(source.card)?;
    def.faces.first().map(|face| face.name)
}

/// The card that says what unspent mana becomes instead of being lost, where
/// this asks whether its effect is the one that applies (CR 616.1).
fn turns_unspent_mana(pending: &Pending) -> Option<&'static str> {
    let Pending::YesNo {
        prompt: YesNoPrompt::MayDo,
        source: Some(source),
        ..
    } = pending
    else {
        return None;
    };
    if source.index != AbilityRef::UNSPENT_MANA {
        return None;
    }
    let def = baylee_cards::by_index(source.card)?;
    def.faces.first().map(|face| face.name)
}

/// Whether this asks to put a commander into the command zone that a delayed
/// ability returns to the battlefield (Flickerwisp): the command zone is
/// another zone, and the return finds nothing there (CR 400.7).
pub(super) fn commander_comes_back(pending: &Pending, view: &PlayerView) -> bool {
    matches!(
        pending,
        Pending::YesNo {
            prompt: YesNoPrompt::CommanderZone { card },
            ..
        } if view
            .object(*card)
            .is_some_and(|object| object.marks.has(PermanentMark::Returning))
    )
}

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

    /// The card is named where the engine names one; without a source it is
    /// the effect that only removes the damage.
    #[test]
    fn a_replaced_destruction_names_the_card() {
        let view = ViewBuilder::new(2).build();
        let card = baylee_cards::by_index(baylee_core::ids::CardIndex::new(1)).expect("a card");
        let ask = |source| Pending::YesNo {
            player: PlayerId::new(0),
            prompt: YesNoPrompt::UseDamageClearingReplacement {
                permanent: token(1, 0, "Bear", 2, 2).id,
            },
            source,
        };
        let named = line(
            ask(Some(AbilityRef::new(
                baylee_core::ids::CardIndex::new(1),
                AbilityRef::SYNTHETIC,
            ))),
            &view,
        );
        assert!(named.contains(card.faces[0].name), "{named}");
        assert!(line(ask(None), &view).contains("all marked damage"));
    }

    /// The question says that it is about unspent mana, and which card asks.
    #[test]
    fn unspent_mana_names_what_changes_it() {
        let view = ViewBuilder::new(2).build();
        let index = baylee_core::ids::CardIndex::new(1);
        let card = baylee_cards::by_index(index).expect("a card").faces[0].name;
        let ask = |ability| {
            line(
                Pending::YesNo {
                    player: PlayerId::new(0),
                    prompt: YesNoPrompt::MayDo,
                    source: Some(AbilityRef::new(index, ability)),
                },
                &view,
            )
        };
        let mana = ask(AbilityRef::UNSPENT_MANA);
        assert!(
            mana.contains(card) && mana.contains("unspent mana"),
            "{mana}"
        );
        assert!(!ask(0).contains("mana"));
    }

    /// The command zone ends a return, so the question says that there is one.
    #[test]
    fn a_commander_that_comes_back_is_said_to() {
        let mut commander = token(4, 0, "Bear", 2, 2);
        let ask = Pending::YesNo {
            player: PlayerId::new(0),
            prompt: YesNoPrompt::CommanderZone { card: commander.id },
            source: None,
        };
        let mut view = ViewBuilder::new(2).build();
        view.exile[0].push(commander.clone());
        let stays = line(ask.clone(), &view);
        assert_eq!(stays, "Put your commander into the command zone?");
        commander.marks = commander.marks.with(PermanentMark::Returning);
        view.exile[0] = vec![commander];
        let returns = line(ask, &view);
        assert!(returns.starts_with(&stays), "{returns}");
        assert!(returns.contains("returns to the battlefield"), "{returns}");
    }

    /// "The same number and kind of counters" is no question without them.
    #[test]
    fn a_question_about_counters_names_them() {
        let ask = Pending::YesNo {
            player: PlayerId::new(0),
            prompt: YesNoPrompt::MayDo,
            source: None,
        };
        let mut ability = token(9, 0, "Ability", 0, 0);
        ability.stack_item = Some(StackItem::Ability {
            source: token(1, 0, "Bear", 2, 2).id,
            ability: None,
            text: None,
            rules: None,
            token: None,
        });
        let view = |ability: &baylee_view::PublicObject| {
            ViewBuilder::new(2)
                .with_stack(vec![ability.clone()])
                .build()
        };
        let plain = line(ask.clone(), &view(&ability));
        ability.counters = vec![
            CounterEntry {
                kind: baylee_view::CounterKind::MINUS_ONE,
                count: 3,
            },
            CounterEntry {
                kind: baylee_view::CounterKind::Charge,
                count: 1,
            },
        ];
        let named = line(ask, &view(&ability));
        assert_eq!(
            named,
            format!("{plain} (3 -1/-1 counters, 1 charge counter)")
        );
        // Tresserhorn's Lord, Returned: the counters do not cover the life
        // the yes takes.
        let priced = Pending::YesNo {
            player: PlayerId::new(0),
            prompt: YesNoPrompt::MayDo,
            source: Some(AbilityRef::new(
                baylee_core::generated::index::TRESSERHORN_S_LORD_RETURNED,
                0,
            )),
        };
        assert_eq!(
            line(priced, &view(&ability)),
            format!("{plain} (3× Sacrifice a creature, pay 3 life)")
        );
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

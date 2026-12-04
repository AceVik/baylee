//! A spell's alternative cost that returns a group of permanents to hand.

use super::{CardLookup, CastWizard, Engine, EngineError};
use crate::battle::sba::apnap_distance;
use crate::choice::{Pending, YesNoPrompt};
use crate::replacement::departure;
use crate::state::GameState;
use crate::zone::ZoneLocation;
use baylee_cards_dsl::CostPart;
use baylee_core::ids::{DamageSourceRef, ObjectId, PlayerId};
use smallvec::SmallVec;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct CommanderReturn {
    card: DamageSourceRef,
    owner: PlayerId,
    answer: Option<bool>,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct PermanentReturn {
    permanent: DamageSourceRef,
    controller: PlayerId,
    destination: ZoneLocation,
    commanders: SmallVec<[CommanderReturn; 2]>,
    commander_first: Option<bool>,
}

/// Choices are recorded before any object moves. A single move can affect
/// multiple physical cards even though it pays for only one permanent.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(in crate::engine) struct AlternativeReturns {
    returns: SmallVec<[PermanentReturn; 3]>,
}

#[derive(Clone, Copy)]
enum Question {
    Order(usize),
    Commander { row: usize, component: usize },
}

impl AlternativeReturns {
    pub(super) fn len(&self) -> usize {
        self.returns.len()
    }

    fn next_question(&self, state: &GameState) -> Option<(Question, Pending)> {
        self.returns
            .iter()
            .enumerate()
            .flat_map(|(row, entry)| {
                let order = (entry.commander_first.is_none() && !entry.commanders.is_empty())
                    .then_some((entry.controller, Question::Order(row)));
                let owners = entry
                    .commanders
                    .iter()
                    .enumerate()
                    .filter(move |(_, commander)| {
                        entry.commander_first == Some(true) && commander.answer.is_none()
                    })
                    .map(move |(component, choice)| {
                        (choice.owner, Question::Commander { row, component })
                    });
                order.into_iter().chain(owners)
            })
            .min_by_key(|(player, _)| apnap_distance(state, *player))
            .map(|(player, question)| {
                let pending = match question {
                    Question::Order(row) => Pending::YesNo {
                        player,
                        prompt: YesNoPrompt::CommanderReturnOrder {
                            permanent: self.returns[row].permanent.object,
                        },
                        source: None,
                    },
                    Question::Commander { row, component } => departure::commander_question(
                        state,
                        player,
                        self.returns[row].commanders[component].card.object,
                        false,
                    ),
                };
                (question, pending)
            })
    }

    fn answer(&mut self, choice: Question, answer: bool) {
        match choice {
            Question::Order(row) => self.returns[row].commander_first = Some(answer),
            Question::Commander { row, component } => {
                self.returns[row].commanders[component].answer = Some(answer);
            }
        }
    }

    pub(super) fn pay(&self, state: &mut GameState) -> Result<(), EngineError> {
        let departures: SmallVec<[_; 3]> = self
            .returns
            .iter()
            .map(|entry| {
                state
                    .prepare_permanent_return(entry.permanent.object)
                    .ok_or(EngineError::IllegalAction(
                        "a selected permanent is no longer on the battlefield",
                    ))
            })
            .collect::<Result<_, _>>()?;
        for (entry, snapshot) in self.returns.iter().zip(departures) {
            if matches!(entry.destination, ZoneLocation::Hand(_)) {
                // Install answers only for this move. The existing physical
                // component move consumes them individually (CR 903.9c).
                for commander in &entry.commanders {
                    if let Some(answer) = commander.answer {
                        state
                            .commander_redirect
                            .push((commander.card.object, answer));
                    }
                }
            }
            state.pay_permanent_return(entry.permanent.object, entry.destination, snapshot)?;
        }
        Ok(())
    }

    fn keep_matching_answers(&mut self, old: &Self) {
        for (entry, old) in self.returns.iter_mut().zip(&old.returns) {
            if entry.permanent != old.permanent
                || entry.controller != old.controller
                || entry.destination != old.destination
                || !entry
                    .commanders
                    .iter()
                    .zip(&old.commanders)
                    .all(|(new, old)| new.card == old.card && new.owner == old.owner)
                || entry.commanders.len() != old.commanders.len()
            {
                continue;
            }
            entry.commander_first = old.commander_first;
            for (commander, old) in entry.commanders.iter_mut().zip(&old.commanders) {
                commander.answer = old.answer;
            }
        }
    }
}

impl<L: CardLookup, D: crate::engine::LoopDetection> Engine<L, D> {
    fn return_parts(&self, wizard: &CastWizard) -> Option<SmallVec<[CostPart; 4]>> {
        let parts = super::cost_parts::wizard_alternative_parts_expanded(
            self.wizard_face(wizard),
            wizard.cost_choice(),
        );
        (!parts.is_empty()
            && parts
                .iter()
                .all(|part| matches!(part, CostPart::ReturnToHand(_))))
        .then_some(parts)
    }

    pub(in crate::engine) fn remember_alternative_return(
        &self,
        wizard: &mut CastWizard,
        objects: &[ObjectId],
    ) {
        if self
            .return_parts(wizard)
            .is_some_and(|parts| wizard.cost_objects.len() < parts.len())
        {
            let picks = wizard
                .alternative_return_picks
                .get_or_insert_with(Default::default);
            picks.extend(objects.iter().map(|&id| {
                self.state
                    .source_identity(id)
                    .expect("an offered permanent")
            }));
        }
    }

    /// Scope: an alternative whose non-mana parts consist entirely of the
    /// permanents to return. The wizard's object answers start with those parts.
    pub(super) fn alternative_returns(
        &self,
        wizard: &CastWizard,
    ) -> Result<Option<AlternativeReturns>, EngineError> {
        let Some(parts) = self.return_parts(wizard) else {
            return Ok(None);
        };

        let state = &self.state;
        let invalid =
            || EngineError::IllegalAction("a selected permanent can no longer pay the return cost");
        let mut returns = SmallVec::<[PermanentReturn; 3]>::new();
        for (index, part) in parts.iter().enumerate() {
            let &id = wizard.cost_objects.get(index).ok_or_else(invalid)?;
            if returns.iter().any(|entry| entry.permanent.object == id)
                || !super::super::cost_wizard::options(state, wizard.player, wizard.card, part)
                    .contains(&id)
            {
                return Err(invalid());
            }
            let object = state.object(id).ok_or_else(invalid)?;
            let permanent = state.source_identity(id).ok_or_else(invalid)?;
            if wizard
                .alternative_return_picks
                .as_deref()
                .and_then(|picks| picks.get(index))
                != Some(&permanent)
            {
                return Err(invalid());
            }
            let hand = ZoneLocation::Hand(object.owner);
            let destination = departure::destination(state, id, hand);
            let commanders = state
                .merged_components(id)
                .into_iter()
                .filter_map(|card| {
                    Some(CommanderReturn {
                        card: state.source_identity(card)?,
                        owner: state.commander_owner(card, hand)?,
                        answer: None,
                    })
                })
                .collect();
            returns.push(PermanentReturn {
                permanent,
                controller: object.controller,
                destination,
                commanders,
                commander_first: (destination == hand).then_some(true),
            });
        }
        let mut batch = AlternativeReturns { returns };
        if let Some(previous) = &wizard.alternative_returns {
            batch.keep_matching_answers(previous);
        }
        Ok(Some(batch))
    }

    pub(super) fn ask_alternative_return(
        &mut self,
        wizard: &CastWizard,
        batch: &AlternativeReturns,
        opened: Option<&crate::engine::WindowStart>,
    ) -> bool {
        let Some((_, pending)) = batch.next_question(&self.state) else {
            return false;
        };
        let mut wizard = Box::new(wizard.clone());
        wizard.alternative_returns = Some(Box::new(batch.clone()));
        if let Some(opened) = opened {
            wizard.window_start = Some(Box::new(opened.clone()));
        }
        self.cast_wizard = Some(wizard);
        self.pending = pending;
        self.awaiting_answer = true;
        true
    }

    pub(in crate::engine) fn answer_alternative_return(&mut self, answer: bool) -> bool {
        let Some(wizard) = &mut self.cast_wizard else {
            return false;
        };
        let Some(batch) = &mut wizard.alternative_returns else {
            return false;
        };
        let (question, _) = batch
            .next_question(&self.state)
            .expect("a pending return question");
        batch.answer(question, answer);
        self.continue_cast_wizard();
        true
    }

    /// A concession can remove a paid-for permanent or the effect which made
    /// it eligible. Recheck the board before either committing or asking again.
    pub(in crate::engine) fn refresh_alternative_return_after_departure(&mut self) -> bool {
        let Some(wizard) = &mut self.cast_wizard else {
            return false;
        };
        if wizard.alternative_returns.is_none() {
            return false;
        }
        let caster = wizard.player;
        if self.state.has_left(caster) {
            self.reverse_cast(None);
        } else if self.state.object(wizard.card).is_none() {
            self.reverse_cast(Some(caster));
        } else {
            // The loss belongs to the game, outside the partly announced
            // spell. Rewinding the old cast checkpoint would undo it.
            wizard.started = None;
            self.continue_cast_wizard();
        }
        true
    }
}

//! Keyword actions that say more than who did them, and those known only by
//! the ability that does them: mentor, training and echo
//! ([`Trigger::Performs`]).

use crate::event::{GameEvent, JournalEntry};
use crate::resolve::Resolution;
use crate::state::GameState;
use baylee_cards_dsl::{AbilityDef, CounterKind, KeywordAction, TargetSpec, Trigger};
use baylee_core::ids::{AbilityRef, DamageSourceRef, ObjectId, PlayerId};

use super::combat_keywords::{MENTOR_EFFECTS, MENTOR_TARGET, TRAINING_EFFECTS};

impl GameState {
    fn hears_of(&self, action: KeywordAction) -> bool {
        self.has_trigger_observer(
            |t| matches!(t, Trigger::Performs { action: watched, .. } if *watched == action),
        )
    }

    /// Journals a keyword action done to an object or with a number, if
    /// somebody watches for it.
    pub(crate) fn note_performed_with(
        &mut self,
        action: KeywordAction,
        player: PlayerId,
        object: Option<DamageSourceRef>,
        with: Option<ObjectId>,
        amount: u32,
    ) {
        if self.hears_of(action) {
            let with = with.and_then(|id| self.source_identity(id));
            self.journal.record(GameEvent::PerformedWith {
                action,
                player,
                object,
                with,
                amount,
            });
        }
    }

    /// `player` is about to exile the materials of a craft cost. Journalled
    /// before they go, which is how a material knows what it is exiled for.
    pub(crate) fn note_crafting(&mut self, player: PlayerId) {
        if self.hears_of(KeywordAction::Craft)
            || self.has_trigger_observer(|t| matches!(t, Trigger::ExiledToCraft(_)))
        {
            self.journal.record(GameEvent::Performed {
                action: KeywordAction::Craft,
                player,
                object: None,
            });
        }
    }

    /// A tax was paid: an echo cost, if the resolving ability is echo
    /// (CR 702.30a).
    pub(crate) fn note_tax_paid(&mut self, res: &Resolution) {
        if self.hears_of(KeywordAction::PayEcho) && is_echo(self, res) {
            let source = source_of(self, res);
            self.note_performed(KeywordAction::PayEcho, res.controller, source);
        }
    }
}

/// The permanent whose ability is resolving, as it was when the ability was
/// put on the stack.
fn source_of(state: &GameState, res: &Resolution) -> Option<DamageSourceRef> {
    let version = crate::resolve::source_version(state, res)
        .or_else(|| state.object_or_departed(res.source).map(|o| o.version))?;
    Some(DamageSourceRef {
        object: res.source,
        version,
    })
}

fn is_echo(state: &GameState, res: &Resolution) -> bool {
    state
        .source_identity(res.on_stack)
        .and_then(|ability| super::at_once::definition_on_stack(state, ability))
        .is_some_and(|definition| matches!(definition, AbilityDef::Echo { .. }))
}

/// What the ability that just resolved did, if it is mentor or training and
/// somebody watches for that.
pub(crate) fn as_it_ends(state: &mut GameState, res: &Resolution) {
    let Some(ability) = state.object(res.on_stack) else {
        return;
    };
    if ability.ability.map(|place| place.index) != Some(AbilityRef::SYNTHETIC) {
        return;
    }
    if res.effects.as_slice() == MENTOR_EFFECTS {
        // "Mentors" is the ability resolving, whether or not the counter could
        // be put (CR 702.134c).
        let mentored = ability.target_req().is_some_and(
            |target| matches!(target.spec, TargetSpec::Object(filter) if *filter == MENTOR_TARGET),
        );
        if let (true, Some(&target)) = (mentored, res.targets.first()) {
            let mentor = source_of(state, res);
            state.note_performed_with(
                KeywordAction::Mentor,
                res.controller,
                mentor,
                Some(target),
                0,
            );
        }
    } else if res.effects.as_slice() == TRAINING_EFFECTS {
        // "Trains" is the counter put on it (CR 702.149c).
        let trainee = source_of(state, res);
        let put = since_it_began(state, res.on_stack).any(|entry| {
            matches!(
                entry.event,
                GameEvent::CounterChanged { object, version, kind: CounterKind::P1P1, old, new, .. }
                    if new > old && Some(DamageSourceRef { object, version }) == trainee
            )
        });
        if put {
            state.note_performed(KeywordAction::Train, res.controller, trainee);
        }
    }
}

fn since_it_began(state: &GameState, on_stack: ObjectId) -> impl Iterator<Item = &JournalEntry> {
    state.journal.entries().iter().rev().take_while(move |entry| {
        !matches!(entry.event, GameEvent::StackObjectResolved { object } if object == on_stack)
    })
}

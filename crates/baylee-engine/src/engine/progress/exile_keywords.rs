//! The triggered abilities suspend and rebound give a card in exile
//! (CR 702.62a, 702.88a).
//!
//! They go on the stack like any other, so a player can respond to them,
//! counter them (Stifle) or order them among their own upkeep triggers.
//!
//! `COMPAT(rules_revision 10)`: below it the time counters went off, and the
//! casts were asked about, as the upkeep began or the last counter went, with
//! nothing on the stack.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary
use super::*;
use crate::trigger::PendingTrigger;
use baylee_cards_dsl::{Condition, CounterKind, TriggerEventKind};

/// The rules revision these abilities use the stack from.
const REVISION: u16 = 10;

static COUNTDOWN: &[Effect] = &[Effect::SuspendCountdown];
static LAST_COUNTER: &[Effect] = &[Effect::CastSuspended];
static REBOUND: &[Effect] = &[Effect::CastRebounding];

/// "If this card is suspended": in exile, with suspend and a time counter
/// (CR 702.62b). Asked again as the ability resolves (CR 603.4).
static SUSPENDED: Condition = Condition::SourceMatches(&Filter::Suspended);

/// Which keyword's ability `effects` are, as the reserved index a view names
/// it by, if they are one of these.
pub(super) fn handle(effects: &[Effect]) -> Option<u32> {
    match effects {
        [Effect::SuspendCountdown] => Some(AbilityRef::SUSPEND_COUNTDOWN),
        [Effect::CastSuspended] => Some(AbilityRef::SUSPEND_CAST),
        [Effect::CastRebounding] => Some(AbilityRef::REBOUND),
        _ => None,
    }
}

/// What rebound leaves behind for its owner's next upkeep.
pub(super) fn rebound_action(
    state: &crate::state::GameState,
    card: ObjectId,
) -> crate::state::DelayedAction {
    let version = state.object(card).map_or(0, |o| o.version);
    // COMPAT(rules_revision 10): see the module.
    if state.rules_revision < REVISION {
        return crate::state::DelayedAction::CastFromExileWithoutPaying { card, version };
    }
    crate::state::DelayedAction::Trigger {
        source: card,
        source_version: version,
        effects: REBOUND,
        text: crate::text_changes::TextChangeMap::IDENTITY,
    }
}

impl<L: CardLookup, D: crate::engine::LoopDetection> Engine<L, D> {
    /// Whether suspend acts without the stack in this game.
    pub(super) fn suspend_skips_the_stack(&self) -> bool {
        self.state.rules_revision < REVISION
    }

    /// Asks for each card that lost its last time counter since `scan_from`,
    /// before anything goes on the stack.
    pub(super) fn offer_suspended_at_once(&mut self, scan_from: u64) {
        // COMPAT(rules_revision 10): see the module.
        if !self.suspend_skips_the_stack() {
            return;
        }
        for entry in &self.state.journal.entries()[scan_from as usize..] {
            if let GameEvent::CounterChanged {
                object,
                version,
                kind: CounterKind::Time,
                old: 1..,
                new: 0,
                ..
            } = entry.event
                && let Some(owner) = self
                    .state
                    .object(object)
                    .filter(|o| {
                        o.zone == Zone::Exile && o.version == version && self.object_has_suspend(o)
                    })
                    .map(|o| o.owner)
            {
                self.delayed_queue.push_back((
                    owner,
                    crate::state::DelayedAction::CastFromExileWithoutPaying {
                        card: object,
                        version,
                    },
                ));
            }
        }
    }

    /// Queues suspend's two triggered abilities for what happened since
    /// `scan_from`: an upkeep that began, and a last time counter that went.
    pub(super) fn collect_suspend_triggers(&self, scan_from: u64, out: &mut Vec<PendingTrigger>) {
        if self.suspend_skips_the_stack() {
            return;
        }
        for entry in &self.state.journal.entries()[scan_from as usize..] {
            match entry.event {
                GameEvent::StepChanged {
                    step: Step::Upkeep,
                    active,
                    ..
                } => {
                    for owner in self.state.turn_members(active) {
                        for &card in self.state.zones.list(ZoneLocation::Exile(owner)) {
                            if self
                                .state
                                .object(card)
                                .is_some_and(|o| self.state.is_suspended(o))
                            {
                                self.push_suspend_trigger(
                                    card,
                                    COUNTDOWN,
                                    Some(&SUSPENDED),
                                    entry,
                                    out,
                                );
                            }
                        }
                    }
                }
                // Whatever took it: the upkeep, time travel, or the card's own
                // ability (Greater Gargadon).
                GameEvent::CounterChanged {
                    object,
                    version,
                    kind: CounterKind::Time,
                    old: 1..,
                    new: 0,
                    ..
                } if self.state.object(object).is_some_and(|o| {
                    o.zone == Zone::Exile && o.version == version && self.state.has_suspend(o)
                }) =>
                {
                    self.push_suspend_trigger(object, LAST_COUNTER, None, entry, out);
                }
                _ => {}
            }
        }
    }

    fn push_suspend_trigger(
        &self,
        card: ObjectId,
        effects: &'static [Effect],
        condition: Option<&'static Condition>,
        entry: &crate::event::JournalEntry,
        out: &mut Vec<PendingTrigger>,
    ) {
        let Some(object) = self.state.object(card) else {
            return;
        };
        let mut trigger = triggers::synthetic_copy_etb_trigger(card, object, effects, None);
        // A card in exile has no controller. Its owner's are the abilities.
        trigger.controller = object.owner;
        trigger.event_object = None;
        trigger.synthetic_condition = condition;
        let times = crate::trigger::times_triggered_at(
            &self.state,
            TriggerEventKind::Any,
            card,
            Some(entry),
        );
        out.extend(std::iter::repeat_n(trigger, times as usize));
    }
}

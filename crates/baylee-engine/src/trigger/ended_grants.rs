//! A departure asks what each permanent had just before the event (CR 603.10a).
//! The first move of an instruction freezes the grants and the rules that
//! multiply or suppress triggers. All the moves of that instruction share the
//! answer, even if an arrival brings the board up to date between two moves.
//! The next instruction asks afresh. Nothing is kept past the trigger scan.

use baylee_cards_dsl::{Duration, Modifier, StaticRule};
use baylee_core::ids::{DamageSourceRef, ObjectId, PlayerId};
use smallvec::SmallVec;

use crate::effects::{ContinuousEffect, EffectFilter};
use crate::event::{GameEvent, JournalEntry};
use crate::object::Status;
use crate::state::{GameState, ReplacementEntry};
use crate::text_changes::TextChangeMap;
use crate::zone::Zone;

pub(crate) const REVISION: u16 = 8;

#[cfg(test)]
std::thread_local! {
    pub(crate) static DEPARTURE_VISITS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

#[derive(Clone, Debug)]
pub(crate) struct Departure {
    pub after: u64,
    pub until: Option<u64>,
    pub rules: Vec<ReplacementEntry>,
    pub grants: Vec<Grant>,
}

impl Departure {
    pub(crate) fn includes(&self, seq: u64) -> bool {
        self.after < seq && self.until.is_none_or(|last| seq <= last)
    }
}

#[derive(Clone, Copy, Debug, Hash)]
pub(crate) struct Recipient {
    pub identity: DamageSourceRef,
    pub controller: PlayerId,
    pub timestamp: u64,
}

/// One effect id per granting ability. Two identical abilities at different
/// indices each register an effect and each give a trigger (CR 113.2c).
#[derive(Clone, Debug)]
pub(crate) struct Grant {
    pub effect: ContinuousEffect,
    pub grantor: Option<DamageSourceRef>,
    pub text: TextChangeMap,
    pub recipients: SmallVec<[Recipient; 1]>,
}

impl Grant {
    pub(crate) fn recipient(&self, id: ObjectId) -> Option<Recipient> {
        self.recipients
            .iter()
            .find(|r| r.identity.object == id)
            .copied()
    }
}

pub(crate) const fn is_about_triggering(modifier: &Modifier) -> bool {
    matches!(
        modifier,
        Modifier::GrantTriggered { .. }
            | Modifier::GrantTriggeredUpToOne { .. }
            | Modifier::GrantTriggeredDefinition(_)
            | Modifier::Rule(StaticRule::TriggersAgain)
    )
}

/// Live effects answer ordinary events. Only the grants frozen for a
/// departure answer look-back questions about that departure.
#[derive(Clone, Copy)]
pub(super) struct Granted<'a> {
    pub effect: &'a ContinuousEffect,
    pub frozen: Option<(&'a Departure, &'a Grant)>,
}

impl<'a> Granted<'a> {
    pub(super) const fn in_force(effect: &'a ContinuousEffect) -> Self {
        Self {
            effect,
            frozen: None,
        }
    }

    pub(super) fn stood_at(
        &self,
        state: &GameState,
        entry: &JournalEntry,
        look_back: bool,
    ) -> bool {
        #[cfg(test)]
        if is_departure(entry) {
            DEPARTURE_VISITS.set(DEPARTURE_VISITS.get() + 1);
        }
        // COMPAT(rules_revision 8): earlier scans asked the surviving effects
        // and the grants of sources that left anywhere in the batch.
        if state.rules_revision < REVISION {
            return true;
        }
        if look_back && is_departure(entry) {
            self.frozen
                .is_some_and(|(span, _)| span.includes(entry.seq))
        } else {
            self.frozen.is_none()
        }
    }
}

pub(crate) fn is_departure(entry: &JournalEntry) -> bool {
    matches!(
        entry.event,
        GameEvent::ZoneChanged {
            from: Zone::Battlefield,
            ..
        }
    )
}

impl GameState {
    pub(crate) fn may_grant_or_repeat_triggers(&self) -> bool {
        self.effects.may_grant_triggered()
            || self.effects.may_have_rules(StaticRule::TriggersAgain.bit())
    }

    /// Called before unpairing, detaching or changing the first departing
    /// object's version. There may be no grants even though the next move
    /// will bring one into force.
    pub(crate) fn before_departure(&mut self) {
        // COMPAT(rules_revision 8): no pre-event record on earlier revisions.
        if self.rules_revision < REVISION
            || (!self.may_grant_or_repeat_triggers()
                && !self.effects.may_have_static_trigger_grants()
                && !self
                    .replacement_rules
                    .iter()
                    .any(super::rules_then::is_about_triggering))
            || self
                .trigger_rules
                .departures
                .last()
                .is_some_and(|s| s.until.is_none())
        {
            return;
        }
        let entries = self.journal.entries();
        let since = entries.partition_point(|entry| entry.seq <= self.grants_held_at);
        if entries[since..].iter().any(is_departure) {
            return;
        }
        // A previous instruction can turn a static on or off without a move.
        if self.effects.may_have_static_trigger_grants() {
            let lookup = self.bases.clone();
            self.sync_board_rules(lookup.as_ref());
        }
        let grants = self
            .effects
            .iter()
            .filter(|fx| is_about_triggering(&fx.modifier))
            .filter_map(|fx| self.freeze_grant(fx))
            .collect::<Vec<_>>();
        let rules = self
            .replacement_rules
            .iter()
            .filter(|rule| super::rules_then::is_about_triggering(rule))
            .copied()
            .collect::<Vec<_>>();
        if !grants.is_empty() || !rules.is_empty() {
            self.trigger_rules.departures.push(Departure {
                after: self.grants_held_at,
                until: None,
                grants,
                rules,
            });
        }
    }

    fn freeze_grant(&self, fx: &ContinuousEffect) -> Option<Grant> {
        let recipient = |id| {
            let obj = self.object(id)?;
            (obj.zone == Zone::Battlefield
                && !obj.status.contains(Status::PHASED_OUT)
                && crate::effects::applies_to(self, fx, obj))
            .then_some(Recipient {
                identity: DamageSourceRef {
                    object: id,
                    version: obj.version,
                },
                controller: obj.controller,
                timestamp: obj.timestamp,
            })
        };
        let recipients: SmallVec<[_; 1]> = match fx.filter {
            EffectFilter::ObjectIs(id, _) => smallvec::smallvec![recipient(id)?],
            _ => self.battlefield_seen().filter_map(recipient).collect(),
        };
        (!recipients.is_empty()).then(|| Grant {
            effect: fx.clone(),
            grantor: fx.source.and_then(|id| self.source_identity(id)),
            text: self.effect_text(fx),
            recipients,
        })
    }

    /// The last instruction, payment or pass of state-based actions is over.
    pub(crate) fn close_departures(&mut self) {
        self.grants_held_at = self.journal.last_seq();
        if let Some(span) = self.trigger_rules.departures.last_mut() {
            span.until.get_or_insert(self.grants_held_at);
        }
    }

    pub(crate) fn departure_at(&self, seq: u64) -> Option<&Departure> {
        self.trigger_rules
            .departures
            .iter()
            .find(|span| span.includes(seq))
    }

    // COMPAT(rules_revision 8): the old scan kept only effects that ended
    // with their own source, in departure order. That list enters the hash.
    pub(crate) fn keep_grants_of_leaving_source(&mut self, id: ObjectId) {
        if self.rules_revision >= REVISION || !self.may_grant_or_repeat_triggers() {
            return;
        }
        for fx in self.effects.iter() {
            if fx.source == Some(id)
                && matches!(
                    fx.duration,
                    Duration::WhileSourceOnBattlefield
                        | Duration::WhileYouControlSource
                        | Duration::WhileSourceTapped { .. }
                )
                && is_about_triggering(&fx.modifier)
                && !self.ltb_trigger_grants.iter().any(|kept| kept.id == fx.id)
            {
                self.ltb_trigger_grants.push(fx.clone());
            }
        }
    }
}

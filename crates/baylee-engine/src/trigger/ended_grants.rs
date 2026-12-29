//! Granted triggered abilities whose effect ended since the last scan for
//! triggers.
//!
//! What triggers as a permanent leaves the battlefield is asked about as it was
//! right before (CR 603.10a). By the time triggers are collected the effect that
//! granted the ability can be over: it named the permanent that left, came from
//! it, or stood on a condition that permanent met. So it is kept here until the
//! scan has passed the event, with the last event it stood for.
//!
//! `COMPAT(rules_revision 8)`: below it only an effect that ended with its own
//! source was kept, and only what left together with that source was asked.

use baylee_cards_dsl::{Duration, Modifier, StaticRule};
use baylee_core::ids::ObjectId;

use crate::effects::{ContinuousEffect, EffectFilter, applies_to_snapshot};
use crate::event::{GameEvent, JournalEntry};
use crate::object::GameObject;
use crate::state::GameState;
use crate::zone::Zone;

/// The first revision that looks back at every granted ability.
pub(crate) const REVISION: u16 = 8;

/// A grant that ended since the last scan.
#[derive(Clone, Debug)]
pub(crate) struct EndedGrant {
    pub effect: ContinuousEffect,
    /// The last event it stood for; `None` below [`REVISION`].
    pub until: Option<u64>,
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

/// Events that go before a permanent's departure and leave the board as it is:
/// what is announced, revealed or chosen, and how a cost is paid.
const fn is_only_said(event: &GameEvent) -> bool {
    matches!(
        event,
        GameEvent::AbilityActivated { .. }
            | GameEvent::SpellCast { .. }
            | GameEvent::ZoneChanged {
                to: Zone::Stack,
                ..
            }
            | GameEvent::BecameTarget { .. }
            | GameEvent::PlayerBecameTarget { .. }
            | GameEvent::Revealed { .. }
            | GameEvent::CardsKept { .. }
            | GameEvent::CardsChosen { .. }
            | GameEvent::Voted { .. }
            | GameEvent::VotedOption { .. }
            | GameEvent::ManaProduced { .. }
            | GameEvent::ManaExpended { .. }
            | GameEvent::ObjectTapped { .. }
            | GameEvent::StackObjectResolved { .. }
            | GameEvent::Performed { .. }
    )
}

/// A grant as a scan reads it.
#[derive(Clone, Copy)]
pub(super) struct Granted<'a> {
    pub effect: &'a ContinuousEffect,
    /// The last event it stood for, or `None` for one that is in force.
    until: Option<u64>,
}

impl<'a> Granted<'a> {
    pub(super) const fn in_force(effect: &'a ContinuousEffect) -> Self {
        Self {
            effect,
            until: None,
        }
    }

    pub(super) const fn is_over(&self) -> bool {
        self.until.is_some()
    }

    /// Whether it stood right before the event at `at`.
    pub(super) fn stood_at(&self, events: &[JournalEntry], at: usize) -> bool {
        self.until
            .is_none_or(|until| super::event_groups::first_seq_of_move(events, at) <= until)
    }

    /// Whether the static ability it came from is in force again, for a source
    /// that left and came back, and says the same of `object`.
    pub(super) fn is_said_again(&self, state: &GameState, object: &GameObject) -> bool {
        self.is_over()
            && self.effect.origin.is_static()
            && state.effects.iter().any(|now| {
                now.source == self.effect.source
                    && now.modifier == self.effect.modifier
                    && applies_to_snapshot(state, now, object)
            })
    }
}

impl GameState {
    fn may_grant_or_repeat_triggers(&self) -> bool {
        self.effects.may_grant_triggered()
            || self.effects.may_have_rules(StaticRule::TriggersAgain.bit())
    }

    /// Ends every effect `ends` names and keeps the abilities they granted for
    /// the events up to `until`.
    pub(crate) fn end_effects(&mut self, until: u64, ends: impl Fn(&ContinuousEffect) -> bool) {
        self.keep_ended_grants(until, &ends);
        self.effects.remove_where(ends);
    }

    /// Keeps the abilities that the effects `ends` names granted, for the events
    /// up to `until`. What was kept as its source left is kept already.
    pub(crate) fn keep_ended_grants(
        &mut self,
        until: u64,
        ends: impl Fn(&ContinuousEffect) -> bool,
    ) {
        if self.rules_revision < REVISION || !self.may_grant_or_repeat_triggers() {
            return;
        }
        for fx in self.effects.iter() {
            if is_about_triggering(&fx.modifier)
                && ends(fx)
                && !self
                    .ltb_trigger_grants
                    .iter()
                    .any(|kept| kept.effect.id == fx.id)
            {
                self.ltb_trigger_grants.push(EndedGrant {
                    effect: fx.clone(),
                    until: Some(until),
                });
            }
        }
    }

    /// The last event that a static ability stood for whose condition is found
    /// not to hold: the first that left the battlefield since the conditions were
    /// last asked, where nothing before it can have ended the condition. What
    /// happened between two such moments is one resolution or one check, and
    /// which part of it ended the condition is not known: then it is as if it
    /// had ended before all of it.
    pub(crate) fn last_event_before_a_lapse(&self) -> u64 {
        let entries = self.journal.entries();
        let since = entries.partition_point(|entry| entry.seq <= self.statics_held_at);
        entries[since..]
            .iter()
            .find(|entry| !is_only_said(&entry.event))
            .filter(|entry| {
                matches!(
                    entry.event,
                    GameEvent::ZoneChanged {
                        from: Zone::Battlefield,
                        ..
                    }
                )
            })
            .map_or(self.statics_held_at, |entry| entry.seq)
    }

    /// Keeps the grants whose effect ends with its source as `id` leaves the
    /// battlefield.
    pub(crate) fn keep_grants_of_leaving_source(&mut self, id: ObjectId) {
        if !self.may_grant_or_repeat_triggers() {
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
                && !self
                    .ltb_trigger_grants
                    .iter()
                    .any(|kept| kept.effect.id == fx.id)
            {
                self.ltb_trigger_grants.push(EndedGrant {
                    effect: fx.clone(),
                    until: None,
                });
            }
        }
    }

    /// The move of `id` off the battlefield is in the journal: what ended with it
    /// stood until then. What applies perpetually goes on with the card, and
    /// what left had it too.
    pub(crate) fn grants_stood_until_it_left(&mut self, id: ObjectId) {
        if self.rules_revision < REVISION || !self.may_grant_or_repeat_triggers() {
            return;
        }
        let until = Some(self.journal.last_seq());
        for kept in &mut self.ltb_trigger_grants {
            if kept.until.is_none() && kept.effect.source == Some(id) {
                kept.until = until;
            }
        }
        if !self.effects.may_have_indefinite_object() {
            return;
        }
        let Some(version) = self.object(id).map(|object| object.version) else {
            return;
        };
        for fx in self.effects.iter() {
            if fx.duration == Duration::Perpetual
                && matches!(fx.filter, EffectFilter::ObjectIs(of, at) if (of, at) == (id, version))
                && is_about_triggering(&fx.modifier)
            {
                let mut effect = fx.clone();
                effect.filter = EffectFilter::ObjectIs(id, version.wrapping_sub(1));
                self.ltb_trigger_grants.push(EndedGrant { effect, until });
            }
        }
    }

    /// The grants that are over and that this scan still has to ask about.
    /// `departed` names what left the battlefield in the batch, on the pass over
    /// it.
    pub(super) fn ended_grants<'a>(
        &'a self,
        departed: &'a [ObjectId],
    ) -> impl Iterator<Item = Granted<'a>> {
        self.ltb_trigger_grants.iter().filter_map(|kept| {
            let effect = &kept.effect;
            let is_live =
                effect.duration != Duration::Perpetual && self.effects.contains(effect.id);
            if is_live {
                return None;
            }
            let left_together = effect.source.is_some_and(|id| departed.contains(&id));
            // COMPAT(rules_revision 8): below it nobody else is asked.
            if self.rules_revision < REVISION {
                return left_together.then_some(Granted::in_force(effect));
            }
            // What leaves in one batch counts as leaving together, whatever
            // caused each move.
            let until = if left_together { u64::MAX } else { kept.until? };
            Some(Granted {
                effect,
                until: Some(until),
            })
        })
    }
}

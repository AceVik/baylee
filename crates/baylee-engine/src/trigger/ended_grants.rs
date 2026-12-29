//! Granted triggered abilities whose effect ended since the last scan for
//! triggers.
//!
//! What triggers as a permanent leaves the battlefield is asked about as it was
//! right before (CR 603.10a). By the time triggers are collected the effect that
//! granted the ability can be over: it named the permanent that left, came from
//! it, or stood on a condition that permanent met. So it is kept here until the
//! scan has passed the event, with the last event it stood for.
//!
//! One instruction of a resolution is one event, and so is what happens between
//! two passes of the engine: one check of state-based actions, one payment. What
//! ends as its source leaves stood for all of that event, whichever of the
//! permanents the engine moved first, and for nothing after it.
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
    /// The last event it stood for. `None` while the event it ended in is not
    /// over, and always below [`REVISION`].
    pub until: Option<u64>,
}

impl EndedGrant {
    /// Whether it stood right before the event numbered `seq`. One without a
    /// number happens now.
    pub(crate) fn stood_at(&self, seq: Option<u64>) -> bool {
        self.until
            .is_none_or(|until| seq.is_some_and(|seq| seq <= until))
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

/// A grant as a scan reads it.
#[derive(Clone, Copy)]
pub(super) struct Granted<'a> {
    pub effect: &'a ContinuousEffect,
    /// What was kept of it once it had ended, or `None` for one in force.
    ended: Option<&'a EndedGrant>,
}

impl<'a> Granted<'a> {
    pub(super) const fn in_force(effect: &'a ContinuousEffect) -> Self {
        Self {
            effect,
            ended: None,
        }
    }

    pub(super) const fn is_over(&self) -> bool {
        self.ended.is_some()
    }

    /// Whether it stood right before the event numbered `seq`.
    pub(super) fn stood_at(&self, seq: u64) -> bool {
        self.ended.is_none_or(|kept| kept.stood_at(Some(seq)))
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
    pub(crate) fn may_grant_or_repeat_triggers(&self) -> bool {
        self.effects.may_grant_triggered()
            || self.effects.may_have_rules(StaticRule::TriggersAgain.bit())
    }

    /// One event is over and the next has not begun. Asks which granted abilities
    /// it ended although their source is still there, and closes what it ended.
    pub(crate) fn note_ended_grants(&mut self) {
        // COMPAT(rules_revision 8): below it a condition was asked between two
        // passes of the engine only.
        if self.rules_revision < REVISION {
            return;
        }
        if self.may_grant_or_repeat_triggers() {
            let lapsed = self.lapsed_trigger_grants();
            if !lapsed.is_empty() {
                self.keep_ended_grants(self.last_event_before_a_lapse(), |effect| {
                    lapsed.contains(&effect.id)
                });
            }
        }
        self.close_ended_grants();
    }

    /// What ended in the event that is now over stood for all of it.
    pub(crate) fn close_ended_grants(&mut self) {
        let last = self.journal.last_seq();
        self.grants_held_at = last;
        if self.rules_revision < REVISION {
            return;
        }
        for kept in &mut self.ltb_trigger_grants {
            kept.until.get_or_insert(last);
        }
    }

    /// Ends every effect `ends` names and keeps the abilities they granted for
    /// the events up to `until`, or for all of the event that is not over yet.
    pub(crate) fn end_effects(
        &mut self,
        until: Option<u64>,
        ends: impl Fn(&ContinuousEffect) -> bool,
    ) {
        self.keep_ended_grants(until, &ends);
        self.effects.remove_where(ends);
    }

    /// Keeps the abilities that the effects `ends` names granted, for the events
    /// up to `until`, as [`Self::end_effects`] does. What was kept as its source
    /// left is kept already.
    pub(crate) fn keep_ended_grants(
        &mut self,
        until: Option<u64>,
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
                    until,
                });
            }
        }
    }

    /// The last event that a grant stood for which is found to be over. Where a
    /// permanent left since it was last asked, that ended it, and it stands for
    /// all of that event, which may not be over: `None`. An ability lost or a
    /// condition gone with nobody leaving ended before it.
    pub(crate) fn last_event_before_a_lapse(&self) -> Option<u64> {
        let entries = self.journal.entries();
        let since = entries.partition_point(|entry| entry.seq <= self.grants_held_at);
        let left = |entry: &JournalEntry| {
            matches!(
                entry.event,
                GameEvent::ZoneChanged {
                    from: Zone::Battlefield,
                    ..
                }
            )
        };
        (!entries[since..].iter().any(left)).then_some(self.grants_held_at)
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

    /// `id` has left the battlefield. What applies to it perpetually goes on with
    /// the card, and what left had it too.
    pub(crate) fn keep_perpetual_grants_of(&mut self, id: ObjectId) {
        if self.rules_revision < REVISION
            || !self.may_grant_or_repeat_triggers()
            || !self.effects.may_have_indefinite_object()
        {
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
                self.ltb_trigger_grants.push(EndedGrant {
                    effect,
                    until: None,
                });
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
            // COMPAT(rules_revision 8): below it only what left in one batch with
            // the source is asked, whatever caused each move and in any order.
            if self.rules_revision < REVISION {
                let left_together = effect.source.is_some_and(|id| departed.contains(&id));
                return left_together.then_some(Granted::in_force(effect));
            }
            Some(Granted {
                effect,
                ended: Some(kept),
            })
        })
    }
}

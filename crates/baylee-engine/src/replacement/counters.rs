//! Counter placement, removal and replacement multipliers.

use super::{counter_effects, counter_limits, eval};
use crate::{event::GameEvent, state::GameState};
use baylee_core::ids::{DamageSourceRef, ObjectId, PlayerId};
use baylee_core::types::TypeSet;

/// Controller and type of a counter recipient when the placement begins.
#[derive(Clone, Copy)]
pub(crate) struct CounterRecipient {
    controller: PlayerId,
    was_creature: bool,
}

pub(crate) fn counter_recipient(state: &GameState, id: ObjectId) -> Option<CounterRecipient> {
    let object = state
        .object(id)
        .filter(|object| object.zone == crate::zone::Zone::Battlefield)?;
    let (controller, types) = if state.characteristics_generation == state.effects.generation {
        (object.controller, object.characteristics().types)
    } else {
        let projected = crate::layers::recompute(state, object);
        (projected.controller, projected.characteristics.types)
    };
    Some(CounterRecipient {
        controller,
        was_creature: types.contains(TypeSet::CREATURE),
    })
}

/// How many times over counters put on `target` are actually put on it
/// (CR 614.16).
///
/// The mirror of [`token_multiplier`] and read the other way round, because
/// this rule's filter is over the **object receiving them**: "a permanent
/// you control" is about the permanent, whoever's effect is placing them.
/// So the filter is matched against `target` with the *replacement's* own
/// controller as "you" — an opponent's spell putting a counter on my
/// creature is doubled by my Doubling Season, and mine putting one on
/// theirs is not.
#[must_use]
pub fn counter_multiplier(state: &GameState, target: ObjectId) -> u16 {
    let Some(target_obj) = state.object(target) else {
        return 1;
    };
    let mut count = 1u16;
    for entry in &state.replacement_rules {
        let factor = match entry.rule {
            baylee_cards_dsl::ReplacementRule::DoubleCounterPlacement { object_filter } => {
                Some((object_filter, 2))
            }
            baylee_cards_dsl::ReplacementRule::ModifyCounterPlacement {
                object_filter,
                kind: None,
                placer: None,
                op: baylee_cards_dsl::CounterReplaceOp::Multiply(factor),
                ..
            } => Some((object_filter, factor)),
            _ => None,
        };
        if let Some((object_filter, factor)) = factor
            && state.object_in_range(entry.controller, target)
            && eval::matches(
                object_filter,
                state,
                target_obj,
                entry.controller,
                entry.source,
            )
        {
            #[cfg(any(test, feature = "test-support"))]
            crate::ability_log::replaced(entry);
            count = count.saturating_mul(factor);
        }
    }
    count
}

/// Puts `n` counters of `kind` on `id`, after the replacements that
/// multiply them, and records the change.
///
/// Every effect that puts counters on a permanent goes through here. The
/// journal entry and the projection invalidation are part of the door and
/// not of the caller: a counter is a characteristic input (CR 613.4c), so
/// one placed without invalidating leaves the creature drawn at its old
/// size until something else asks for a pass.
pub fn put_counters(
    state: &mut GameState,
    id: ObjectId,
    kind: baylee_cards_dsl::CounterKind,
    n: u16,
) {
    let Some(by) = state.object(id).map(|o| o.controller) else {
        return;
    };
    put_counters_by(state, by, id, kind, n);
}

/// Resolving effects name the player placing the counters, independently of
/// the recipient's controller (CR 122.6a, Hapatra).
pub fn put_counters_by(
    state: &mut GameState,
    by: PlayerId,
    id: ObjectId,
    kind: baylee_cards_dsl::CounterKind,
    n: u16,
) {
    put_counter_group_by(state, by, id, vec![(kind, n)]);
}

/// Whether a counter `by` would put on `id` as a cost can be put there at
/// all: "can't have counters put on it" makes such a cost unpayable
/// (CR 118.3), it does not make it free.
pub(crate) fn can_be_put_as_a_cost(
    state: &GameState,
    by: PlayerId,
    id: ObjectId,
    kind: baylee_cards_dsl::CounterKind,
) -> bool {
    // COMPAT(rules_revision 6): below it the cost was paid with no counter.
    state.rules_revision < 6
        || super::counter_order::plan(state, by, id, vec![(kind, 1)], false, None)
            .is_none_or(|plan| !plan.forbids(kind))
}

/// Counter placement from a cost or turn-based action. Unconditional
/// counter replacements apply; effect-only doublers initially do not.
/// An additive replacement itself puts counters, so it can make those
/// doublers applicable under CR 614.16.
///
/// There is one caller, and CR 614.16 is why it is separate. A
/// counter-doubling replacement applies to what "the effect of a resolving
/// spell or ability" places and to what another replacement effect places —
/// and a **turn-based action** is neither of those. The lore counter a Saga
/// takes as its controller's precombat main phase begins is exactly that
/// (CR 505.4, CR 715.3c, both of which say it does not use the stack), so it
/// comes through here. The counter it takes as it *enters* is a replacement
/// effect (CR 614.1c) and goes through [`put_counters`] like everything else.
pub fn record_counters(
    state: &mut GameState,
    id: ObjectId,
    kind: baylee_cards_dsl::CounterKind,
    n: u16,
) {
    let Some(by) = state.object(id).map(|o| o.controller) else {
        return;
    };
    record_counters_by(state, by, id, kind, n);
}

/// Places counters for a cost or turn-based action with its placing player.
pub fn record_counters_by(
    state: &mut GameState,
    by: PlayerId,
    id: ObjectId,
    kind: baylee_cards_dsl::CounterKind,
    n: u16,
) {
    place_counters_by(state, by, id, vec![(kind, n)], false, None);
}

/// An instruction that cannot exceed this absolute number after replacements.
pub fn put_counters_bounded_by(
    state: &mut GameState,
    by: PlayerId,
    id: ObjectId,
    kind: baylee_cards_dsl::CounterKind,
    n: u16,
    maximum: u16,
) {
    place_counters_by(state, by, id, vec![(kind, n)], true, Some(maximum));
}

/// A simultaneous set of counter kinds shares one replacement ordering.
pub(crate) fn put_counter_group_by(
    state: &mut GameState,
    by: PlayerId,
    id: ObjectId,
    counters: Vec<(baylee_cards_dsl::CounterKind, u16)>,
) {
    place_counters_by(state, by, id, counters, true, None);
}

fn place_counters_by(
    state: &mut GameState,
    by: PlayerId,
    id: ObjectId,
    counters: Vec<(baylee_cards_dsl::CounterKind, u16)>,
    by_effect: bool,
    maximum: Option<u16>,
) {
    for &(kind, n) in &counters {
        if n == 0 {
            commit_counters_by(state, by, id, kind, 0, None);
        }
    }
    let Some(plan) = super::counter_order::plan(state, by, id, counters, by_effect, maximum) else {
        return;
    };
    super::counter_order::enqueue_batch(state, vec![plan], Vec::new());
}

/// Commit a fully replaced placement, without reapplying its replacements.
pub(crate) fn commit_counters_by(
    state: &mut GameState,
    by: PlayerId,
    id: ObjectId,
    kind: baylee_cards_dsl::CounterKind,
    n: u16,
    recipient: Option<CounterRecipient>,
) {
    let n = counter_limits::room(state, id, kind).map_or(n, |room| n.min(room));
    let Some(obj) = state.object_mut(id) else {
        return;
    };
    let (old, version) = (obj.counters.get(kind), obj.version);
    let new = obj.counters.add(kind, n);
    let placed = new > old;
    let reference = DamageSourceRef {
        object: id,
        version,
    };
    let first_this_turn = placed && state.per_turn.counter_placements.insert((reference, kind));
    if placed {
        let placer = crate::state::CounterPlacerRecord {
            target: reference,
            kind,
            by,
        };
        if !state.per_turn.counter_placers.items.contains(&placer) {
            state.per_turn.counter_placers.items.push(placer);
        }
        if let Some(recipient) = recipient {
            let fact = crate::state::per_turn::CounterPlacementFact {
                target: reference,
                kind,
                by,
                controller: recipient.controller,
                was_creature: recipient.was_creature,
            };
            let facts = &mut state.per_turn.counter_placement_facts.items;
            if !facts.contains(&fact) {
                facts.push(fact);
            }
        }
    }
    state.journal.record(GameEvent::CounterChanged {
        object: id,
        version,
        by: placed.then_some(by),
        first_this_turn,
        kind,
        old,
        new,
    });
    if placed {
        counter_effects::placed(state, id, kind);
    }
    state.invalidate_projections();
}

/// Takes `n` counters of `kind` off `id`, records the change, and answers how
/// many actually came off.
///
/// The sibling of [`record_counters`] and in this module for the reason that
/// one is: the journal entry and the projection invalidation are part of the
/// door. A +1/+1 counter spent on Walking Ballista's ping makes the creature
/// smaller, and a removal that skipped the invalidation would leave it drawn
/// at its old size and, worse, leave the state-based action that kills it at
/// nought toughness reading a cached projection.
///
/// It takes no multiplier, and that is the asymmetry rather than an omission:
/// CR 614.16 and the counter-doubling replacements are about counters being
/// **put** on a permanent, and Magic prints nothing that multiplies a
/// removal. A cost of one counter is a cost of one counter under any number
/// of Doubling Seasons.
///
/// It also saturates rather than refusing. Every caller has already checked
/// that enough are there — `can_afford` for a cost, the rules for everything
/// else — and a door that could half-fail would make the two answers
/// disagree at the one moment it matters.
pub fn remove_counters(
    state: &mut GameState,
    id: ObjectId,
    kind: baylee_cards_dsl::CounterKind,
    n: u16,
) -> u16 {
    remove_counters_by(state, id, kind, n, None)
}

/// [`remove_counters`], naming the player whose effect removes them, which
/// the journal keeps: Divine Intervention's "when **you** remove the last
/// intervention counter" (`Trigger::LastCounterRemoved`) asks it.
pub fn remove_counters_by(
    state: &mut GameState,
    id: ObjectId,
    kind: baylee_cards_dsl::CounterKind,
    n: u16,
    by: Option<baylee_core::ids::PlayerId>,
) -> u16 {
    let defeat = crate::trigger::battles::removal_event(state, id, kind, n);
    let mut taken = 0;
    if let Some(obj) = state.object_mut(id) {
        let version = obj.version;
        let old = obj.counters.get(kind);
        taken = old.min(n);
        let new = old - taken;
        obj.counters.set(kind, new);
        state.journal.record(GameEvent::CounterChanged {
            object: id,
            version,
            by,
            first_this_turn: false,
            kind,
            old,
            new,
        });
    }
    if let Some(event) = defeat {
        state.journal.record(event);
    }
    state.invalidate_projections();
    crate::resolve::linked_counters::expire(state);
    if kind == baylee_cards_dsl::CounterKind::Hone
        && state
            .object(id)
            .is_none_or(|object| object.counters.get(kind) == 0)
    {
        state.effects.remove_where(|effect| {
            effect.origin == crate::effects::EffectOrigin::Counter(kind)
                && effect.source == Some(id)
        });
    }
    taken
}

/// CR 122.5: both halves must be possible, for the exact battlefield objects.
#[doc(hidden)]
pub fn can_move_counter(
    state: &GameState,
    from: DamageSourceRef,
    to: DamageSourceRef,
    kind: baylee_cards_dsl::CounterKind,
) -> bool {
    if from.object == to.object || counter_limits::room(state, to.object, kind) == Some(0) {
        return false;
    }
    let current = |reference: DamageSourceRef| {
        state.object(reference.object).filter(|object| {
            object.version == reference.version
                && object.zone == crate::zone::Zone::Battlefield
                && !object.status.contains(crate::object::Status::PHASED_OUT)
        })
    };
    current(from).is_some_and(|object| object.counters.get(kind) > 0) && current(to).is_some()
}

/// Moving removes one counter; destination placement still applies replacements.
#[doc(hidden)]
#[cfg(feature = "test-support")]
pub fn move_counter(
    state: &mut GameState,
    by: PlayerId,
    from: DamageSourceRef,
    to: DamageSourceRef,
    kind: baylee_cards_dsl::CounterKind,
) {
    let _ = move_counters(state, by, from, to, kind, 1);
}

/// Moves up to `n` counters of `kind` from `from` onto `to` in a single
/// CR 122.5 event, returning how many counters were actually removed and moved.
/// Destination counter limits (`CounterMaximum`) cap the move before removal,
/// and destination counter placement replacements apply once to the moved batch.
#[doc(hidden)]
pub fn move_counters(
    state: &mut GameState,
    by: PlayerId,
    from: DamageSourceRef,
    to: DamageSourceRef,
    kind: baylee_cards_dsl::CounterKind,
    n: u16,
) -> u16 {
    if n == 0 || !can_move_counter(state, from, to, kind) {
        return 0;
    }
    let available = state
        .object(from.object)
        .map_or(0, |object| object.counters.get(kind));
    let capped = counter_limits::room(state, to.object, kind).map_or(n, |room| n.min(room));
    let to_move = available.min(capped);
    if to_move == 0 {
        return 0;
    }
    let taken = remove_counters_by(state, from.object, kind, to_move, Some(by));
    if taken > 0 {
        put_counters_by(state, by, to.object, kind, taken);
    }
    taken
}

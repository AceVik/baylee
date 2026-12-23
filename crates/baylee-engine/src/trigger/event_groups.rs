//! Predicates over one declaration or one simultaneous damage event.
use crate::event::{GameEvent, JournalEntry};
use crate::state::GameState;
use crate::text_changes::RuleContext;
use baylee_cards_dsl::Filter;
use baylee_core::ids::PlayerId;

/// Recover an embedded event's row without searching the entire contiguous batch.
/// Address arithmetic never dereferences a pointer; the final identity check also
/// rejects external events and equal-valued copies. A subslice is its own batch.
pub(super) fn index_of_event(event: &GameEvent, batch: &[JournalEntry]) -> Option<usize> {
    let first = &batch.first()?.event;
    let offset = std::ptr::from_ref(event)
        .addr()
        .checked_sub(std::ptr::from_ref(first).addr())?;
    let stride = size_of::<JournalEntry>();
    if !offset.is_multiple_of(stride) {
        return None;
    }
    let index = offset / stride;
    batch
        .get(index)
        .filter(|entry| std::ptr::eq(&raw const entry.event, event))
        .map(|_| index)
}

pub(super) fn attack_threshold(
    event: &GameEvent,
    batch: &[JournalEntry],
    state: &GameState,
    you: PlayerId,
    minimum: u8,
    filter: Option<(&Filter, RuleContext)>,
) -> bool {
    let mut matching = batch.iter().filter(|entry| {
        let GameEvent::BecameAttacker { object, .. } = entry.event else {
            return false;
        };
        state.object(object).is_some_and(|object| {
            object.controller == you
                && object
                    .characteristics()
                    .types
                    .contains(baylee_core::types::TypeSet::CREATURE)
                && filter.is_none_or(|(filter, context)| {
                    crate::eval::matches_with_context(filter, state, object, you, context)
                })
        })
    });
    matching.next().is_some_and(|first| {
        std::ptr::eq(&raw const first.event, event)
            && (minimum <= 1
                || matching.take(usize::from(minimum - 1)).count() == usize::from(minimum - 1))
    })
}

/// The creatures of `you` that were declared as attackers, on the first of
/// them, when they are exactly `n`: whomever each of them attacks.
pub(super) fn exact_attackers(
    event: &GameEvent,
    batch: &[JournalEntry],
    state: &GameState,
    you: PlayerId,
    n: u8,
) -> Option<Vec<baylee_core::ids::DamageSourceRef>> {
    let mut first = None;
    let mut declared = Vec::with_capacity(usize::from(n));
    for entry in batch {
        let GameEvent::BecameAttacker { object, .. } = entry.event else {
            continue;
        };
        let Some(attacker) = state.object(object).filter(|o| o.controller == you) else {
            continue;
        };
        first.get_or_insert(&raw const entry.event);
        declared.push(baylee_core::ids::DamageSourceRef {
            object,
            version: attacker.version,
        });
    }
    let is_first = first.is_some_and(|first| std::ptr::eq(first, event));
    (is_first && declared.len() == usize::from(n)).then_some(declared)
}

pub(super) fn first_matching_damage(
    event: &GameEvent,
    batch: &[JournalEntry],
    state: &GameState,
    you: PlayerId,
    context: RuleContext,
    filter: &Filter,
) -> bool {
    let GameEvent::DamageDealt { target, .. } = event else {
        return false;
    };
    batch
        .iter()
        .find(|entry| matching_damage(entry, *target, batch, state, you, context, filter).is_some())
        .is_some_and(|first| std::ptr::eq(&raw const first.event, event))
}

/// The matching sources that dealt combat damage to the player `event` names
/// in that damage event, in the order it lists them, each once and as the
/// object it was then ([`Trigger::GroupDealsCombatDamageToPlayer`]).
pub(super) fn damage_dealers(
    event: &GameEvent,
    batch: &[JournalEntry],
    state: &GameState,
    you: PlayerId,
    context: RuleContext,
    filter: &Filter,
) -> Vec<baylee_core::ids::DamageSourceRef> {
    let GameEvent::DamageDealt { target, .. } = event else {
        return Vec::new();
    };
    let mut dealers = Vec::new();
    for entry in batch {
        let GameEvent::DamageDealt {
            source: Some(source),
            target: recipient,
            amount: 1..,
            is_combat: true,
        } = entry.event
        else {
            continue;
        };
        if recipient != *target {
            continue;
        }
        if let Some(dealer) =
            super::matching::damage_source_at_event(state, Some(entry), batch, source)
            && crate::eval::matches_damage_source_with_context(filter, state, dealer, you, context)
        {
            let dealer = baylee_core::ids::DamageSourceRef {
                object: source,
                version: dealer.version,
            };
            if !dealers.contains(&dealer) {
                dealers.push(dealer);
            }
        }
    }
    dealers
}

/// Whether the damage of `event` is the first `dealt` was dealt this turn.
/// The caller has already taken the first entry of a combat damage event.
pub(super) fn first_damage_this_turn(
    event: &GameEvent,
    batch: &[JournalEntry],
    state: &GameState,
    dealt: baylee_core::ids::ObjectId,
) -> bool {
    let to = crate::event::DamageTarget::Object(dealt);
    let here = |entry: &JournalEntry| match entry.event {
        GameEvent::DamageDealt { target, amount, .. } if target == to => amount,
        _ => 0,
    };
    let version = state.object(dealt).map(|object| object.version);
    let this_turn: u32 = state
        .per_turn
        .damage_log
        .iter()
        .filter(|entry| entry.to == to && entry.to_version == version)
        .map(|entry| entry.amount)
        .sum();
    // What the log holds beyond this batch came before it; within the batch
    // the order of the entries says it.
    let in_batch: u32 = batch.iter().map(here).sum();
    let earlier = index_of_event(event, batch)
        .is_some_and(|at| batch[..at].iter().any(|entry| here(entry) > 0));
    this_turn <= in_batch && !earlier
}

/// Whether `event` is the first time this turn `who` gained life, or lost
/// some.
pub(super) fn first_life_change_this_turn(
    event: &GameEvent,
    batch: &[JournalEntry],
    state: &GameState,
    who: baylee_core::ids::PlayerId,
    loses: bool,
) -> bool {
    let here = |entry: &JournalEntry| match entry.event {
        GameEvent::LifeChanged {
            player, old, new, ..
        } if player == who && (new < old) == loses => new.abs_diff(old),
        _ => 0,
    };
    let seat = usize::from(who.get());
    let this_turn = if loses {
        state.per_turn.life_lost_amount[seat]
    } else {
        state.per_turn.life_gained_amount[seat]
    };
    // As in [`first_damage_this_turn`]: what came before this batch, and what
    // stands before the event within it.
    let in_batch = batch.iter().map(here).fold(0, u32::saturating_add);
    let earlier = index_of_event(event, batch)
        .is_some_and(|at| batch[..at].iter().any(|entry| here(entry) > 0));
    this_turn <= in_batch && !earlier
}

/// What `entry` dealt to `target` as combat damage by a source `filter`
/// matches, or `None` if that is not what it is.
fn matching_damage(
    entry: &JournalEntry,
    target: crate::event::DamageTarget,
    batch: &[JournalEntry],
    state: &GameState,
    you: PlayerId,
    context: RuleContext,
    filter: &Filter,
) -> Option<u32> {
    let GameEvent::DamageDealt {
        source: Some(source),
        target: recipient,
        amount: amount @ 1..,
        is_combat: true,
    } = entry.event
    else {
        return None;
    };
    (recipient == target
        && super::matching::damage_source_at_event(state, Some(entry), batch, source).is_some_and(
            |object| {
                crate::eval::matches_damage_source_with_context(filter, state, object, you, context)
            },
        ))
    .then_some(amount)
}

/// "The amount of damage those creatures dealt to that player": the damage of
/// every source `filter` matches in the damage event `event` belongs to
/// (CR 510.2, 603.2c).
pub(super) fn matching_damage_total(
    event: &GameEvent,
    batch: &[JournalEntry],
    state: &GameState,
    you: PlayerId,
    context: RuleContext,
    filter: &Filter,
) -> Option<u32> {
    let GameEvent::DamageDealt { target, .. } = event else {
        return None;
    };
    batch
        .iter()
        .filter_map(|entry| matching_damage(entry, *target, batch, state, you, context, filter))
        .reduce(u32::saturating_add)
}

/// Whether `event` is the first row of its damage event with its source and
/// amount: a combat damage step is one event (CR 510.2), and other damage is
/// one with the rows before it that only the same instruction writes.
pub(super) fn first_of_its_amount(event: &GameEvent, batch: &[JournalEntry]) -> bool {
    let GameEvent::DamageDealt {
        source,
        amount,
        is_combat,
        ..
    } = *event
    else {
        return false;
    };
    let Some(at) = index_of_event(event, batch) else {
        return false;
    };
    !batch[..at]
        .iter()
        .rev()
        .take_while(|entry| {
            is_combat
                || matches!(
                    entry.event,
                    GameEvent::DamageDealt {
                        is_combat: false,
                        ..
                    } | GameEvent::LifeChanged { .. }
                        | GameEvent::CounterChanged { .. }
                        | GameEvent::PlayerCountersChanged { .. }
                        | GameEvent::SpeedTriggered { .. }
                )
        })
        .any(|entry| {
            matches!(
                entry.event,
                GameEvent::DamageDealt { source: from, amount: dealt, is_combat: combat, .. }
                    if from == source && dealt == amount && combat == is_combat
            )
        })
}

pub(super) const fn zone_ref_matches(
    zone_ref: baylee_cards_dsl::ZoneRef,
    zone: crate::zone::Zone,
) -> bool {
    use crate::zone::Zone as Z;
    use baylee_cards_dsl::ZoneRef as R;
    match zone_ref {
        R::Battlefield => matches!(zone, Z::Battlefield),
        R::Stack => matches!(zone, Z::Stack),
        R::Library => matches!(zone, Z::Library),
        R::Hand => matches!(zone, Z::Hand),
        R::Graveyard => matches!(zone, Z::Graveyard),
        R::Exile => matches!(zone, Z::Exile),
        R::Command => matches!(zone, Z::Command),
        R::NotBattlefield => !matches!(zone, Z::Battlefield),
        R::BattlefieldOrCommand => matches!(zone, Z::Battlefield | Z::Command),
    }
}

/// CR 603.10a: zone-batch triggers that look back to the game state
/// immediately before the event (leaves-the-battlefield, leaves-a-graveyard,
/// or public-zone object put into a hand or library).
pub(super) const fn changes_zone_all_looks_back(
    origin: Option<baylee_cards_dsl::ZoneRef>,
    destination: Option<baylee_cards_dsl::ZoneRef>,
) -> bool {
    use baylee_cards_dsl::ZoneRef as R;
    (matches!(origin, Some(R::Battlefield)) && !matches!(destination, Some(R::Battlefield)))
        || matches!(origin, Some(R::Graveyard))
        || (matches!(destination, Some(R::Hand | R::Library))
            && matches!(
                origin,
                Some(R::Battlefield | R::Graveyard | R::Exile | R::Stack | R::Command)
            ))
}

pub(super) const fn breaks_zone_run(event: &GameEvent) -> bool {
    matches!(
        event,
        GameEvent::CardsDrawn { .. }
            | GameEvent::SpellCast { .. }
            | GameEvent::SpellCopied { .. }
            | GameEvent::AbilityActivated { .. }
            | GameEvent::AbilityTriggered { .. }
            | GameEvent::StepChanged { .. }
            | GameEvent::TurnStarted { .. }
            | GameEvent::DamageDealt { .. }
            | GameEvent::LifeChanged { .. }
            | GameEvent::LibrarySearched { .. }
            | GameEvent::OtherLibrarySearched { .. }
            | GameEvent::Shuffled { .. }
            | GameEvent::CoinFlipped { .. }
            | GameEvent::DiceRolled { .. }
            | GameEvent::DiceBatchRolled { .. }
            | GameEvent::ManaProduced { .. }
    )
}

/// The object as it is right after `event` moved it: its current incarnation,
/// stepped back past the later moves of the same batch.
pub(super) fn object_after_move<'a>(
    state: &'a GameState,
    batch: &[JournalEntry],
    event: &GameEvent,
    object: baylee_core::ids::ObjectId,
) -> Option<&'a crate::object::GameObject> {
    let current = state.object_or_departed(object)?;
    let entry = index_of_event(event, batch).and_then(|index| batch.get(index));
    Some(entry.map_or(current, |entry| {
        super::events::source_at_event(state, current, batch, entry, false)
    }))
}

/// Sequence number of the last card that moved in one go with the one at
/// `at`: the moves out of the same zone for the same cause that follow it with
/// nothing else happening in between. Cards milled, discarded or destroyed by
/// one instruction are one event with a journal row each, and an ability that
/// looks at the game right after the event (CR 603.10) sees all of them.
///
/// Two such instructions that follow each other directly read as one here, the
/// limit [`zone_batch_count`] has as well.
pub(super) fn last_seq_of_move(batch: &[JournalEntry], at: usize) -> u64 {
    let GameEvent::ZoneChanged { from, cause, .. } = batch[at].event else {
        return batch[at].seq;
    };
    batch[at..]
        .iter()
        .take_while(|entry| match entry.event {
            GameEvent::ZoneChanged {
                from: other,
                cause: why,
                ..
            } => other == from && why == cause,
            ref event => !breaks_zone_run(event),
        })
        .filter(|entry| matches!(entry.event, GameEvent::ZoneChanged { .. }))
        .last()
        .map_or(batch[at].seq, |entry| entry.seq)
}

/// Sequence number of the first card that moved in one go with the one at `at`,
/// the other end of [`last_seq_of_move`] with the same limit: a death that one
/// check of state-based actions causes right after another reads as one with it.
pub(super) fn first_seq_of_move(batch: &[JournalEntry], at: usize) -> u64 {
    let GameEvent::ZoneChanged { from, cause, .. } = batch[at].event else {
        return batch[at].seq;
    };
    batch[..=at]
        .iter()
        .rev()
        .take_while(|entry| match entry.event {
            GameEvent::ZoneChanged {
                from: other,
                cause: why,
                ..
            } => other == from && why == cause,
            ref event => !breaks_zone_run(event),
        })
        .filter(|entry| matches!(entry.event, GameEvent::ZoneChanged { .. }))
        .last()
        .map_or(batch[at].seq, |entry| entry.seq)
}

/// Count matching zone changes in the contiguous action run containing `event`
/// (`CR 603.2c`, `CR 603.10a`), returning that batch count only on the first
/// matching `ZoneChanged` entry of the run (and `0` on subsequent entries).
#[allow(clippy::too_many_arguments)]
pub(super) fn zone_batch_count(
    event: &GameEvent,
    batch: &[JournalEntry],
    state: &GameState,
    you: PlayerId,
    context: RuleContext,
    origin: Option<baylee_cards_dsl::ZoneRef>,
    destination: Option<baylee_cards_dsl::ZoneRef>,
    filter: &Filter,
    exclude_self: bool,
) -> u32 {
    if !matches!(event, GameEvent::ZoneChanged { .. }) {
        return 0;
    }
    let Some(idx) = index_of_event(event, batch) else {
        return 0;
    };
    let start = batch[..idx]
        .iter()
        .rposition(|e| breaks_zone_run(&e.event))
        .map_or(0, |pos| pos + 1);
    let end = batch[idx + 1..]
        .iter()
        .position(|e| breaks_zone_run(&e.event))
        .map_or(batch.len(), |pos| idx + 1 + pos);
    let run = &batch[start..end];
    let looks_back = changes_zone_all_looks_back(origin, destination);
    let entry_matches = |entry: &JournalEntry| -> bool {
        let GameEvent::ZoneChanged {
            object, from, to, ..
        } = entry.event
        else {
            return false;
        };
        if exclude_self && object == context.source {
            return false;
        }
        if origin.is_some_and(|want| !zone_ref_matches(want, from))
            || destination.is_some_and(|want| !zone_ref_matches(want, to))
        {
            return false;
        }
        if from == crate::zone::Zone::Battlefield && looks_back {
            return super::matching::departed_matches(
                filter,
                state,
                Some(entry),
                object,
                you,
                context,
            );
        }
        let Some(current) = state.object_or_departed(object) else {
            return false;
        };
        let moves_after = batch
            .iter()
            .filter(|e| {
                (if looks_back {
                    e.seq >= entry.seq
                } else {
                    e.seq > entry.seq
                }) && matches!(e.event, GameEvent::ZoneChanged { object: id, .. } if id == object)
            })
            .count();
        let snapshot = if moves_after == 0 {
            current
        } else {
            let version = current
                .version
                .wrapping_sub(u32::try_from(moves_after).expect("zone changes fit version"));
            state
                .source_object(baylee_core::ids::DamageSourceRef { object, version })
                .unwrap_or(current)
        };
        crate::eval::matches_with_context(filter, state, snapshot, you, context)
            // "One or more creatures enter" is caused by those that may.
            && !(destination == Some(baylee_cards_dsl::ZoneRef::Battlefield)
                && super::matching::entry_is_silent(state, &entry.event, Some(entry.seq)))
    };

    let mut first_idx = None;
    let mut count = 0_u32;
    for (offset, candidate) in run.iter().enumerate() {
        if entry_matches(candidate) {
            if first_idx.is_none() {
                first_idx = Some(start + offset);
            }
            count = count.saturating_add(1);
        }
    }
    if first_idx == Some(idx) { count } else { 0 }
}

/// Group matching `GameEvent::Discarded` entries in the contiguous action run
/// containing `event` (`CR 603.2c`, `CR 701.9a`), returning `(count, graveyard_found)`
/// ONLY on the first matching entry of that run (per player when `per_player` is
/// `true`, or across all qualifying `who` players when `per_player` is `false`).
#[allow(clippy::too_many_arguments, clippy::too_many_lines)]
pub(super) fn discard_batch_group(
    event: &GameEvent,
    batch: &[JournalEntry],
    state: &GameState,
    you: PlayerId,
    context: RuleContext,
    who: baylee_cards_dsl::PlayerRel,
    filter: &Filter,
    first_this_turn: bool,
    per_player: bool,
) -> Option<(
    u32,
    smallvec::SmallVec<[baylee_core::ids::DamageSourceRef; 4]>,
)> {
    let GameEvent::Discarded {
        player: event_player,
        ..
    } = *event
    else {
        return None;
    };
    let players = crate::eval::players_for_source(who, state, you, Some(context.source))?;
    if !players.contains(&event_player) {
        return None;
    }
    let idx = index_of_event(event, batch)?;
    let start = batch[..idx]
        .iter()
        .rposition(|e| breaks_zone_run(&e.event))
        .map_or(0, |pos| pos + 1);
    let end = batch[idx + 1..]
        .iter()
        .position(|e| breaks_zone_run(&e.event))
        .map_or(batch.len(), |pos| idx + 1 + pos);
    let run = &batch[start..end];

    let card_matches = |object: baylee_core::ids::ObjectId, version: u32, known: bool| -> bool {
        matches!(filter, Filter::Any)
            || (known
                && state
                    .source_object(baylee_core::ids::DamageSourceRef { object, version })
                    .is_some_and(|card| {
                        crate::eval::matches_with_context(filter, state, card, you, context)
                    }))
    };

    let mut first_idx = None;
    let mut count = 0_u32;
    let mut found = smallvec::SmallVec::<[baylee_core::ids::DamageSourceRef; 4]>::new();
    for (offset, candidate) in run.iter().enumerate() {
        let GameEvent::Discarded {
            object,
            version,
            player,
            known,
            ..
        } = candidate.event
        else {
            continue;
        };
        let player_ok = if per_player {
            player == event_player
        } else {
            players.contains(&player)
        };
        if !player_ok || !card_matches(object, version, known) {
            continue;
        }
        if first_idx.is_none() {
            first_idx = Some(start + offset);
        }
        count = count.saturating_add(1);
        if let Some(next_version) = version.checked_add(1) {
            let gy_ref = baylee_core::ids::DamageSourceRef {
                object,
                version: next_version,
            };
            if state
                .per_turn
                .discarded_to_graveyard
                .contains(&(gy_ref, player))
                && !found.contains(&gy_ref)
            {
                found.push(gy_ref);
            }
        }
    }
    if first_idx != Some(idx) || count == 0 {
        return None;
    }
    if first_this_turn {
        let tail_discards = batch[start..]
            .iter()
            .filter(|e| matches!(e.event, GameEvent::Discarded { .. }))
            .count();
        let prior_len = state
            .per_turn
            .discard_history
            .items
            .len()
            .saturating_sub(tail_discards);
        let prior = &state.per_turn.discard_history.items[..prior_len];
        let had_earlier = prior.iter().any(|rec| {
            let player_ok = if per_player {
                rec.player == event_player
            } else {
                players.contains(&rec.player)
            };
            player_ok
                && (matches!(filter, Filter::Any)
                    || (rec.known
                        && crate::eval::matches_with_context(
                            filter,
                            state,
                            &rec.snapshot,
                            you,
                            context,
                        )))
        });
        if had_earlier {
            return None;
        }
    }
    Some((count, found))
}

/// Count creatures declared attacking `attacked` in `batch` (`CR 508.3b`),
/// returning the count only on the first `BecameAttacker` targeting `attacked`.
pub(super) fn player_attacked_count(
    event: &GameEvent,
    batch: &[JournalEntry],
    attacked: PlayerId,
) -> u32 {
    let GameEvent::BecameAttacker {
        defending: baylee_core::ids::Defender::Player(target),
        ..
    } = *event
    else {
        return 0;
    };
    if target != attacked {
        return 0;
    }
    let Some(idx) = index_of_event(event, batch) else {
        return 0;
    };
    let mut first_idx = None;
    let mut count = 0_u32;
    for (i, entry) in batch.iter().enumerate() {
        if matches!(
            entry.event,
            GameEvent::BecameAttacker {
                defending: baylee_core::ids::Defender::Player(p),
                ..
            } if p == attacked
        ) {
            if first_idx.is_none() {
                first_idx = Some(i);
            }
            count = count.saturating_add(1);
        }
    }
    if first_idx == Some(idx) { count } else { 0 }
}

/// Whether `defending` satisfies [`baylee_cards_dsl::AttackedTargetKind`] relative
/// to the trigger's controller `you` and `source` (`CR 508.3`).
pub(super) fn defender_matches(
    kind: baylee_cards_dsl::AttackedTargetKind,
    defending: baylee_core::ids::Defender,
    state: &GameState,
    you: PlayerId,
    source: baylee_core::ids::ObjectId,
) -> bool {
    use baylee_cards_dsl::AttackedTargetKind as K;
    use baylee_core::ids::Defender as D;
    match kind {
        K::Any => true,
        K::Player => matches!(defending, D::Player(_)),
        K::Opponent => matches!(defending, D::Player(p) if state.is_opponent(p, you)),
        K::You => matches!(defending, D::Player(p) if p == you),
        K::Planeswalker => matches!(defending, D::Planeswalker(_)),
        K::Battle => matches!(defending, D::Battle(_)),
        K::YouOrYourPlaneswalker => match defending {
            D::Player(p) => p == you,
            D::Planeswalker(id) => state.last_known_controller(id) == Some(you),
            D::Battle(_) => false,
        },
        K::OpponentOrTheirPlaneswalker => match defending {
            D::Player(p) => state.is_opponent(p, you),
            D::Planeswalker(id) => state
                .last_known_controller(id)
                .is_some_and(|c| state.is_opponent(c, you)),
            D::Battle(_) => false,
        },
        K::EnchantedPlayer => match defending {
            D::Player(p) => crate::eval::enchanted_player(state, source) == Some(p),
            D::Planeswalker(_) | D::Battle(_) => false,
        },
    }
}

/// Returns all matching attackers declared attacking the same defender as
/// `event` in `batch` (`CR 508.3`), returning `Some` ONLY on the first
/// matching `BecameAttacker` toward that defender when `attacked` and optional
/// `exact_count` (total attackers declared at that defender) hold.
#[allow(clippy::too_many_arguments)]
pub(super) fn attackers_at_target(
    event: &GameEvent,
    batch: &[JournalEntry],
    state: &GameState,
    you: PlayerId,
    context: RuleContext,
    attackers: &Filter,
    attacked: baylee_cards_dsl::AttackedTargetKind,
    exact_count: Option<u8>,
) -> Option<Vec<baylee_core::ids::DamageSourceRef>> {
    let GameEvent::BecameAttacker { defending, .. } = *event else {
        return None;
    };
    if !defender_matches(attacked, defending, state, you, context.source) {
        return None;
    }
    let idx = index_of_event(event, batch)?;
    let mut total_at_defender = 0_usize;
    let mut first_matching_idx = None;
    let mut matched = Vec::new();
    for (i, entry) in batch.iter().enumerate() {
        let GameEvent::BecameAttacker {
            object,
            defending: entry_def,
        } = entry.event
        else {
            continue;
        };
        if entry_def != defending {
            continue;
        }
        total_at_defender += 1;
        if let Some(obj) = state.object(object)
            && crate::eval::matches_with_context(attackers, state, obj, you, context)
        {
            if first_matching_idx.is_none() {
                first_matching_idx = Some(i);
            }
            matched.push(baylee_core::ids::DamageSourceRef {
                object,
                version: obj.version,
            });
        }
    }
    if first_matching_idx != Some(idx) || matched.is_empty() {
        return None;
    }
    if let Some(exact) = exact_count
        && total_at_defender != usize::from(exact)
    {
        return None;
    }
    Some(matched)
}

/// Fires once per attacking player on the first `BecameAttacker` declared by a
/// qualifying `attacker` targeting a defender satisfying `attacked`
/// (*Cunning Rhetoric*, *Ever-Watching Threshold*; `CR 508.1m`, `CR 508.3c`).
#[allow(clippy::too_many_arguments)]
pub(super) fn attackers_declared_against(
    event: &GameEvent,
    batch: &[JournalEntry],
    state: &GameState,
    you: PlayerId,
    source: baylee_core::ids::ObjectId,
    attacker_rel: baylee_cards_dsl::PlayerRel,
    attacked: baylee_cards_dsl::AttackedTargetKind,
) -> Option<PlayerId> {
    let GameEvent::BecameAttacker { defending, object } = *event else {
        return None;
    };
    if !defender_matches(attacked, defending, state, you, source) {
        return None;
    }
    let idx = index_of_event(event, batch)?;
    let attackers = crate::eval::players_for_source(attacker_rel, state, you, Some(source))?;
    // Both opponents can independently attack the same player in the
    // same declaration (CR 805.10b). Bind each trigger to that opponent.
    let declaring = state.object_or_departed(object).map(|o| o.controller);
    let mut first_idx = None;
    let mut attacking_player = None;
    for (i, entry) in batch.iter().enumerate() {
        let GameEvent::BecameAttacker {
            object,
            defending: entry_def,
        } = entry.event
        else {
            continue;
        };
        if !defender_matches(attacked, entry_def, state, you, source) {
            continue;
        }
        let owner = state
            .object_or_departed(object)
            .map_or(state.turn.active, |o| o.controller);
        if attackers.contains(&owner) && (!state.two_headed_giant() || declaring == Some(owner)) {
            first_idx = Some(i);
            attacking_player = Some(owner);
            break;
        }
    }
    (first_idx == Some(idx)).then_some(attacking_player?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::event::Cause;
    use baylee_core::ids::ObjectId;

    #[test]
    fn indexed_event_lookup_matches_identity_scan_for_batches_and_subslices() {
        let entries: Vec<_> = (0..4096_u32)
            .map(|index| JournalEntry {
                seq: u64::from(index) + 1,
                // Many equal values ensure equality cannot substitute for identity.
                event: GameEvent::ObjectTapped {
                    object: ObjectId::new(index % 7, 0),
                    cause: Cause::Effect,
                },
                tap_observation: None,
                departure: None,
                damage_source_version: None,
                excess_damage: 0,
                same_damage: false,
                aside: false,
            })
            .collect();
        for slice in [
            &entries[..],
            &entries[317..],
            &entries[1024..2048],
            &entries[..0],
        ] {
            for entry in &entries {
                let reference = slice.iter().position(|candidate| {
                    std::ptr::eq(&raw const candidate.event, &raw const entry.event)
                });
                assert_eq!(index_of_event(&entry.event, slice), reference);
            }
            let external = entries[0].event.clone();
            assert_eq!(index_of_event(&external, slice), None);
        }
    }
}

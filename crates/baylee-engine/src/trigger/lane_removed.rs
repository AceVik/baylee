//! Triggers about counters that are removed from a permanent, about life
//! players lose at one time, and about excess damage.

use crate::event::{DamageTarget, GameEvent, JournalEntry};
use crate::state::GameState;
use crate::text_changes::RuleContext;
use baylee_cards_dsl::{CounterKind, PlayerRel, Trigger};
use baylee_core::ids::{DamageSourceRef, ObjectId, PlayerId};

/// How many counters the trigger is about were removed at the time of
/// `event`, or nothing where it is about none or an earlier row of that time
/// has told it.
pub(super) fn counters(
    trigger: &Trigger,
    event: &GameEvent,
    batch: &[JournalEntry],
    state: &GameState,
    you: PlayerId,
    context: RuleContext,
) -> Option<u32> {
    let Trigger::CountersRemoved { kind, filter, .. } = trigger else {
        return None;
    };
    let (object, version, here) = removed(event, *kind)?;
    let is_it = state
        .source_object(DamageSourceRef { object, version })
        .is_some_and(|o| crate::eval::matches_with_context(filter, state, o, you, context));
    if !is_it {
        return None;
    }
    let at = super::event_groups::index_of_event(event, batch)?;
    let Some((damage, combat)) = damage_of(batch, at, *kind, object) else {
        return Some(here);
    };
    let mut sum = 0_u32;
    for row in super::lane_triggers::dealt_together(batch, damage, combat) {
        let Some((index, n)) = result_of(batch, row, *kind, object, version) else {
            continue;
        };
        if index < at {
            return None;
        }
        sum = sum.saturating_add(n);
    }
    Some(sum)
}

/// The permanent, its version and how many counters of `kind` came off it.
fn removed(event: &GameEvent, kind: CounterKind) -> Option<(ObjectId, u32, u32)> {
    match *event {
        GameEvent::CounterChanged {
            object,
            version,
            kind: changed,
            old,
            new,
            ..
        } if changed == kind && new < old => Some((object, version, u32::from(old - new))),
        _ => None,
    }
}

/// The damage whose result the counters removed at `at` are: its row follows
/// theirs, with nothing but counters of another kind between (a permanent
/// that is a planeswalker and a battle).
fn damage_of(
    batch: &[JournalEntry],
    at: usize,
    kind: CounterKind,
    object: ObjectId,
) -> Option<(usize, bool)> {
    let row = (at + 1..batch.len()).find(|&index| {
        !matches!(batch[index].event, GameEvent::CounterChanged { kind: other, .. } if other != kind)
    })?;
    match batch[row].event {
        GameEvent::DamageDealt {
            target: DamageTarget::Object(dealt),
            is_combat,
            ..
        } if dealt == object => Some((row, is_combat)),
        _ => None,
    }
}

/// The counters of `kind` the damage at `row` took off this permanent.
fn result_of(
    batch: &[JournalEntry],
    row: usize,
    kind: CounterKind,
    object: ObjectId,
    version: u32,
) -> Option<(usize, u32)> {
    if !matches!(
        batch[row].event,
        GameEvent::DamageDealt { target: DamageTarget::Object(dealt), .. } if dealt == object
    ) {
        return None;
    }
    batch[..row]
        .iter()
        .enumerate()
        .rev()
        .take_while(|(_, entry)| matches!(entry.event, GameEvent::CounterChanged { .. }))
        .find_map(|(index, entry)| {
            removed(&entry.event, kind)
                .filter(|&(it, its, _)| (it, its) == (object, version))
                .map(|(_, _, n)| (index, n))
        })
}

/// How much life the players `who` names lost at the time of `event`, of
/// them only those who lost `exactly` as much, or nothing where there are
/// none or an earlier row of that time has told of one.
pub(super) fn life(
    who: PlayerRel,
    exactly: Option<u8>,
    event: &GameEvent,
    batch: &[JournalEntry],
    state: &GameState,
    you: PlayerId,
    context: RuleContext,
) -> Option<u32> {
    lost(event)?;
    let at = super::event_groups::index_of_event(event, batch)?;
    let rows = lost_together(batch, at);
    let mut losses: smallvec::SmallVec<[(PlayerId, u32, usize); 4]> = smallvec::SmallVec::new();
    for index in rows {
        let Some((player, amount)) = lost(&batch[index].event) else {
            continue;
        };
        match losses.iter_mut().find(|(loser, ..)| *loser == player) {
            Some((_, sum, _)) => *sum = sum.saturating_add(amount),
            None => losses.push((player, amount, index)),
        }
    }
    losses.retain(|&mut (player, sum, _)| {
        exactly.is_none_or(|exactly| sum == u32::from(exactly))
            && super::lane_triggers::names(who, player, state, you, context)
    });
    let first = losses.iter().map(|(.., index)| *index).min()?;
    (first == at).then(|| {
        losses
            .iter()
            .fold(0, |all: u32, (_, sum, _)| all.saturating_add(*sum))
    })
}

fn lost(event: &GameEvent) -> Option<(PlayerId, u32)> {
    match *event {
        GameEvent::LifeChanged {
            player, old, new, ..
        } if new < old => Some((player, old.abs_diff(new))),
        _ => None,
    }
}

/// The rows of the life lost at the same time as at `at`. Damage writes its
/// own row right after the life it takes; other losses belong together as
/// long as no instruction has begun between them.
fn lost_together(batch: &[JournalEntry], at: usize) -> Vec<usize> {
    let by_damage = |index: usize| {
        let (player, _) = lost(&batch.get(index)?.event)?;
        match batch.get(index + 1)?.event {
            GameEvent::DamageDealt {
                target: DamageTarget::Player(dealt),
                is_combat,
                ..
            } if dealt == player => Some(is_combat),
            _ => None,
        }
    };
    if let Some(combat) = by_damage(at) {
        return super::lane_triggers::dealt_together(batch, at + 1, combat)
            .into_iter()
            .filter_map(|row| row.checked_sub(1))
            .filter(|&index| by_damage(index).is_some())
            .collect();
    }
    let changes = |index: &usize| matches!(batch[*index].event, GameEvent::LifeChanged { .. });
    let begins = |index: &usize| changes(index) && !batch[*index].same_damage;
    let start = (0..=at).rev().find(begins).unwrap_or(0);
    let end = (at + 1..batch.len()).find(begins).unwrap_or(batch.len());
    (start..end)
        .filter(|&index| lost(&batch[index].event).is_some() && by_damage(index).is_none())
        .collect()
}

/// The excess damage (CR 120.10) of the row `event`, which stands with the
/// first damage its permanent is dealt at that time; with `together` that of
/// all such permanents, told of by the first.
pub(super) fn excess(
    trigger: &Trigger,
    event: &GameEvent,
    batch: &[JournalEntry],
    state: &GameState,
    you: PlayerId,
    context: RuleContext,
) -> Option<u32> {
    let Trigger::ExcessDamage {
        to,
        combat,
        together,
    } = trigger
    else {
        return None;
    };
    let of = |index: usize| match batch[index].event {
        GameEvent::DamageDealt {
            target: DamageTarget::Object(object),
            is_combat,
            ..
        } if batch[index].excess_damage > 0
            && combat.is_none_or(|wanted| wanted == is_combat)
            && super::lane_triggers::damaged_matches(
                to,
                state,
                &batch[index + 1..],
                object,
                you,
                context,
            ) =>
        {
            Some((batch[index].excess_damage, is_combat))
        }
        _ => None,
    };
    let at = super::event_groups::index_of_event(event, batch)?;
    let (here, is_combat) = of(at)?;
    if !together {
        return Some(here);
    }
    let mut sum = 0_u32;
    for index in super::lane_triggers::dealt_together(batch, at, is_combat) {
        let Some((more, _)) = of(index) else {
            continue;
        };
        if index < at {
            return None;
        }
        sum = sum.saturating_add(more);
    }
    Some(sum)
}

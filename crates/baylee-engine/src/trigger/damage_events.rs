//! Which journal entries are one event of damage.
//!
//! A step's combat damage is its batch (CR 510.2, [`super::watches`]). Any
//! other damage is a chain: the entries dealt together with the first carry
//! [`JournalEntry::same_damage`]. Whoever is dealt damage by several sources
//! at once is dealt damage once, and a source that damages several at once
//! deals damage once (CR 603.2c).

use super::{event_groups, watches};
use crate::event::{DamageTarget, GameEvent, JournalEntry};
use baylee_core::ids::{ObjectId, PlayerId};
use core::ops::Range;

/// Whether a noncombat event begins with this entry.
const fn starts(entry: &JournalEntry) -> bool {
    matches!(entry.event, GameEvent::DamageDealt { .. }) && !entry.same_damage
}

/// Where the noncombat event the entry at `at` is part of begins.
fn start(batch: &[JournalEntry], at: usize) -> usize {
    batch[..=at].iter().rposition(starts).unwrap_or(0)
}

/// The entries of the noncombat event the entry at `at` is part of.
fn chain(batch: &[JournalEntry], at: usize) -> &[JournalEntry] {
    &batch[chain_span(batch, at)]
}

fn chain_span(batch: &[JournalEntry], at: usize) -> Range<usize> {
    let from = start(batch, at);
    let to = batch[at + 1..]
        .iter()
        .position(starts)
        .map_or(batch.len(), |n| at + 1 + n);
    from..to
}

const fn is_combat(event: &GameEvent) -> bool {
    matches!(
        event,
        GameEvent::DamageDealt {
            is_combat: true,
            ..
        }
    )
}

fn total(chain: &[JournalEntry], of: impl Fn(Option<ObjectId>, DamageTarget) -> bool) -> u32 {
    chain
        .iter()
        .filter_map(|entry| match entry.event {
            GameEvent::DamageDealt {
                source,
                target,
                amount,
                ..
            } if of(source, target) => Some(amount),
            _ => None,
        })
        .fold(0, u32::saturating_add)
}

/// Nothing `of` describes was dealt earlier in the event.
fn first(
    event: &GameEvent,
    batch: &[JournalEntry],
    of: impl Fn(Option<ObjectId>, DamageTarget) -> bool,
) -> bool {
    let Some(at) = event_groups::index_of_event(event, batch) else {
        // A watcher asked about an event on its own.
        return true;
    };
    if !batch[at].same_damage {
        return true;
    }
    let chain = chain(batch, at);
    let before = event_groups::index_of_event(event, chain).unwrap_or(0);
    total(&chain[..before], of) == 0
}

/// Whether `event` is the first of its event of damage to reach `dealt`.
pub(super) fn first_to(event: &GameEvent, batch: &[JournalEntry], dealt: DamageTarget) -> bool {
    if is_combat(event) {
        return watches::first_combat_damage_to(event, batch, dealt);
    }
    first(event, batch, |_, target| target == dealt)
}

/// Whether `event` is the first of its event of damage that `source` dealt.
pub(super) fn first_by(event: &GameEvent, batch: &[JournalEntry], source: ObjectId) -> bool {
    if is_combat(event) {
        return watches::first_combat_damage_by(event, batch, source);
    }
    first(event, batch, |from, _| from == Some(source))
}

/// Whether `event` is the first of its event of damage in which its source
/// dealt this very amount, however many were dealt it.
pub(super) fn first_of_its_amount(event: &GameEvent, batch: &[JournalEntry]) -> bool {
    let GameEvent::DamageDealt { source, amount, .. } = *event else {
        return false;
    };
    let Some(at) = event_groups::index_of_event(event, batch) else {
        // A watcher asked about an event on its own.
        return true;
    };
    let combat = is_combat(event);
    let from = if combat { 0 } else { start(batch, at) };
    !batch[from..at].iter().any(|entry| {
        matches!(
            entry.event,
            GameEvent::DamageDealt { source: from, amount: dealt, is_combat, .. }
                if from == source && dealt == amount && is_combat == combat
        )
    })
}

/// All the damage the event `event` is part of dealt to `dealt`.
pub(super) fn amount_to(
    event: &GameEvent,
    batch: &[JournalEntry],
    dealt: DamageTarget,
) -> Option<u32> {
    if is_combat(event) {
        return Some(watches::combat_damage_in_batch(batch, dealt));
    }
    let at = event_groups::index_of_event(event, batch)?;
    Some(total(chain(batch, at), |_, target| target == dealt))
}

/// All the damage `source` dealt in the event `event` is part of.
pub(super) fn amount_by(
    event: &GameEvent,
    batch: &[JournalEntry],
    source: ObjectId,
) -> Option<u32> {
    if is_combat(event) {
        return Some(watches::combat_damage_by_in_batch(batch, source));
    }
    let at = event_groups::index_of_event(event, batch)?;
    Some(total(chain(batch, at), |from, _| from == Some(source)))
}

/// The life lost in the event `event`, a loss of life, is part of, and whether
/// `event` is the first loss of it. Damage dealt to a player by several sources
/// at once is one loss of its total (the rulings of Ob Nixilis, Captive Kingpin:
/// "looks at all combat damage dealt to an opponent in total"); two sources of
/// life gained stay two gains (CR 119.9, 702.15e). A loss without damage is an
/// event of its own.
pub(super) fn life_lost(event: &GameEvent, batch: &[JournalEntry]) -> (u32, bool) {
    let GameEvent::LifeChanged {
        player, old, new, ..
    } = *event
    else {
        return (0, false);
    };
    let alone = (old.abs_diff(new), true);
    let Some(at) = event_groups::index_of_event(event, batch) else {
        return alone;
    };
    // The entry of a loss stands before the one of its damage, with at most a
    // speed that went up for it in between.
    let damage = batch[at + 1..]
        .iter()
        .position(|entry| !is_speed(&entry.event))
        .map(|n| at + 1 + n)
        .filter(|&row| reaches(&batch[row].event, player));
    let Some(damage) = damage else {
        return alone;
    };
    let combat = is_combat(&batch[damage].event);
    let span = if combat {
        0..batch.len()
    } else {
        chain_span(batch, damage)
    };
    let mut lost = 0_u32;
    let mut first = None;
    let together = |row: &usize| {
        let event = &batch[*row].event;
        reaches(event, player) && is_combat(event) == combat
    };
    for row in span.filter(together) {
        let before = batch[..row]
            .iter()
            .rposition(|entry| !is_speed(&entry.event));
        if let Some(loss) = before
            && let GameEvent::LifeChanged {
                player: from,
                old,
                new,
                ..
            } = batch[loss].event
            && from == player
            && new < old
        {
            lost = lost.saturating_add(old.abs_diff(new));
            first.get_or_insert(loss);
        }
    }
    (lost, first == Some(at))
}

const fn is_speed(event: &GameEvent) -> bool {
    matches!(event, GameEvent::SpeedTriggered { .. })
}

/// Whether `event` is damage dealt to `player`.
fn reaches(event: &GameEvent, player: PlayerId) -> bool {
    matches!(event, GameEvent::DamageDealt { target, .. } if *target == DamageTarget::Player(player))
}

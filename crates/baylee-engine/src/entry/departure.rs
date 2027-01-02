//! Recompute unpaid entry choices when a player leaves the game.
#[allow(clippy::wildcard_imports)]
use super::*;

pub(crate) fn refresh_after_departure(state: &mut GameState) {
    let question = state.entries.question.take();
    let asking = state.entries.pending.front().map(|entry| entry.object);
    let mut pending = std::mem::take(&mut state.entries.pending);
    pending.retain(|entry| {
        !state.has_left(entry.controller)
            && state
                .object(entry.object)
                .is_some_and(|o| o.version == entry.version)
    });
    // No payment has happened while one of these questions is open. Rebuild
    // the exact payment rather than reducing its cardinality to the survivors.
    // Earlier, completed modifiers and replacement applications stay applied.
    if let Some(entry) = pending.front_mut()
        && Some(entry.object) == asking
    {
        match question {
            Some(Question::Copy { .. }) => entry.copy = CopyStatus::Pending,
            Some(
                Question::TapLife(_)
                | Question::TapCounters { .. }
                | Question::TapReveal { .. }
                | Question::Number
                | Question::Shape { .. }
                | Question::AcceptSacrifice { .. }
                | Question::Sacrifice { .. }
                | Question::SacrificeCount { .. }
                | Question::Discard
                | Question::DiscardDestination { .. },
            ) => entry.next = entry.next.saturating_sub(1),
            _ => {}
        }
    }
    let mut ready = std::mem::take(&mut state.entries.ready);
    ready.retain(|entry| {
        !state.has_left(entry.controller)
            && state
                .object(entry.object)
                .is_some_and(|object| object.version == entry.version)
    });
    // A chosen protector can leave or become ineligible while a co-arrival
    // waits. Revalidate the designation before publishing that Battle.
    let mut still_ready = VecDeque::new();
    while let Some(entry) = ready.pop_front() {
        if entry.battle_protector.is_some() || super::battles::needs_entry(state, entry.object) {
            pending.push_back(entry);
        } else {
            still_ready.push_back(entry);
        }
    }
    ready = still_ready;
    state.entries.pending_objects = pending
        .iter()
        .chain(&ready)
        .map(|entry| entry.object)
        .collect();
    state.entries.ready = ready;
    state.entries.pending = pending;
    let mut leaving = std::mem::take(&mut state.entries.leaving);
    leaving.retain(|(player, _)| !state.has_left(*player));
    state.entries.leaving = leaving;
    state.entries.order_prepared = false;
    state.entries.chosen_entry = None;
    state.entries.forget_aura_place(state.rules_revision);
    // Appended sacrifices already belong to the replaced event, even if the
    // Equilibrium itself just left. `after_entry` skips departed payers.
}

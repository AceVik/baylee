//! Simultaneous destruction choices share APNAP order across replacement kinds.
use crate::{choice::Pending, state::GameState};

/// Both queues only prune stale entries while offering their head. Comparing
/// those offers consumes neither event; every answer re-evaluates both queues.
pub(crate) fn destruction_choice(state: &mut GameState) -> Option<Pending> {
    let candidates = [
        super::damage_clearing_choice(state),
        super::shield_choice(state),
        super::regeneration_choice(state),
    ];
    candidates.into_iter().flatten().min_by_key(|pending| {
        state.apnap_distance(pending.asked().expect("destruction choice has a player"))
    })
}

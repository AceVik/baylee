//! Release retries abandoned by the core without disturbing uncertain sends.
use super::worker::Retries;
use baylee_client_core::social::Social;

pub(super) fn retain_pending(retries: &Retries, machine: &Social) {
    let Ok(mut retries) = retries.lock() else {
        return;
    };
    // Membership loss can end a send locally, without a worker refusal. Prune
    // before new personal sends so these entries cannot exhaust the 64 slots.
    retries.retain(|id, _| machine.has_pending_message(id));
}

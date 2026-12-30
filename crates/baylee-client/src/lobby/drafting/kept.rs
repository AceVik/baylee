//! What this device remembers of the draft it sits in, so that a client that
//! was closed and opened again goes on where it was: how much of the pool its
//! player has seen, and the deck as far as it was built.
use crate::settings::store;
use baylee_core::ids::CardIndex;

const SEEN: &str = "draft-seen.json";
const DECK: &str = "draft-deck.json";

pub(super) fn known() -> Option<(String, usize)> {
    crate::settings::document(SEEN).ok().flatten()
}

pub(super) fn keep(id: &str, seen: usize) {
    let Ok(previous) = crate::settings::document::<(String, usize)>(SEEN) else {
        return;
    };
    if previous.is_some_and(|(kept, n)| kept == id && n == seen) {
        return;
    }
    if let Ok(text) = serde_json::to_string(&(id, seen)) {
        store::write_named(SEEN, &text);
    }
}

/// The deck that was being built in the draft `id`, card by card.
pub(super) fn deck(id: &str) -> Option<Vec<CardIndex>> {
    let (kept, main): (String, Vec<CardIndex>) = crate::settings::document(DECK).ok().flatten()?;
    (kept == id).then_some(main)
}

pub(super) fn keep_deck(id: &str, main: &[CardIndex]) {
    if crate::settings::document::<(String, Vec<CardIndex>)>(DECK).is_ok()
        && let Ok(text) = serde_json::to_string(&(id, main))
    {
        store::write_named(DECK, &text);
    }
}

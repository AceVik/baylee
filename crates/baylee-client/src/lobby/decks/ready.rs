//! Says once that a deck plays now: its missing cards came with an update.

#[allow(clippy::wildcard_imports)] // the deck library's own vocabulary
use super::*;
use baylee_client_core::lobby::shelf;

/// How many decks one line names.
const NAMED: usize = 3;

/// Keeps which listed decks wait for a card, and says it when one no longer
/// does although nobody changed it. An update needs a new start, so what waited
/// is remembered with the settings.
pub(in crate::lobby) fn say_what_plays_now(
    state: Option<ResMut<LobbyState>>,
    settings: Option<ResMut<crate::settings::ClientSettings>>,
) {
    let (Some(mut state), Some(mut settings)) = (state, settings) else {
        return;
    };
    if !state.is_changed() || state.lobby.decks().is_empty() {
        return;
    }
    let kept = &settings.bypass_change_detection().waiting_decks;
    if !shelf::waiting_differs(kept, state.lobby.decks()) {
        return;
    }
    let names = shelf::came_to_play(&mut settings.waiting_decks, state.lobby.decks());
    settings.save();
    if names.is_empty() {
        return;
    }
    let lang = state.lobby.lang();
    let mut said = names[..names.len().min(NAMED)].join(", ");
    if names.len() > NAMED {
        said.push_str(", \u{2026}");
    }
    state
        .lobby
        .note_said(Phrase::DeckReadyNow.fill(lang, &[&said]));
}

//! Which decks the search and the filters leave, in the order they are
//! shown.

#[allow(clippy::wildcard_imports)] // the deck library's own vocabulary
use super::*;

/// Computes the ordered & filtered indices for `Meine Decks`.
pub(in crate::lobby) fn filtered_mine_indices(
    state: &LobbyState,
    prefs: &baylee_client_core::prefs::Preferences,
) -> Vec<usize> {
    let lobby = &state.lobby;
    let ui = &state.decks;
    let format = ui
        .format
        .and_then(|i| DECK_FORMATS.get(usize::from(i)))
        .map(|(f, ..)| *f);
    let query = shelf::fold(lobby.field(Field::DeckSearch).trim());
    shelf::order(lobby.decks(), "", ui.sort, lobby.staged_delete())
        .into_iter()
        .filter(|&index| {
            let deck = &lobby.decks()[index];
            if ui
                .filing
                .selected
                .as_ref()
                .is_some_and(|group| !group.accepts(deck, prefs))
            {
                return false;
            }
            if !shelf::matches(deck, &query, lobby.lang())
                && !prefs
                    .deck_labels
                    .get(&deck.id)
                    .is_some_and(|labels| labels.matches(&query))
            {
                return false;
            }
            if !deck_picker::matches_colors(&deck.identity, ui.colors) {
                return false;
            }
            if let Some(f) = format {
                let matches_primary = deck.format.eq_ignore_ascii_case(f);
                let matches_variant = prefs
                    .variants_for_deck(&deck.id)
                    .iter()
                    .any(|v| v.format.eq_ignore_ascii_case(f));
                if !matches_primary && !matches_variant {
                    return false;
                }
            }
            if ui.favourites_only && !prefs.favourite(&deck.id) {
                return false;
            }
            if ui.playable_only && (deck.unplayable > 0 || !deck.blocked.is_empty()) {
                return false;
            }
            true
        })
        .collect()
}

/// Computes the filtered indices for `Vorlagen` (`Haus-Decks`).
pub(in crate::lobby) fn filtered_house_indices(state: &LobbyState) -> Vec<usize> {
    let lobby = &state.lobby;
    let ui = &state.decks;
    let query = shelf::fold(lobby.field(Field::DeckSearch).trim());
    let format = ui
        .format
        .and_then(|i| DECK_FORMATS.get(usize::from(i)))
        .map(|(f, ..)| *f);
    lobby
        .library()
        .house
        .iter()
        .enumerate()
        .filter(|(_, deck)| {
            if !query.is_empty()
                && !shelf::fold(&deck.name).contains(&query)
                && !deck
                    .commanders
                    .iter()
                    .any(|c| shelf::fold(c).contains(&query))
            {
                return false;
            }
            if format.is_some_and(|f| !deck.format.eq_ignore_ascii_case(f)) {
                return false;
            }
            if !deck_picker::matches_colors(&deck.identity, ui.colors) {
                return false;
            }
            if ui.playable_only && (deck.unplayable > 0 || !deck.blocked.is_empty()) {
                return false;
            }
            true
        })
        .map(|(i, _)| i)
        .collect()
}

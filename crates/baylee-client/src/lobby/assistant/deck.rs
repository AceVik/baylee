//! The assistant in the deck builder's import dialog (`docs/client.md`
//! §"The assistant"): a paste that no format read whole goes to Central as
//! it is, and the rows the model read land in the dialog as a read of their
//! own, which the player checks and takes or leaves like any other. A deck
//! is never fetched from a site: only pasted text is read (`docs/legal.md`,
//! 2 December 2026).

use super::super::{LobbyState, Screen};
use baylee_client_core::assistant::{self as core, DeckPlan, Task};
use baylee_client_core::deckbuilder::transfer::Transfer;
use baylee_client_core::i18n::Phrase;

/// The import's side of the assistant.
#[derive(Default)]
pub(crate) struct Surface {
    /// The paste the running job reads: its answer lands only while the
    /// dialog still holds it.
    asked: Option<String>,
    /// The paste the last ask was for: the sentence it left goes once the
    /// dialog holds another.
    last: Option<String>,
}

/// The import dialog's paste, while the dialog is open.
fn pasted(state: &LobbyState) -> Option<&str> {
    match state.lobby.builder().transfer()? {
        Transfer::Import(importing) => Some(importing.pasted()),
        Transfer::Export(_) => None,
    }
}

/// Whether the dialog shows the assistant: no format read this paste whole.
/// Its button is live where Central reads decks, and drawn off with the
/// reason where it does not ([`super::Assist::off`]).
pub(crate) fn wanted(state: &LobbyState) -> bool {
    matches!(
        state.lobby.builder().transfer(),
        Some(Transfer::Import(importing)) if importing.for_the_assistant()
    )
}

/// "Read with the assistant": the paste goes as it is.
pub(crate) fn send(state: &mut LobbyState) {
    let Some(text) = pasted(state).map(str::to_string) else {
        return;
    };
    state.assist.deck.last = Some(text.clone());
    let Some(ask) = core::deck_ask(&text) else {
        state.assist.core.said = Some((Task::Deck, Phrase::AssistDeckTooLong));
        return;
    };
    if state.assist.send(Task::Deck, ask) {
        state.assist.deck.asked = Some(text);
    }
}

/// "Cancel": the job is called off; the paste stays.
pub(crate) fn cancel(state: &mut LobbyState) {
    state.assist.call_off(Task::Deck);
    state.assist.deck.asked = None;
}

/// The answer came: its rows wait in the dialog for the player, if it still
/// holds the paste that was read.
pub(super) fn land(state: &mut LobbyState, plan: &DeckPlan) {
    let Some(asked) = state.assist.deck.asked.take() else {
        return;
    };
    let read = core::deck_read(plan);
    let _ = state.lobby.builder_mut().import_assisted(&asked, read);
}

/// The sentence and the job go once the dialog holds another paste or is
/// closed, or the builder is left.
pub(crate) fn settle(state: &mut LobbyState) {
    let building = matches!(state.lobby.screen(), Screen::Build);
    let same = building
        && state
            .assist
            .deck
            .asked
            .as_deref()
            .is_some_and(|asked| pasted(state) == Some(asked));
    if state.assist.core.running(Task::Deck) {
        if !same {
            cancel(state);
        }
    } else {
        // Declined or failed: nothing will land.
        state.assist.deck.asked = None;
    }
    let other = state
        .assist
        .deck
        .last
        .as_deref()
        .is_some_and(|last| !building || pasted(state) != Some(last));
    if other {
        state.assist.deck.last = None;
        state.assist.core.unsay(Task::Deck);
    }
}

/// Whether something of the import's side waits to be let go.
pub(super) const fn busy(surface: &Surface) -> bool {
    surface.asked.is_some() || surface.last.is_some()
}

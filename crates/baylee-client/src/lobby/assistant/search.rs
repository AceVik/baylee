//! The assistant over the deck builder's search (`docs/client.md` §"The
//! assistant"): words into a filter for the box. The wand beside the search
//! opens a popover with the prompt; the answer, read again by this client's
//! own parser, replaces the box's filter, and one press puts back what the
//! box held when the player asked.

use super::super::LobbyState;
use baylee_client_core::BuildField;
use baylee_client_core::assistant::{self as core, SearchPlan, Task};
use baylee_client_core::i18n::Phrase;

/// The search's side of the assistant.
#[derive(Default)]
pub(crate) struct Surface {
    /// Whether the popover is up.
    pub(crate) open: bool,
    /// The box's filter when the job was asked: what Undo puts back.
    asked: Option<String>,
    /// The words the last ask carried: a sentence it left goes once the
    /// prompt holds other words.
    words: Option<String>,
    /// The last answer's line under the toolbar, with Undo, until the box
    /// is edited, Undo is pressed or the builder is left.
    pub(crate) landed: Option<Landed>,
    /// The app's clock when the last answer landed, for the box's wash.
    pub(crate) landed_at: Option<f64>,
}

/// A filter that landed.
pub(crate) struct Landed {
    /// What the model said of it, or "Filter set." without a note.
    pub(crate) note: String,
    /// What the box held before.
    pub(crate) before: String,
    /// What the answer put there: an edit after it ends the line.
    pub(crate) filter: String,
}

/// Opens or closes the popover; the caret goes to its prompt.
pub(crate) fn toggle(state: &mut LobbyState) {
    let open = !state.assist.search.open;
    if open && state.assist.off(Task::Search).is_some() {
        // Drawn off: its tooltip says why, and it opens nothing.
        return;
    }
    if !open && state.assist.core.running(Task::Search) {
        // A running job holds the popover; Cancel ends it first.
        return;
    }
    state.assist.search.open = open;
    let deck = state.lobby.builder_mut();
    if open {
        state.build.syntax = false;
        state.build.rail = false;
        deck.close_panel();
        deck.focus_on(BuildField::Assist);
    } else {
        deck.focus_on(BuildField::Search);
    }
}

/// Closes the popover, if it is up and nothing runs.
pub(crate) fn close(state: &mut LobbyState) {
    if state.assist.search.open {
        toggle(state);
    }
}

/// "Create filter", or Enter in the prompt: the words go with the box's
/// filter, which they may refine.
pub(crate) fn send(state: &mut LobbyState) {
    let deck = state.lobby.builder();
    let prompt = deck.buffer(BuildField::Assist).text().trim().to_string();
    if prompt.is_empty() {
        return;
    }
    let current = deck.buffer(BuildField::Search).text().to_string();
    let ask = core::search_ask(&prompt, &current);
    let sent = state.assist.send(Task::Search, ask);
    // Sent or held, a sentence it leaves goes once the words change.
    state.assist.search.words = Some(prompt);
    if sent {
        state.assist.search.asked = Some(current);
    }
}

/// "Cancel": the job is called off; the words stay.
pub(crate) fn cancel(state: &mut LobbyState) {
    state.assist.call_off(Task::Search);
}

/// The answer came: its filter replaces the box's, or, when this client
/// cannot read it, the box keeps its own and one sentence says so.
pub(super) fn land(state: &mut LobbyState, plan: &SearchPlan) {
    let before = state.assist.search.asked.take().unwrap_or_default();
    let Some(filter) = core::filter(plan).map(str::to_string) else {
        state.assist.core.said = Some((Task::Search, Phrase::AssistUnreadable));
        return;
    };
    let lang = state.lobby.lang();
    let note = plan
        .note
        .clone()
        .unwrap_or_else(|| Phrase::AssistFilterSet.text(lang).to_string());
    let deck = state.lobby.builder_mut();
    deck.set_text(&filter);
    deck.focus_on(BuildField::Search);
    deck.edit_buffer(
        BuildField::Assist,
        baylee_client_core::textbuf::TextBuffer::clear,
    );
    state.assist.search.open = false;
    state.assist.search.landed = Some(Landed {
        note,
        before,
        filter,
    });
    state.assist.search.landed_at = Some(state.assist.now);
}

/// "Undo": the box holds what it held when the player asked.
pub(crate) fn undo(state: &mut LobbyState) {
    if let Some(landed) = state.assist.search.landed.take() {
        let deck = state.lobby.builder_mut();
        deck.set_text(&landed.before);
        deck.focus_on(BuildField::Search);
    }
}

/// The line goes once the box holds something else than the answer, or
/// the builder is left.
pub(crate) fn settle(state: &mut LobbyState, in_builder: bool) {
    let typed = state.assist.search.words.as_ref().is_some_and(|words| {
        state
            .lobby
            .builder()
            .buffer(BuildField::Assist)
            .text()
            .trim()
            != words
    });
    if typed {
        state.assist.search.words = None;
        state.assist.core.unsay(Task::Search);
    }
    let edited = state.assist.search.landed.as_ref().is_some_and(|landed| {
        state.lobby.builder().buffer(BuildField::Search).text() != landed.filter
    });
    if edited || !in_builder {
        state.assist.search.landed = None;
    }
    if !in_builder && state.assist.search.open {
        state.assist.call_off(Task::Search);
        state.assist.search.open = false;
    }
}

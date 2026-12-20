//! The assistant over the deck builder's search (`docs/client.md` §"The
//! assistant"): words into a filter for the box. The wand beside the search
//! opens a popover with the prompt; the answer, read again by this client's
//! own parser, replaces the box's filter, and one press puts back what the
//! box held when the player asked.

use super::super::LobbyState;
use baylee_client_core::BuildField;
use baylee_client_core::assistant::{self as core, Task};
use baylee_client_core::deckbuilder::advisor::Goal;
use baylee_client_core::i18n::Phrase;

/// The search's side of the assistant.
#[derive(Default)]
pub(crate) struct Surface {
    /// An untouched preset can be discarded on close, unlike user input.
    prepared: Option<(String, Goal)>,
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
    #[cfg(not(target_arch = "wasm32"))]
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
    /// Two bounded, locally verified examples from the matched pool.
    pub(crate) examples: Vec<usize>,
    /// An example slot is only valid for this pool.
    pub(crate) revision: u64,
}

/// The same gate at paint and press time. Closing the wand can leave a
/// half-written prompt, which belongs to the player.
pub(crate) fn advisor_off(state: &LobbyState) -> Option<Phrase> {
    state
        .assist
        .off(Task::Search)
        .or_else(|| state.assist.core.hold(Task::Search))
        .or_else(|| {
            (!state
                .lobby
                .builder()
                .buffer(BuildField::Assist)
                .text()
                .trim()
                .is_empty())
            .then_some(Phrase::AdvisorDraft)
        })
}

/// Open the ordinary filter editor, including on a phone where the pool
/// was hidden behind the statistics sheet. No provider request yet.
pub(super) fn prepare(state: &mut LobbyState, goal: Goal) -> bool {
    let deck = state.lobby.builder();
    if state.assist.search.open || advisor_off(state).is_some() || deck.limited().is_some() {
        return false;
    }
    let draft = deck.advisor_prompt(goal, state.lobby.lang());
    state.build.stats_sheet = false;
    state.build.pane = crate::buildui::Pane::Pool;
    toggle(state);
    state
        .lobby
        .builder_mut()
        .edit_buffer(BuildField::Assist, |buffer| {
            buffer.set(&draft, draft.len(), None);
        });
    state.assist.search.prepared = Some((draft, goal));
    true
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
        if let Some((preset, _)) = state.assist.search.prepared.take()
            && deck.buffer(BuildField::Assist).text() == preset
        {
            deck.edit_buffer(
                BuildField::Assist,
                baylee_client_core::textbuf::TextBuffer::clear,
            );
        }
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
#[cfg(not(target_arch = "wasm32"))]
pub(super) fn land(state: &mut LobbyState, plan: &core::SearchPlan) {
    let Some(before) = state.assist.search.asked.take() else {
        return;
    };
    let deck = state.lobby.builder();
    if deck.text() != before
        || state.assist.search.words.as_deref()
            != Some(deck.buffer(BuildField::Assist).text().trim())
    {
        state.assist.core.said = Some((Task::Search, Phrase::AdvisorChanged));
        return;
    }
    let Some(filter) = core::filter(plan).map(str::to_string) else {
        state.assist.core.said = Some((Task::Search, Phrase::AssistUnreadable));
        return;
    };
    let lang = state.lobby.lang();
    let note = plan
        .note
        .clone()
        .unwrap_or_else(|| Phrase::AssistFilterSet.text(lang).to_string());
    // A changed request is a normal search. Never decorate it as a
    // recommendation for a goal the player has since edited away.
    let goal = state
        .assist
        .search
        .prepared
        .take()
        .and_then(|(draft, goal)| {
            (draft == deck.buffer(BuildField::Assist).text()
                && draft == deck.advisor_prompt(goal, lang))
            .then_some(goal)
        });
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
        examples: goal.map_or_else(Vec::new, |goal| deck.advisor_examples(goal)),
        revision: deck.pool_revision(),
    });
    state.assist.search.landed_at = Some(state.assist.now);
}

/// "Undo": the box holds what it held when the player asked.
pub(crate) fn undo(state: &mut LobbyState) {
    if let Some(landed) = state.assist.search.landed.take()
        && state.lobby.builder().text() == landed.filter
    {
        let deck = state.lobby.builder_mut();
        deck.set_text(&landed.before);
        deck.focus_on(BuildField::Search);
    }
}

/// The line goes once the box holds something else than the answer, or
/// the builder is left.
#[cfg(not(target_arch = "wasm32"))]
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
        state.assist.search.prepared = None;
    }
}

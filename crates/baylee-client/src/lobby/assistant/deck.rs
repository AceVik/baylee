//! The assistant in the deck builder's import dialog (`docs/client.md`
//! §"The assistant"): only explicitly submitted text goes to Central.
//! Downloading a public export and requesting an interpretation are separate.

use super::super::{LobbyState, Screen};
use baylee_client_core::assistant::{self as core, Task};
use baylee_client_core::deckbuilder::transfer::Transfer;
use baylee_client_core::i18n::Phrase;

/// The import's side of the assistant.
#[derive(Default)]
pub(crate) struct Surface {
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) file: super::public_file::Download,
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

/// Whether the dialog shows the assistant or a public file action.
/// Its button is live where Central reads decks, and drawn off with the
/// reason where it does not ([`super::Assist::off`]).
pub(crate) fn wanted(state: &LobbyState) -> bool {
    matches!(
        state.lobby.builder().transfer(),
        Some(Transfer::Import(importing)) if importing.can_ask() || importing.file_request().is_some()
    )
}

/// "Read with the assistant": the paste goes as it is.
pub(crate) fn send(state: &mut LobbyState) {
    if !matches!(state.lobby.screen(), Screen::Build)
        || !matches!(state.lobby.builder().transfer(), Some(Transfer::Import(i)) if i.can_ask())
    {
        return;
    }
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
    #[cfg(not(target_arch = "wasm32"))]
    {
        state.assist.deck.file = super::public_file::Download::default();
    }
    state.assist.call_off(Task::Deck);
    state.assist.deck.asked = None;
}

/// The answer came: its rows wait in the dialog for the player, if it still
/// holds the paste that was read.
#[cfg(not(target_arch = "wasm32"))]
pub(super) fn land(state: &mut LobbyState, plan: &core::DeckPlan) {
    let Some(asked) = state.assist.deck.asked.take() else {
        return;
    };
    if !matches!(state.lobby.screen(), Screen::Build)
        || !matches!(state.lobby.builder().transfer(), Some(Transfer::Import(i)) if i.can_ask() && i.pasted()==asked)
    {
        return;
    }
    let Some(ask) = core::deck_ask(&asked) else {
        return;
    };
    if core::Answer::Deck(plan.clone()).check(&ask).is_err() {
        state.assist.core.said = Some((Task::Deck, Phrase::AssistUnreadable));
        return;
    }
    let read = core::read_with_prints(plan, &asked, state.lobby.builder());
    if !state.lobby.builder_mut().import_assisted(&asked, read) {
        state.assist.core.said = Some((Task::Deck, Phrase::AssistUnreadable));
    }
}

/// The sentence and the job go once the dialog holds another paste or is
/// closed, or the builder is left.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn settle(state: &mut LobbyState) {
    #[cfg(not(target_arch = "wasm32"))]
    super::public_file::settle(state);
    let building = matches!(state.lobby.screen(), Screen::Build);
    let same = building
        && wanted(state)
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
#[cfg(not(target_arch = "wasm32"))]
pub(super) fn busy(surface: &Surface) -> bool {
    #[cfg(not(target_arch = "wasm32"))]
    if surface.file.status() != super::public_file::Status::Idle {
        return true;
    }
    surface.asked.is_some() || surface.last.is_some()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn an_answer_is_checked_and_cannot_replace_player_edits() {
        let mut state = LobbyState::new();
        state
            .lobby
            .apply(baylee_client_core::lobby::LobbyEvent::LoggedIn {
                token: String::new(),
                username: None,
            });
        let _ = state.lobby.build_deck();
        let text = "2 Forest (M11) 247 *F*";
        let mut plan = core::DeckPlan {
            name: None,
            rows: vec![core::DeckRow {
                name: "Forest".into(),
                count: 2,
                set: Some("M11".into()),
                number: Some("247".into()),
                section: core::Section::Main,
            }],
        };
        state.lobby.builder_mut().open_import();
        state.lobby.builder_mut().import_paste(text);
        state.assist.deck.asked = Some(text.into());
        land(&mut state, &plan);
        let card = &state.lobby.builder().import_review().unwrap().rows()[0].card;
        assert_eq!(card.finish, Some(baylee_core::preset::Finish::Foil));
        state.lobby.builder_mut().import_undo_assistant();
        plan.rows[0].name = "malformed\nrow".into();
        state.assist.deck.asked = Some(text.into());
        land(&mut state, &plan);
        assert_eq!(
            state.assist.core.said(Task::Deck),
            Some(Phrase::AssistUnreadable)
        );
        plan.rows[0].name = "Forest".into();
        state.assist.deck.asked = Some(text.into());
        state.lobby.builder_mut().import_row_step(0, true);
        land(&mut state, &plan);
        assert_eq!(
            state.lobby.builder().import_review().unwrap().rows()[0]
                .card
                .count,
            3
        );
    }
}

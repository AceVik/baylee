//! The deck of a draft is built in the lobby's own deck builder. This is the
//! wire between the two: the builder edits, the draft's desk registers.
use super::{desk::Ask, kept};
use crate::buildui::{BuildUi, DeckTab};
use crate::lobby::{BuildPress, LobbyState, Mailbox, Screen, confirm::Destructive};
use baylee_cards::draft::DraftPhase;
use baylee_client_core::{
    deckbuilder::{BuildField, DeckBuilder, Zone},
    i18n::Phrase,
    lobby::LobbyRequest,
};

/// Seconds the lands put in by themselves can be taken out again with one
/// press.
const UNDO: f32 = 5.;

/// Whether the builder on the screen builds this draft's deck.
pub(in crate::lobby) fn standing(state: &LobbyState) -> bool {
    matches!(state.lobby.screen(), Screen::Build)
        && state.lobby.scoped_builder()
        && state.lobby.builder().drafted()
}

pub(super) fn open(state: &mut LobbyState) {
    if !matches!(state.lobby.screen(), Screen::Table)
        || state.lobby.scoped_builder()
        || !state.draft.edit.editable()
    {
        return;
    }
    let Some(view) = state.draft.view() else {
        return;
    };
    let lang = state.lobby.lang();
    let sealed = state
        .draft
        .data
        .current
        .as_ref()
        .and_then(|table| table.room.product.as_ref())
        .is_some_and(|p| p.kind == baylee_cards::draft::ProductKind::Sealed);
    let title = if sealed {
        format!(
            "{} · {}",
            Phrase::DraftSealed.text(lang),
            Phrase::DraftCards.text_count(lang, view.pool.len())
        )
    } else {
        Phrase::DraftBuildTitle.text(lang).to_owned()
    };
    let Some(mut editor) =
        DeckBuilder::for_draft(&title, &view.pool, view.basics, state.draft.edit.main())
    else {
        return;
    };
    editor.localize_types(lang);
    state.lobby.open_scoped_builder(editor);
    state.build = BuildUi::default();
    state.draft.opened = true;
}

fn close(state: &mut LobbyState) {
    if standing(state) {
        state.lobby.close_scoped_builder();
        state.build = BuildUi::default();
        state.confirm_leave = false;
    }
}

/// Follows a new reading: the builder opens by itself once the last card is
/// picked, and closes once the deck stands.
pub(super) fn follow(state: &mut LobbyState) {
    let building = state.draft.edit.editable();
    if !building {
        close(state);
        if matches!(
            state.confirmation,
            Some(Destructive::Draft(Ask::Ready | Ask::Suggest))
        ) {
            state.confirmation = None;
        }
    } else if !state.draft.opened && state.draft.visible(state) {
        open(state);
    }
}

/// Hands every change in the builder to the desk, which registers the deck
/// when its player says so or when the time runs out.
pub(super) fn sync(state: &mut LobbyState) {
    if !standing(state) {
        return;
    }
    let main = state.lobby.builder().drafted_main();
    if main != state.draft.edit.main() {
        state.draft.edit.compose(main);
        keep(state);
    }
}

/// The deck as it stands is there again after a restart of the client.
fn keep(state: &LobbyState) {
    let desk = &state.draft.edit;
    if desk.editable() {
        kept::keep_deck(desk.room(), desk.main());
    }
}

/// Goes on with the deck that was being built when the client was closed.
pub(super) fn take_up(state: &mut LobbyState) {
    let desk = &mut state.draft.edit;
    if desk.editable()
        && let Some(main) = kept::deck(desk.room())
    {
        desk.restore(main);
    }
}

/// Puts the house's suggestion back into the deck.
pub(super) fn suggest(state: &mut LobbyState) {
    state.draft.undo = None;
    state.draft.edit.reset();
    keep(state);
    if standing(state) {
        let main = state.draft.edit.main().to_vec();
        state.lobby.builder_mut().lay_out(&main);
    }
}

/// Fills the deck up with basic lands, or takes that back.
pub(super) fn lands(state: &mut LobbyState) {
    if !standing(state) {
        return;
    }
    let main = if let Some((before, _)) = state.draft.undo.take() {
        before
    } else {
        let deck = state.lobby.builder();
        state.draft.undo = Some((deck.drafted_main(), UNDO));
        deck.with_lands()
    };
    state.lobby.builder_mut().lay_out(&main);
    sync(state);
}

/// Keeps the drafted deck in the player's own library, its leftovers as the
/// sideboard.
pub(super) fn save(state: &mut LobbyState, mailbox: &Mailbox) {
    let Some(view) = state
        .draft
        .view()
        .filter(|view| view.phase == DraftPhase::Complete)
    else {
        return;
    };
    let mut left = view.pool.clone();
    for card in &view.main {
        if let Some(at) = left.iter().position(|held| held == card) {
            left.remove(at);
        }
    }
    let rows = |mut cards: Vec<baylee_core::ids::CardIndex>| -> Vec<String> {
        cards.sort_unstable();
        cards
            .chunk_by(|a, b| a == b)
            .filter_map(|copies| {
                let card = baylee_cards::by_index(copies[0])?;
                Some(format!("{} {}", copies.len(), card.name()))
            })
            .collect()
    };
    let name = state
        .draft
        .data
        .current
        .as_ref()
        .map_or_else(String::new, |table| table.room.name.clone());
    let name = format!("{} · {name}", Phrase::DraftTitle.text(state.lobby.lang()));
    let request = LobbyRequest::SaveDeck {
        deck_id: None,
        name,
        cards: rows(view.main.clone()),
        sideboard: rows(left),
        commanders: Vec::new(),
        format: Some("freeform".to_owned()),
    };
    state.draft.saved = true;
    crate::lobby::http::dispatch(state, mailbox, Some(request));
}

/// What a press in the builder means while it builds a draft's deck. Card
/// edits, search and the card window fall through unchanged.
pub(in crate::lobby) fn press(state: &mut LobbyState, action: BuildPress) -> bool {
    use BuildPress as P;
    if !standing(state) {
        return false;
    }
    match action {
        P::SaveDeck => {
            if state.draft.edit.submit().is_some() {
                state.confirmation = Some(Destructive::Draft(Ask::Ready));
            }
        }
        P::CloseBuilder | P::DiscardAndLeave => {
            sync(state);
            close(state);
        }
        P::KeepEditing => state.confirm_leave = false,
        P::FocusBuild(BuildField::Name)
        | P::SetTab(DeckTab::Side)
        | P::AddFromPool(_, true)
        | P::WindowAdd(Zone::Side)
        | P::WindowStep(Zone::Side, _)
        | P::MoveRow(_)
        | P::SetCommander(_)
        | P::ChooseCommander(_)
        | P::RemoveCommander(_)
        | P::AddPartner(_)
        | P::PickPrint(_)
        | P::PickRowPrint(_)
        | P::PickCommanderPrint(_)
        | P::AskSellTowerCard(_)
        | P::ConfirmSellTowerCard
        | P::CancelSellTowerCard
        | P::OpenImport
        | P::OpenExport
        | P::ImportTake
        | P::ImportGo
        | P::ImportPaste
        | P::Rename
        | P::FinishRename
        | P::DeleteBuildDeck
        | P::ToggleHeaderMenu
        | P::ToggleMoreMenu
        | P::SaveFormatVariant
        | P::LoadFormatVariant(_)
        | P::DeleteFormatVariant(_)
        | P::ToggleCardFavDeck(_)
        | P::SetFormat(_)
        | P::ListChoose(_)
        | P::ListNew
        | P::ListOpen(_)
        | P::ListCopyOf(_)
        | P::ListSave
        | P::ListDelete => {}
        _ => return false,
    }
    true
}

impl LobbyState {
    /// Whether the lands the draft put in can be taken out again.
    pub(crate) fn draft_undoes(&self) -> bool {
        self.draft.undo.is_some()
    }

    /// Whether a draft's clock is running.
    pub(crate) fn draft_clock(&self) -> bool {
        self.draft.clock.is_some()
    }
}

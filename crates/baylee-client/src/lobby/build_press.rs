//! The deck builder's presses: what each control `crate::buildui` draws
//! does when it is clicked.

use super::press::Cx;
#[allow(clippy::wildcard_imports)] // the lobby's own vocabulary
use super::*;
use crate::buildui::{BuildMenu, DeckTab, Pane};
use baylee_client_core::deckbuilder::Offer;
use baylee_client_core::lobby::ListFor;

/// A control of the deck builder, its printing picker, and its import and
/// export dialogs.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum BuildPress {
    Board(crate::buildui::board::Action),
    /// Open the import dialog over the builder.
    OpenImport,
    /// Open the export dialog over the builder.
    OpenExport,
    /// Put the import or export dialog away.
    TransferClose,
    /// Nothing: carried by the dialog's own panel, so a tap inside it is not
    /// also a tap on the shade behind it.
    TransferNothing,
    /// Read the clipboard into the import box.
    ImportPaste,
    /// Import: let the player choose a deck file.
    ImportChoose,
    /// Read a review row or a search hit without taking it.
    ImportRead(usize, Option<usize>),
    /// Show the opposite face of a two-sided import preview.
    ImportFlip,
    /// Return to the import at the same row and with the same search.
    ImportReadClose,
    /// Empty the import box.
    ImportClear,
    /// Take the read deck into the builder, asking first where something
    /// would be lost.
    ImportTake,
    /// Take it, the question answered.
    ImportGo,
    /// Put the question away and go back to the list.
    ImportAskDismiss,
    /// Start the import dialog over, for another deck.
    ImportAnother,
    /// One copy fewer of a row of the import's review.
    ImportRowLess(usize),
    /// One copy more of it.
    ImportRowMore(usize),
    /// Take a row out of the review.
    ImportRowRemove(usize),
    /// Move a row to another list of the review.
    ImportRowTo(usize, baylee_client_core::deckbuilder::transfer::ImportZone),
    /// Make a row's card the commander, or take the mark off again.
    ImportRowLead(usize),
    /// Answer an unknown name with the near spelling offered for it.
    ImportRowGuess(usize),
    /// Open the review's search to replace a row's name.
    ImportRowReplace(usize),
    /// Take a card of the review's search: into the main deck, or the
    /// sideboard.
    ImportPick(usize, bool),
    /// Put the review's search away.
    ImportSearchClose,
    /// Show every row of the review, or only the ones to look at.
    ImportShow(baylee_client_core::deckbuilder::transfer::Shown),
    /// Add the rows to the deck in the builder, or take them as a new deck.
    ImportMerge(bool),
    /// Show the pasted text, or the list again.
    ImportRaw,
    /// Undo every change to the review.
    ImportReset,
    /// Show the export in this format.
    ExportFormat(baylee_client_core::deckbuilder::transfer::FormatId),
    /// Put the export on the clipboard.
    ExportCopy,
    /// Save the export as a file.
    ExportSave,
    /// Leave the builder for the tables.
    CloseBuilder,
    /// Save whatever the builder holds.
    SaveDeck,
    /// Put the caret in one of the builder's boxes.
    FocusBuild(BuildField),
    /// Turn one colour of the identity filter on or off.
    ToggleColor(char),
    /// Show only one card type, or all of them again.
    SetKind(Option<&'static str>),
    /// Show only one mana value, or all of them again. Doubles as the click
    /// target on a curve bar.
    SetCmc(u32),
    /// Show only one rarity, or all of them again.
    SetRarity(Option<baylee_client_core::deckbuilder::Rarity>),
    /// Offer the cards a game takes, all of them, or those none takes yet.
    SetOffer(Offer),
    /// List only the deck's cards no game takes, or the whole deck again.
    ShowWaiting(bool),
    /// Look for a card to take in the place of this one, by its slot.
    Replace(usize),
    /// Take this card for every copy of the one being replaced.
    ReplaceTake(usize),
    /// Put the card replaced last back.
    ReplaceUndo,
    /// Empty the replacement's search.
    ReplaceClear,
    /// Put the replacement away.
    ReplaceClose,
    /// Cycle the sort direction (`Asc -> Desc -> Unset -> Asc`).
    CycleSort,
    /// Open or close the sort-criterion dropdown menu.
    ToggleSortMenu,
    /// Choose a specific sort criterion from the sort dropdown menu.
    SelectSort(baylee_client_core::deckbuilder::Sort),
    /// Save the current deck state and format as a format variant (`DeckFormatVariant`).
    SaveFormatVariant,
    /// Switch the deck to the saved format variant at index `usize`.
    LoadFormatVariant(usize),
    /// Delete the saved format variant at index `usize`.
    DeleteFormatVariant(usize),
    /// Drop every filter at once.
    ClearFilters,
    /// Empty both zones.
    ClearDeck,
    /// Show the pool, the deck or the numbers, on a frame with room for one.
    SetPane(Pane),
    /// Show the main deck, the sideboard or the numbers on the deck side.
    SetTab(DeckTab),
    /// Section the deck list by type, mana value or colour.
    SetGrouping(baylee_client_core::deckbuilder::Grouping),
    /// Fold one section of the deck list, or open it again.
    ToggleSection(baylee_client_core::deckbuilder::SectionKey),
    /// Fold every section, or open them all.
    CollapseAll,
    /// A pool row's `+`: one copy to the list the deck side shows, or with
    /// Shift (`true`) to the other one.
    AddFromPool(usize, bool),
    /// Take a whole row out of the shown list.
    RemoveAll(usize),
    /// Open the header's menu, or shut it.
    ToggleHeaderMenu,
    /// The same menu on a phone, where it also holds Import and Export and so
    /// opens for an empty deck too.
    ToggleMoreMenu,
    /// Open the deck head's grouping menu, or shut it.
    ToggleGroupingMenu,
    /// Open a pool row's menu, by its card's slot.
    PoolMenu(usize),
    /// Open a deck row's menu, by its index in the shown list.
    DeckMenu(usize),
    /// Shut the open menu.
    CloseMenu,
    /// Rename the deck: the title becomes its box (F2, the pen).
    Rename,
    /// Finish renaming the deck and return focus from the name input.
    FinishRename,
    /// Delete the deck currently open in the builder and return to Decks.
    DeleteBuildDeck,
    /// Switch the pool's view mode (List, Grid, Compact).
    SetPoolView(crate::buildui::PoolView),
    /// Toggle sectioning the pool by card type.
    TogglePoolGrouped,
    /// Fold or unfold one section of the sectioned pool list.
    TogglePoolSection(baylee_client_core::deckbuilder::SectionKey),
    /// Toggle marking a pool card (`slot`) as a favourite for the current deck.
    ToggleCardFavDeck(usize),
    /// Toggle marking a pool card (`slot`) as a general/global favourite across all decks.
    ToggleCardFavGlobal(usize),
    /// Toggle filtering the pool to cards marked as favourites for the current deck (`★ Deck`).
    ToggleFilterFavDeck,
    /// Toggle filtering the pool to cards marked as general/global favourites (`★ Allgemein`).
    ToggleFilterFavGlobal,
    /// Open the Filters rail (a sheet on a phone), or shut it.
    ToggleRail,
    /// Open the search syntax popover, or shut it.
    ToggleSyntax,
    /// Insert one of the popover's examples into the search.
    InsertSyntax(usize),
    /// Drop the mana value chip.
    ClearCmc,
    /// Light one type on the Stats curve, or none.
    SetLit(Option<baylee_client_core::deckbuilder::Group>),
    /// Select the turn shown by the statistics tab.
    StatsTurn(u8),
    /// Page through confirmed card plays from this session.
    ObservedPage(usize),
    /// Draw a sample hand of seven.
    DrawSeven,
    /// Mulligan the current sample hand.
    SampleMulligan,
    /// Select or deselect a card for the bottom of the library.
    SampleBottom(usize),
    /// Keep a sample hand after choosing the cards to put on the bottom.
    SampleKeep,
    /// Draw the next card from the sample library.
    SampleDraw,
    /// Run the repeatable opening-hand experiment.
    SampleStatistics,
    /// Open the deck check's sheet.
    OpenCheck,
    /// Put the deck check's sheet away.
    CloseCheck,
    /// Hold the deck to the format at this place in the picker.
    SetFormat(usize),
    /// A problem pressed: its card, by pool slot.
    CheckCard(usize),
    /// Hold the deck to the list at this place, or to none.
    ListChoose(Option<usize>),
    /// Start a new list.
    ListNew,
    /// Read or edit the list at this place.
    ListOpen(usize),
    /// Make a list of one's own from the one at this place.
    ListCopyOf(usize),
    /// The list being edited is for the format at this place in the picker.
    ListFormat(usize),
    /// Put this pool card on the list being edited.
    ListPut(usize, baylee_cardtext::ListStatus),
    /// Move the word of the entry at this place on to the next.
    ListCycle(usize),
    /// Take the entry at this place off the list.
    ListRemove(usize),
    /// Save the list being edited.
    ListSave,
    /// Delete the list being edited.
    ListDelete,
    /// Put the editor away.
    ListClose,
    /// The phone's Stats sheet.
    OpenStatsSheet,
    /// Put the phone's Stats sheet away.
    CloseStatsSheet,
    /// "Discard changes?": stay in the builder.
    KeepEditing,
    /// "Discard changes?": leave without saving, the draft forgotten.
    DiscardAndLeave,
    /// Open the card window on a card, by its slot in the pool (the row's
    /// door, windows-b6 §A.3).
    Inspect(usize),
    /// Open the card window on a row of the shown deck list (the row's
    /// door): ← → then walk that list.
    InspectRow(usize),
    /// The card window: one copy in the chosen printing into a zone.
    WindowAdd(Zone),
    /// The card window's stepper: one more (`true`) or one fewer in a zone.
    WindowStep(Zone, bool),
    /// The card window: turn a two-faced printing over.
    WindowFlip,
    /// Open the printing picker on a pool card, by its slot.
    PickPrint(usize),
    PickRowPrint(usize),
    /// Open the printing picker on a commander's own deck row, by the
    /// commander's slot: its picture in the commander box does what a deck
    /// row's picture does, with either list open (#255).
    PickCommanderPrint(usize),
    /// Open the card's window on a commander's own deck row, by the
    /// commander's slot: the line it stands on does what a deck row does.
    InspectCommander(usize),
    /// Move the picker's carousel.
    PickerStep(i32),
    /// Jump the carousel to one printing, by its place in the visible list.
    PickerGo(usize),
    /// Limit the carousel to one language, by its place in the picker's list,
    /// or `None` for all of them. An index rather than the code itself
    /// because a `Press` is `Copy` and a language code is a `String`.
    PickerLang(Option<usize>),
    /// Choose a finish for the printing the carousel is on.
    PickerFinish(Finish),
    /// Circle a pair of colors on this physical copy.
    PickerCircles(baylee_core::color::ColorPair),
    PickerRefresh,
    PickerForceFinish,
    PickerSet(Option<usize>),
    /// Add the picked printing to the deck.
    PickerConfirm,
    /// Put the picker away, adding nothing.
    PickerClose,
    /// Take one copy out of a named row of the deck list.
    RemoveRow(usize),
    AddRow(usize),
    /// Move one copy of a named row to the other list — deck to sideboard,
    /// or back. The row keeps the printing it was chosen with.
    MoveRow(usize),
    /// Make a pool card the deck's commander.
    SetCommander(usize),
    ChooseCommander(bool),
    CancelCommanderPick,
    AddPartner(usize),
    RemoveCommander(usize),
    /// Take the commander mark off, leaving the card in the deck.
    ClearCommander,
    /// Open the filter-string builder on what the search box holds, or shut
    /// it. The cogwheel beside the box.
    ToggleFilterPanel,
    /// Close the floating filter-string / search gear overlay explicitly.
    CloseFilterPanel,
    /// Toggle hiding cards currently in the main deck (`Zone::Main`).
    ToggleHideInDeck,
    /// Toggle hiding cards currently in the sideboard (`Zone::Side`).
    ToggleHideInSideboard,
    /// Open confirmation to sell an unused owned card (`slot`) in a Tower Run.
    AskSellTowerCard(usize),
    /// Confirm selling the pending unused owned card in a Tower Run.
    ConfirmSellTowerCard,
    /// Cancel the pending Tower Run card-sale confirmation.
    CancelSellTowerCard,
}

/// Leaves the builder for Decks, the question answered.
fn leave_the_builder(state: &mut ResMut<LobbyState>, mailbox: &Mailbox) {
    if state.confirm_leave {
        state.confirm_leave = false;
    }
    state.read_book(Chapter::Decks);
    let request = state.lobby.close_builder();
    dispatch(state, mailbox, request);
}

/// Opens the replacement on a card of the deck, over whatever showed it.
pub(crate) fn replace(state: &mut ResMut<LobbyState>, scrolled: &mut Scrolled, slot: usize) {
    let deck = state.lobby.builder_mut();
    deck.stop_inspecting();
    deck.close_transfer();
    if !deck.replace_open(slot) {
        return;
    }
    state.build.menu = None;
    scrolled.set(List::Replace, 0.0);
    // PLATFORM(mobile): the system keyboard would cover the proposals.
    if !cfg!(any(target_os = "android", target_os = "ios")) {
        state
            .lobby
            .builder_mut()
            .focus_on(BuildField::ReplaceSearch);
        crate::buildui::move_nav(state, crate::buildui::Nav::Field);
    }
}

/// Takes `new` for every copy of the card being replaced, and offers the undo.
pub(super) fn replace_take(state: &mut ResMut<LobbyState>, scrolled: &mut Scrolled, new: usize) {
    let lang = state.lobby.lang();
    let deck = state.lobby.builder_mut();
    let Some(old) = deck
        .replacing()
        .map(baylee_client_core::deckbuilder::replace::Replacing::slot)
    else {
        return;
    };
    if deck.replace_with(new).is_none() {
        return;
    }
    let name = |slot| deck.card(slot).map_or("", |card| card.name.as_str());
    let said = Phrase::ReplaceDone.fill(lang, &[name(old), name(new)]);
    let done = deck.replacing().is_none();
    state.build.replaced = Some((old, said));
    state.undo = Some(super::decks::Undo {
        kind: super::decks::UndoKind::Replace,
        left: super::decks::UNDO_SECS,
    });
    scrolled.set(List::Replace, 0.0);
    if done {
        replace_close(state);
    }
}

pub(super) fn replace_close(state: &mut ResMut<LobbyState>) {
    state.lobby.builder_mut().replace_close();
    state.lobby.builder_mut().focus_on(BuildField::Search);
    crate::buildui::move_nav(state, crate::buildui::Nav::Idle);
}

/// Puts the replaced card back, and its replacement open again: whoever takes
/// a choice back is about to make another.
pub(super) fn replace_undo(state: &mut ResMut<LobbyState>, scrolled: &mut Scrolled) {
    let Some((old, _)) = state.build.replaced.take() else {
        return;
    };
    state.undo = None;
    crate::buildui::board::act(state, crate::buildui::board::Action::History(false));
    replace(state, scrolled, old);
}

impl BuildPress {
    /// What a click on this control does.
    #[allow(clippy::too_many_lines)] // one flat match, read top to bottom
    pub(super) fn handle(self, cx: Cx<'_, '_, '_, '_, '_>) {
        let Cx {
            state,
            prefs,
            scrolled,
            mailbox,
            settings: _,
        } = cx;
        // A second finger can release a control beneath a newly opened
        // reader in the same frame. Only the reader can accept that press.
        if crate::buildui::reader::room_slot(state).is_some()
            && !matches!(self, Self::PickerClose | Self::WindowFlip)
        {
            return;
        }
        if state
            .lobby
            .builder()
            .import_review()
            .is_some_and(|r| r.reading().is_some())
            && !matches!(self, Self::ImportReadClose | Self::ImportFlip)
        {
            return;
        }
        #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
        if crate::world::decks::press(state, self) {
            return;
        }
        if super::echoes::builder::press(state, self) {
            return;
        }
        if super::drafting::build_press(state, self) {
            return;
        }
        // A press on anything but a menu's own opener puts the open menu
        // away; the item pressed then does what it says.
        if state.build.menu.is_some()
            && !matches!(
                self,
                BuildPress::ToggleHeaderMenu
                    | BuildPress::ToggleMoreMenu
                    | BuildPress::ToggleGroupingMenu
                    | BuildPress::ToggleSortMenu
                    | BuildPress::PoolMenu(_)
                    | BuildPress::DeckMenu(_)
            )
        {
            state.build.menu = None;
        }
        match self {
            Self::Board(action) => {
                if let Some(next) = crate::buildui::board::act(state, action) {
                    next.handle(Cx {
                        state,
                        prefs,
                        scrolled,
                        mailbox,
                        settings: cx.settings,
                    });
                }
            }
            // A press on the transfer dialog's panel only keeps it from
            // reaching the shade behind.
            BuildPress::TransferNothing => {}
            BuildPress::OpenImport => {
                scrolled.set(List::Transfer, 0.0);
                scrolled.set(List::ImportRows, 0.0);
                scrolled.set(List::ImportFound, 0.0);
                state.lobby.builder_mut().open_import();
            }
            BuildPress::OpenExport => {
                scrolled.set(List::Transfer, 0.0);
                state.lobby.builder_mut().open_export();
            }
            BuildPress::TransferClose => state.lobby.builder_mut().close_transfer(),
            BuildPress::ImportRead(slot, row) => state.lobby.builder_mut().import_read(slot, row),
            BuildPress::ImportFlip => state.lobby.builder_mut().import_flip(),
            BuildPress::ImportReadClose => state.lobby.builder_mut().import_stop_reading(),
            BuildPress::ImportPaste => state
                .transfer_asks
                .push(crate::buildui::transfer::Ask::Paste),
            BuildPress::ImportChoose => state
                .transfer_asks
                .push(crate::buildui::transfer::Ask::Choose),
            BuildPress::ImportClear | BuildPress::ImportAnother => {
                scrolled.set(List::Transfer, 0.0);
                scrolled.set(List::ImportRows, 0.0);
                state.lobby.builder_mut().import_clear();
            }
            BuildPress::ImportTake | BuildPress::ImportGo => {
                let lang = state.lobby.lang();
                let taken = if self == BuildPress::ImportGo {
                    state.lobby.builder_mut().import_take(lang)
                } else {
                    state.lobby.builder_mut().import_confirm(lang)
                };
                if taken {
                    scrolled.set(List::Deck, 0.0);
                    scrolled.set(List::Transfer, 0.0);
                }
            }
            BuildPress::ImportAskDismiss => state.lobby.builder_mut().import_ask_dismiss(),
            BuildPress::ImportRowLess(at) => {
                state.lobby.builder_mut().import_row_step(at, false);
            }
            BuildPress::ImportRowMore(at) => {
                state.lobby.builder_mut().import_row_step(at, true);
            }
            BuildPress::ImportRowRemove(at) => state.lobby.builder_mut().import_row_remove(at),
            BuildPress::ImportRowTo(at, zone) => {
                state.lobby.builder_mut().import_row_move(at, zone);
            }
            BuildPress::ImportRowLead(at) => state.lobby.builder_mut().import_row_lead(at),
            BuildPress::ImportRowGuess(at) => state.lobby.builder_mut().import_row_guess(at),
            BuildPress::ImportRowReplace(at) => {
                scrolled.set(List::ImportFound, 0.0);
                state.lobby.builder_mut().import_row_replace(at);
                // The search has the caret now, and the keys go to it.
                crate::buildui::move_nav(state, crate::buildui::Nav::Field);
            }
            BuildPress::ImportPick(slot, side) => state.lobby.builder_mut().import_pick(slot, side),
            BuildPress::ImportSearchClose => {
                scrolled.set(List::ImportFound, 0.0);
                state.lobby.builder_mut().import_search_close();
            }
            BuildPress::ImportShow(shown) => {
                scrolled.set(List::ImportRows, 0.0);
                state.lobby.builder_mut().import_show(shown);
            }
            BuildPress::ImportMerge(merge) => state.lobby.builder_mut().import_merge(merge),
            BuildPress::ImportRaw => state.lobby.builder_mut().import_raw(),
            BuildPress::ImportReset => {
                scrolled.set(List::ImportRows, 0.0);
                scrolled.set(List::ImportFound, 0.0);
                state.lobby.builder_mut().import_reset();
            }
            BuildPress::ExportFormat(format) => state.lobby.builder_mut().export_choose(format),
            BuildPress::ExportCopy => state
                .transfer_asks
                .push(crate::buildui::transfer::Ask::Copy),
            BuildPress::ExportSave => state
                .transfer_asks
                .push(crate::buildui::transfer::Ask::Save),
            // Back asks first when there is something unsaved: "Discard
            // changes?", the builder's one confirm (KEYBOARD §2.5).
            BuildPress::CloseBuilder => {
                if state.lobby.builder().dirty() && !super::decksave::leaving_saves(state) {
                    if !state.confirm_leave {
                        state.confirm_leave = true;
                    }
                } else {
                    crate::buildui::draft::save_on_leaving(state, prefs, mailbox);
                    leave_the_builder(state, mailbox);
                }
            }
            BuildPress::KeepEditing => {
                if state.confirm_leave {
                    state.confirm_leave = false;
                }
            }
            BuildPress::DiscardAndLeave => {
                let editing = state.lobby.builder().editing().map(str::to_owned);
                if editing.is_none() && !prefs.all().deck_card_favourites_for("new").is_empty() {
                    prefs.edit().remove_deck_card_favourites("new");
                }
                state.drafts.forget(&[editing.as_deref()]);
                // Discarded is discarded: leaving must not save it after all.
                let visit = state.lobby.builder().visit();
                state.deck_saves.withdraw(visit);
                state.lobby.builder_mut().discard_edits();
                leave_the_builder(state, mailbox);
            }
            // The button skips the wait and stands in the same line as every
            // other save, so it is also what retries a failed one.
            BuildPress::SaveDeck => {
                if super::decksave::can_save(state) {
                    let old_key = state.lobby.builder().editing().unwrap_or("new").to_owned();
                    state.build.save = crate::buildui::SaveState::Saving;
                    state.lobby.tell(Phrase::SavingDeck, &[]);
                    super::decksave::auto_save_deck(state, mailbox);
                    if let Some(new_id) = state.lobby.builder().editing()
                        && new_id != old_key
                    {
                        super::decksave::carry_deck_prefs(prefs, &old_key, new_id);
                    }
                    if state.offline.is_some() || state.central_without_gateway() {
                        state.lobby.tell(Phrase::DeckSaved, &[]);
                    }
                }
            }
            BuildPress::FocusBuild(field) => {
                if field == BuildField::Search && state.build.board.active {
                    state.build.board.tray = true;
                }
                let deck = state.lobby.builder_mut();
                // A tap in the search box shuts the builder and takes the
                // caret, which is the way back out of it — the same rule the
                // zone browser's box follows.
                if matches!(field, BuildField::Search | BuildField::ListSearch) {
                    deck.close_panel();
                }
                deck.focus_on(field);
                #[cfg(any(target_os = "android", target_os = "ios"))]
                {
                    state.ime_request = Some(Press::Build(self));
                }
                crate::buildui::move_nav(state, crate::buildui::Nav::Field);
            }
            BuildPress::Rename => {
                // The name selected whole, as an OS rename has it: typing
                // replaces it, an arrow keeps it.
                state.lobby.builder_mut().focus_on(BuildField::Name);
                state
                    .lobby
                    .builder_mut()
                    .edit_buffer(BuildField::Name, crate::buildui::select_all);
                crate::buildui::move_nav(state, crate::buildui::Nav::Field);
            }
            BuildPress::FinishRename => {
                state.lobby.builder_mut().focus_on(BuildField::Search);
                crate::buildui::move_nav(state, crate::buildui::Nav::Idle);
                if (!state.gateway.is_empty() && state.lobby.token().is_some())
                    || state.offline.is_some()
                    || state.central_without_gateway()
                {
                    super::decksave::auto_save_deck(state, mailbox);
                }
            }
            BuildPress::DeleteBuildDeck => {
                state.build.menu = None;
                if state.lobby.builder().editing().is_some() || state.deck_save_out() {
                    state.confirmation = Some(confirm::Destructive::DeleteBuildDeck(
                        state.lobby.builder().editing().map(str::to_owned),
                    ));
                }
            }
            BuildPress::SetPoolView(view) => {
                if state.build.pool_view != view {
                    state.build.pool_view = view;
                    scrolled.set(List::Pool, 0.0);
                }
            }
            BuildPress::TogglePoolGrouped => {
                state.build.pool_grouped = !state.build.pool_grouped;
                state.build.pool_collapsed.clear();
                scrolled.set(List::Pool, 0.0);
            }
            BuildPress::TogglePoolSection(key) => {
                let folded = &mut state.build.pool_collapsed;
                if let Some(at) = folded.iter().position(|k| *k == key) {
                    folded.remove(at);
                } else {
                    folded.push(key);
                }
            }
            BuildPress::ToggleCardFavDeck(slot) => {
                let deck_key = state.lobby.builder().editing().unwrap_or("new").to_owned();
                if let Some(name) = state
                    .lobby
                    .builder()
                    .card(slot)
                    .map(|c| c.english_name.clone())
                {
                    prefs.edit().toggle_deck_card_favourite(&deck_key, &name);
                }
            }
            BuildPress::ToggleCardFavGlobal(slot) => {
                if let Some(name) = state
                    .lobby
                    .builder()
                    .card(slot)
                    .map(|c| c.english_name.clone())
                {
                    prefs.edit().toggle_card_favourite(&name);
                }
            }
            BuildPress::ToggleFilterFavDeck => {
                state.build.fav_deck = !state.build.fav_deck;
                scrolled.set(List::Pool, 0.0);
            }
            BuildPress::ToggleFilterFavGlobal => {
                state.build.fav_global = !state.build.fav_global;
                scrolled.set(List::Pool, 0.0);
            }
            BuildPress::PickRowPrint(at) => {
                scrolled.set(List::PickerPanel, 0.0);
                state.build.window_back = false;
                let zone = state.lobby.builder().zone();
                let request = state.lobby.builder_mut().open_row_picker(at, zone);
                dispatch(state, mailbox, request);
            }
            BuildPress::PickCommanderPrint(slot) => {
                scrolled.set(List::PickerPanel, 0.0);
                state.build.window_back = false;
                let request = if let Some(at) = state.lobby.builder().commander_row(slot) {
                    state.lobby.builder_mut().open_row_picker(at, Zone::Main)
                } else {
                    state.lobby.builder_mut().open_picker(slot, Zone::Main)
                };
                dispatch(state, mailbox, request);
            }
            BuildPress::PickPrint(slot) => {
                scrolled.set(List::PickerPanel, 0.0);
                state.build.window_back = false;
                let zone = state.lobby.builder().zone();
                let request = state.lobby.builder_mut().open_picker(slot, zone);
                dispatch(state, mailbox, request);
            }
            BuildPress::PickerStep(by) => {
                state.lobby.builder_mut().picker_close_sets();
                state.lobby.builder_mut().picker_step(by);
            }
            BuildPress::PickerGo(at) => state.lobby.builder_mut().picker_go(at),
            BuildPress::PickerLang(which) => {
                // The list the index came from is the one being read here, so
                // a stale index simply selects nothing rather than panicking.
                let lang = which.and_then(|i| {
                    state
                        .lobby
                        .builder()
                        .picker()
                        .and_then(|p| p.langs().get(i).cloned())
                });
                state.lobby.builder_mut().picker_set_lang(lang.as_deref());
            }
            BuildPress::PickerRefresh => {
                let request = state.lobby.builder_mut().refresh_printings();
                let card = state
                    .lobby
                    .builder()
                    .picker()
                    .and_then(|p| state.lobby.builder().card(p.slot()))
                    .cloned();
                if request.is_some()
                    && !cfg!(test)
                    && let Some(card) = card.filter(|c| uuid::Uuid::parse_str(&c.oracle_id).is_ok())
                {
                    let fallback = state
                        .lobby
                        .builder()
                        .picker()
                        .map_or_default(|p| p.all_printings().to_vec());
                    super::print_catalog::fetch(
                        card.index,
                        &card.oracle_id,
                        fallback,
                        state.gateway_epoch,
                        mailbox,
                    );
                } else {
                    dispatch(state, mailbox, request);
                }
            }
            BuildPress::PickerForceFinish => state.lobby.builder_mut().picker_force_finish(),
            BuildPress::PickerSet(at) => state.lobby.builder_mut().picker_set_set(at),
            BuildPress::PickerCircles(pair) => state.lobby.builder_mut().picker_set_circles(pair),
            BuildPress::PickerFinish(finish) => state.lobby.builder_mut().picker_set_finish(finish),
            BuildPress::PickerConfirm => {
                if !state.lobby.room_confirm_print() && !state.lobby.builder_mut().picker_confirm()
                {
                    state.lobby.tell_refusal(Phrase::NoRoomForCopy, &[]);
                }
            }
            BuildPress::PickerClose => {
                state.build.window_back = false;
                state.lobby.room_close_print();
            }
            BuildPress::AddRow(at) => {
                let zone = state.lobby.builder().zone();
                if let Some(entry) = state.lobby.builder().entries(zone).get(at).cloned()
                    && !state
                        .lobby
                        .builder_mut()
                        .add_print(entry.slot, zone, entry.print)
                {
                    state.lobby.tell_refusal(Phrase::NoRoomForCopy, &[]);
                }
            }
            BuildPress::RemoveRow(at) => {
                let zone = state.lobby.builder().zone();
                state.lobby.builder_mut().remove_at(at, zone);
            }
            BuildPress::MoveRow(at) => {
                let from = state.lobby.builder().zone();
                let to = match from {
                    Zone::Main => Zone::Side,
                    Zone::Side => Zone::Main,
                };
                state.lobby.builder_mut().move_entry(at, from, to);
            }
            BuildPress::ChooseCommander(partner) => {
                if state.build.board.active {
                    state.build.board.tray = true;
                }
                state.commander_pick = Some(partner);
                if state.build.pane != Pane::Pool {
                    state.build.pane = Pane::Pool;
                }
                state.lobby.builder_mut().clear_filters();
                if !partner {
                    state.lobby.builder_mut().set_text("is:commander");
                }
                state.lobby.builder_mut().focus_on(BuildField::Search);
                crate::buildui::move_nav(state, crate::buildui::Nav::Field);
                scrolled.set(List::Pool, 0.0);
            }
            BuildPress::CancelCommanderPick => {
                state.commander_pick = None;
                state.lobby.builder_mut().set_text("");
            }
            BuildPress::SetCommander(slot) | BuildPress::AddPartner(slot) => {
                let accepted = if matches!(self, BuildPress::AddPartner(_)) {
                    state.lobby.builder_mut().add_partner(slot)
                } else {
                    state.lobby.builder_mut().set_commander(slot)
                };
                if accepted {
                    if state.build.board.active {
                        state.build.board.arriving = Some((slot, Zone::Main));
                    }
                    state.commander_pick = None;
                    if state.build.pane == Pane::Pool {
                        state.build.pane = Pane::Deck;
                    }
                    state.lobby.builder_mut().set_text("");
                }
            }
            BuildPress::RemoveCommander(slot) => state.lobby.builder_mut().remove_commander(slot),
            BuildPress::ClearCommander => state.lobby.builder_mut().clear_commander(),
            BuildPress::ToggleColor(color) => state.lobby.builder_mut().toggle_color(color),
            BuildPress::SetKind(kind) => {
                let builder = state.lobby.builder_mut();
                // A second tap on the open chip is how it is closed again;
                // without it a filter can only be dropped from "Clear".
                let same = builder.kind() == kind;
                builder.set_kind(if same { None } else { kind });
            }
            // A second press on the chosen value drops it, as a type chip's does.
            BuildPress::SetCmc(cmc) => {
                let builder = state.lobby.builder_mut();
                let same = builder.cmc() == Some(cmc);
                builder.set_cmc(if same { None } else { Some(cmc) });
            }
            BuildPress::ClearCmc => state.lobby.builder_mut().set_cmc(None),
            BuildPress::SetRarity(rarity) => {
                state.lobby.builder_mut().set_rarity(rarity);
                scrolled.set(List::Pool, 0.0);
            }
            BuildPress::SetOffer(offer) => {
                state.lobby.builder_mut().set_offer(offer);
                scrolled.set(List::Pool, 0.0);
            }
            BuildPress::Replace(slot) => replace(state, scrolled, slot),
            BuildPress::ReplaceTake(slot) => replace_take(state, scrolled, slot),
            BuildPress::ReplaceUndo => replace_undo(state, scrolled),
            BuildPress::ReplaceClear => {
                scrolled.set(List::Replace, 0.0);
                state.lobby.builder_mut().edit_buffer(
                    BuildField::ReplaceSearch,
                    baylee_client_core::textbuf::TextBuffer::clear,
                );
            }
            BuildPress::ReplaceClose => replace_close(state),
            BuildPress::ShowWaiting(only) => {
                state.lobby.builder_mut().show_only_waiting(only);
                scrolled.set(List::Deck, 0.0);
            }
            BuildPress::CycleSort => {
                state.lobby.builder_mut().cycle_sort_dir();
                scrolled.set(List::Pool, 0.0);
            }
            BuildPress::ToggleSortMenu => {
                state.build.menu = if state.build.menu == Some(BuildMenu::Sort) {
                    None
                } else {
                    Some(BuildMenu::Sort)
                };
            }
            BuildPress::SelectSort(sort) => {
                state.lobby.builder_mut().set_sort(sort);
                scrolled.set(List::Pool, 0.0);
            }
            BuildPress::SaveFormatVariant => {
                if (state.offline.is_some() || state.central_without_gateway())
                    && state
                        .lobby
                        .builder()
                        .editing()
                        .is_none_or(|id| id.starts_with("builtin:"))
                {
                    let old_key = state.lobby.builder().editing().unwrap_or("new").to_owned();
                    super::decksave::auto_save_deck(state, mailbox);
                    if let Some(new_id) = state.lobby.builder().editing()
                        && new_id != old_key
                    {
                        super::decksave::carry_deck_prefs(prefs, &old_key, new_id);
                    }
                }
                let deck_key = state.lobby.builder().editing().unwrap_or("new").to_owned();
                let draft = baylee_client_core::prefs::DeckFormatVariant::from_editor(
                    state.lobby.builder(),
                );
                prefs.edit().capture_deck_variant(&deck_key, draft);
            }
            BuildPress::LoadFormatVariant(at) => {
                let deck_key = state.lobby.builder().editing().unwrap_or("new").to_owned();
                if let Some(variant) = prefs.all().variants_for_deck(&deck_key).get(at).cloned() {
                    state.lobby.builder_mut().apply_variant(&variant);
                    if let Some(banlist_id) = variant.banlist_id
                        && state.lobby.token().is_some()
                    {
                        dispatch(
                            state,
                            mailbox,
                            Some(LobbyRequest::LoadBanlist {
                                id: banlist_id,
                                into: ListFor::Deck,
                            }),
                        );
                    }
                    if (!state.gateway.is_empty() && state.lobby.token().is_some())
                        || state.offline.is_some()
                        || state.central_without_gateway()
                    {
                        super::decksave::auto_save_deck(state, mailbox);
                    }
                }
            }
            BuildPress::DeleteFormatVariant(at) => {
                let deck_key = state.lobby.builder().editing().unwrap_or("new").to_owned();
                prefs.edit().remove_deck_variant(&deck_key, at);
            }
            BuildPress::ClearFilters => {
                state.build.fav_deck = false;
                state.build.fav_global = false;
                state.lobby.builder_mut().clear_filters();
            }
            BuildPress::ClearDeck => {
                state.build.menu = None;
                state.confirmation = Some(confirm::Destructive::Clear(
                    state.lobby.builder().editing().map(str::to_owned),
                ));
            }
            BuildPress::SetPane(pane) => {
                if state.build.pane != pane {
                    state.build.pane = pane;
                }
            }
            BuildPress::SetTab(tab) => {
                if state.build.tab != tab {
                    state.build.tab = tab;
                }
                if let Some(zone) = state.build.zone()
                    && state.lobby.builder().zone() != zone
                {
                    state.lobby.builder_mut().set_zone(zone);
                    scrolled.set(List::Deck, 0.0);
                }
            }
            BuildPress::SetGrouping(grouping) => {
                if state.build.grouping != grouping {
                    state.build.grouping = grouping;
                    state.build.collapsed.clear();
                }
            }
            BuildPress::ToggleSection(key) => {
                let folded = &mut state.build.collapsed;
                if let Some(at) = folded.iter().position(|k| *k == key) {
                    folded.remove(at);
                } else {
                    folded.push(key);
                }
            }
            BuildPress::CollapseAll => {
                let deck = state.lobby.builder();
                let zone = state.build.zone().unwrap_or_else(|| deck.zone());
                let keys: Vec<_> = deck
                    .sections(zone, state.build.grouping)
                    .into_iter()
                    .map(|s| s.key)
                    .collect();
                let all =
                    !keys.is_empty() && keys.iter().all(|k| state.build.collapsed.contains(k));
                state.build.collapsed = if all { Vec::new() } else { keys };
            }
            BuildPress::AddFromPool(slot, other) => {
                let zone = super::editing::target(state, other);
                super::editing::add_pool_card(state, mailbox, slot, zone);
            }
            BuildPress::RemoveAll(at) => {
                let zone = state.lobby.builder().zone();
                // The copies the row shows: the one that leads the deck is
                // not among them and leaves with its role.
                for _ in 0..state.lobby.builder().listed(at, zone) {
                    state.lobby.builder_mut().remove_at(at, zone);
                }
            }
            BuildPress::ToggleHeaderMenu => {
                let deck = state.lobby.builder();
                let has_cards =
                    !deck.entries(Zone::Main).is_empty() || !deck.entries(Zone::Side).is_empty();
                let can_delete = deck.editing().is_some() || state.deck_save_out();
                state.build.menu =
                    if state.build.menu == Some(BuildMenu::Header) || (!has_cards && !can_delete) {
                        None
                    } else {
                        Some(BuildMenu::Header)
                    };
            }
            BuildPress::ToggleMoreMenu => {
                let open = state.build.menu == Some(BuildMenu::Header);
                state.build.menu = (!open).then_some(BuildMenu::Header);
            }
            BuildPress::ToggleGroupingMenu => {
                state.build.menu = if state.build.menu == Some(BuildMenu::Grouping) {
                    None
                } else {
                    Some(BuildMenu::Grouping)
                };
            }
            BuildPress::PoolMenu(slot) => {
                state.build.menu = if state.build.menu == Some(BuildMenu::Pool(slot)) {
                    None
                } else {
                    Some(BuildMenu::Pool(slot))
                };
            }
            BuildPress::DeckMenu(at) => {
                state.build.menu = if state.build.menu == Some(BuildMenu::Deck(at)) {
                    None
                } else {
                    Some(BuildMenu::Deck(at))
                };
            }
            BuildPress::CloseMenu => {
                if state.build.menu.is_some() {
                    state.build.menu = None;
                }
            }
            BuildPress::ToggleRail => {
                state.build.rail = !state.build.rail;
                if state.build.rail {
                    state.build.syntax = false;
                    super::assistant::search::close(state);
                }
            }
            BuildPress::ToggleSyntax => {
                state.build.syntax = !state.build.syntax;
                if state.build.syntax {
                    state.build.rail = false;
                    state.lobby.builder_mut().close_panel();
                    super::assistant::search::close(state);
                }
            }
            BuildPress::InsertSyntax(at) => {
                if let Some((example, _)) = crate::buildui::pool::SYNTAX.get(at) {
                    let deck = state.lobby.builder_mut();
                    deck.close_panel();
                    deck.focus_on(BuildField::Search);
                    deck.edit_buffer(BuildField::Search, |buffer| {
                        let text = buffer.text();
                        let room = !text.is_empty() && !text.ends_with(' ');
                        buffer.insert(&if room {
                            format!(" {example}")
                        } else {
                            (*example).to_string()
                        });
                    });
                    scrolled.set(List::Pool, 0.0);
                }
                state.build.syntax = false;
                crate::buildui::move_nav(state, crate::buildui::Nav::Field);
            }
            BuildPress::SetLit(lit) => {
                if state.build.lit != lit {
                    state.build.lit = lit;
                }
            }
            BuildPress::StatsTurn(turn) => state.build.stats_turn = turn.clamp(1, 10),
            BuildPress::ObservedPage(page) => state.build.observed_page = page,
            BuildPress::DrawSeven => {
                let state = &mut **state;
                std::sync::Arc::make_mut(&mut state.build.hand_sim)
                    .start(state.lobby.builder(), crate::host::fresh_seed());
                state.build.reveal_hand = true;
            }
            BuildPress::SampleMulligan => {
                let state = &mut **state;
                std::sync::Arc::make_mut(&mut state.build.hand_sim)
                    .mulligan(state.lobby.builder(), crate::host::fresh_seed());
                state.build.reveal_hand = true;
            }
            BuildPress::SampleBottom(index) => {
                std::sync::Arc::make_mut(&mut state.build.hand_sim).toggle_bottom(index);
            }
            BuildPress::SampleKeep => std::sync::Arc::make_mut(&mut state.build.hand_sim).keep(),
            BuildPress::SampleDraw => std::sync::Arc::make_mut(&mut state.build.hand_sim).draw(),
            BuildPress::SampleStatistics => {
                let state = &mut **state;
                std::sync::Arc::make_mut(&mut state.build.hand_sim).measure(state.lobby.builder());
            }
            BuildPress::ListChoose(None) => state.lobby.builder_mut().set_list(None),
            BuildPress::ListChoose(Some(at)) => {
                let id = state.lobby.builder().lists().get(at).map(|r| r.id.clone());
                let request = id.map(|id| LobbyRequest::LoadBanlist {
                    id,
                    into: ListFor::Deck,
                });
                dispatch(state, mailbox, request);
            }
            BuildPress::ListNew => {
                let name = Phrase::ListNewName.text(state.lobby.lang());
                state.lobby.builder_mut().open_new_list(name);
                crate::buildui::move_nav(state, crate::buildui::Nav::Field);
            }
            BuildPress::ListOpen(at) => {
                let id = state.lobby.builder().lists().get(at).map(|r| r.id.clone());
                let request = id.map(|id| LobbyRequest::LoadBanlist {
                    id,
                    into: ListFor::Editor,
                });
                dispatch(state, mailbox, request);
            }
            BuildPress::ListCopyOf(at) => {
                let lang = state.lobby.lang();
                let deck = state.lobby.builder();
                let request = deck.lists().get(at).map(|row| {
                    let name = deck.list_name(row, lang);
                    LobbyRequest::CopyBanlist {
                        id: row.id.clone(),
                        name: Phrase::ListCopyName.fill(lang, &[&name]),
                        format: row.format.clone(),
                    }
                });
                dispatch(state, mailbox, request);
            }
            BuildPress::ListFormat(at) => {
                let chosen = state.lobby.builder().format_choices().get(at).cloned();
                if let Some(format) = chosen {
                    state
                        .lobby
                        .builder_mut()
                        .edit_list(|list, _| list.set_format(&format));
                }
            }
            BuildPress::ListPut(slot, status) => {
                state.lobby.builder_mut().edit_list(|list, pool| {
                    if let Some(card) = pool.get(slot) {
                        list.put(card, Some(status));
                    }
                });
            }
            BuildPress::ListCycle(at) => {
                state
                    .lobby
                    .builder_mut()
                    .edit_list(|list, _| list.cycle(at));
            }
            BuildPress::ListRemove(at) => {
                state
                    .lobby
                    .builder_mut()
                    .edit_list(|list, _| list.remove(at));
            }
            BuildPress::ListSave => {
                let request = state
                    .lobby
                    .builder()
                    .list_editor()
                    .and_then(baylee_client_core::banlist::ListEditor::save);
                dispatch(state, mailbox, request);
            }
            BuildPress::ListDelete => {
                let id = state
                    .lobby
                    .builder()
                    .list_editor()
                    .and_then(|list| list.id().map(str::to_owned));
                dispatch(
                    state,
                    mailbox,
                    id.map(|id| LobbyRequest::DeleteBanlist { id }),
                );
            }
            BuildPress::ListClose => state.lobby.builder_mut().close_list(),
            BuildPress::OpenCheck => {
                state.build.check_sheet = true;
                if state.lobby.token().is_some() {
                    dispatch(state, mailbox, Some(LobbyRequest::ListBanlists));
                }
            }
            BuildPress::CloseCheck => {
                if state.build.check_sheet {
                    state.build.check_sheet = false;
                }
            }
            BuildPress::SetFormat(at) => {
                let chosen = state.lobby.builder().format_choices().get(at).cloned();
                if let Some(format) = chosen {
                    state.lobby.builder_mut().set_format(&format);
                }
            }
            BuildPress::CheckCard(slot) => {
                state.build.check_sheet = false;
                state.build.window_back = false;
                let request = state.lobby.builder_mut().inspect(slot);
                dispatch(state, mailbox, request);
            }
            BuildPress::OpenStatsSheet => state.build.stats_sheet = true,
            BuildPress::CloseStatsSheet => {
                if state.build.stats_sheet {
                    state.build.stats_sheet = false;
                }
            }
            BuildPress::Inspect(slot) => {
                scrolled.set(List::PickerPanel, 0.0);
                state.build.window_back = false;
                let request = state.lobby.builder_mut().inspect(slot);
                dispatch(state, mailbox, request);
            }
            BuildPress::InspectRow(at) => {
                scrolled.set(List::PickerPanel, 0.0);
                state.build.window_back = false;
                let zone = state.lobby.builder().zone();
                let request = state.lobby.builder_mut().inspect_row(at, zone);
                dispatch(state, mailbox, request);
            }
            BuildPress::InspectCommander(slot) => {
                scrolled.set(List::PickerPanel, 0.0);
                state.build.window_back = false;
                let deck = state.lobby.builder_mut();
                let request = match deck.commander_row(slot) {
                    Some(at) => deck.inspect_row(at, Zone::Main),
                    None => deck.inspect(slot),
                };
                dispatch(state, mailbox, request);
            }
            BuildPress::WindowAdd(zone) => {
                if !state.lobby.builder_mut().window_add(zone) {
                    state.lobby.tell_refusal(Phrase::NoRoomForCopy, &[]);
                }
            }
            BuildPress::WindowStep(zone, more) => {
                if !state.lobby.builder_mut().window_step(zone, more) && more {
                    state.lobby.tell_refusal(Phrase::NoRoomForCopy, &[]);
                }
            }
            BuildPress::WindowFlip => state.build.window_back = !state.build.window_back,
            BuildPress::ToggleFilterPanel => {
                state.lobby.builder_mut().toggle_panel();
                if state.lobby.builder().pool_panel().is_some() {
                    state.build.syntax = false;
                    super::assistant::search::close(state);
                }
            }
            BuildPress::CloseFilterPanel => state.lobby.builder_mut().close_panel(),
            BuildPress::ToggleHideInDeck => {
                state.lobby.builder_mut().toggle_hide_in_deck();
                scrolled.set(List::Pool, 0.0);
            }
            BuildPress::ToggleHideInSideboard => {
                state.lobby.builder_mut().toggle_hide_in_sideboard();
                scrolled.set(List::Pool, 0.0);
            }
            BuildPress::AskSellTowerCard(slot) => {
                if matches!(
                    crate::buildui::tower_sell_status(state, slot),
                    crate::buildui::TowerSellStatus::Sellable { busy: false, .. }
                ) {
                    state.build.menu = None;
                    state.build.confirm_sell = Some(slot);
                }
            }
            BuildPress::ConfirmSellTowerCard | BuildPress::CancelSellTowerCard => {
                state.build.confirm_sell = None;
            }
        }
    }
}

/// Enter or Space on a focused builder control does what a press on it
/// does (`docs/client/shell.md`): the Tab walk reaches every control, and this
/// is how the keyboard then uses one. Not on the search, the name, or a
/// list (their keys are `editing::builder_keys`'), not on the card sheet
/// (whose Enter is Add), never on a disabled control.
#[allow(clippy::too_many_arguments)] // a Bevy system: every one is an injection
pub(super) fn activate_focused(
    mut keys: MessageReader<KeyboardInput>,
    focus: Option<Res<bevy::input_focus::InputFocus>>,
    stops: Query<(
        &crate::shellkit::focus::Stop,
        &Press,
        Has<crate::shellkit::controls::Disabled>,
    )>,
    mut state: ResMut<LobbyState>,
    mut prefs: ResMut<crate::prefs::Prefs>,
    mut scrolled: ResMut<Scrolled>,
    mailbox: Res<Mailbox>,
    mut settings: Option<ResMut<crate::settings::ClientSettings>>,
    holds: Option<Res<crate::shellkit::KitHolds>>,
) {
    let pressed = keys.read().any(|k| {
        k.state.is_pressed() && !k.repeat && matches!(k.logical_key, Key::Enter | Key::Space)
    });
    if !pressed
        || !matches!(state.lobby.screen(), Screen::Build)
        || holds.is_some_and(|h| h.0)
        || state.lobby.builder().inspecting().is_some()
    {
        return;
    }
    let Some(entity) = focus
        .as_deref()
        .and_then(bevy::input_focus::InputFocus::get)
    else {
        return;
    };
    let Ok((stop, &press, disabled)) = stops.get(entity) else {
        return;
    };
    let ours = stop.table == crate::buildui::BUILDER || stop.table == crate::buildui::BUILDER_SHEET;
    let typed = matches!(
        stop.id,
        "search" | "pool" | "deck" | "deck-search" | "tray-cards" | "board-cards"
    ) || (stop.id == "title" && state.build.nav == crate::buildui::Nav::Field);
    if !ours || typed || disabled {
        return;
    }
    let cx = Cx {
        state: &mut state,
        prefs: &mut prefs,
        scrolled: &mut scrolled,
        mailbox: &mailbox,
        settings: &mut settings,
    };
    match press {
        Press::Build(press) => press.handle(cx),
        Press::Library(press) => press.handle(cx),
        Press::Settings(press) => press.handle(cx),
        Press::Header(press) => press.handle(cx),
        Press::Shared(press) => press.handle(cx),
        _ => {}
    }
}

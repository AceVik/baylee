//! Desktop field gestures share the same buffer used by the browser input.
#[allow(clippy::wildcard_imports)]
use super::*;
use crate::buildui::Nav;

pub(super) struct Paste {
    field: BuildField,
    epoch: u64,
    read: bevy::clipboard::ClipboardRead,
}

/// A paste into a sign-in or table field that the clipboard has not
/// answered yet. It lands only in the field it was asked for, and only while
/// the caret has not been placed again since.
pub(super) struct FormPaste {
    pub(super) field: Field,
    pub(super) epoch: u64,
    pub(super) read: bevy::clipboard::ClipboardRead,
}

/// Lands a paste the clipboard has now answered, if it has. Touches the
/// lobby only when there is text to land, so a quiet frame marks nothing
/// changed.
pub(super) fn land_form_paste(state: &mut ResMut<LobbyState>, paste: &mut Option<FormPaste>) {
    let Some(answer) = paste.as_mut().and_then(|p| p.read.poll_result()) else {
        return;
    };
    let Some(FormPaste { field, epoch, .. }) = paste.take() else {
        return;
    };
    if let Ok(text) = answer
        && state.lobby.focus() == field
        && state.lobby.focus_epoch() == epoch
        && state.lobby.typing_here()
    {
        // `insert` drops the line breaks a copied key brings along.
        state.lobby.insert(&text);
    }
}

/// The builder's keys (`docs/client/editor.md`): typing into the box that has
/// the caret, or walking a list; Esc closes the innermost thing or clears
/// the search and never leaves the builder. Save, Import, Export, `/` and
/// Back are the shell keymap's (`shortcuts::press_for`), and Tab is the
/// kit's walker; neither is read here.
#[allow(clippy::too_many_lines)] // one batch of keys, each by where the keyboard is
pub(super) fn builder_keys(
    keys: &mut MessageReader<KeyboardInput>,
    codes: &ButtonInput<KeyCode>,
    state: &mut ResMut<LobbyState>,
    scrolled: &mut Scrolled,
    mut clipboard: Option<&mut bevy::clipboard::Clipboard>,
    paste: &mut Option<Paste>,
    mailbox: &super::Mailbox,
) {
    // Tower card-sale confirmation stands above the card window (`SHEET + 3`),
    // so Esc dismisses only the confirmation sheet and keys never bleed through.
    let picking = state.lobby.builder().picker().is_some();
    if (state.build.confirm_sell.is_some() || picking) && codes.just_pressed(KeyCode::Escape) {
        escape_key(state, scrolled);
        keys.clear();
        return;
    }
    if state.build.confirm_sell.is_some() {
        keys.clear();
        return;
    }
    if picking {
        if crate::buildui::reader::room_slot(state).is_some() {
            if codes.just_pressed(KeyCode::KeyF) {
                state.build.window_back = !state.build.window_back;
            }
            keys.clear();
            return;
        }
        let searching = state
            .lobby
            .builder()
            .picker()
            .is_some_and(baylee_client_core::deckbuilder::Picker::set_open);
        if searching
            && (codes.just_pressed(KeyCode::ArrowDown) || codes.just_pressed(KeyCode::ArrowUp))
        {
            state
                .lobby
                .builder_mut()
                .picker_move_set(codes.just_pressed(KeyCode::ArrowDown));
            keys.clear();
            return;
        }
        if searching && codes.just_pressed(KeyCode::Enter) {
            state.lobby.builder_mut().picker_choose_set();
            keys.clear();
            return;
        }
        if !searching {
            window_keys(keys, codes, state, mailbox);
            return;
        }
    }
    let typing = state.build.nav == Nav::Field;
    let field = state.lobby.builder().focus();
    let epoch = state.lobby.builder().focus_epoch();
    // The assistant's prompt holds still while its job runs (`Esc` calls it
    // off, before this).
    if field == BuildField::Assist
        && state
            .assist
            .core
            .running(baylee_client_core::assistant::Task::Search)
    {
        return;
    }
    let pasted = paste
        .as_mut()
        .and_then(|p| p.read.poll_result().map(|r| (p.field, p.epoch, r)));
    if pasted.is_some() {
        *paste = None;
    }
    let pasted =
        pasted.and_then(|(f, e, r)| (f == field && e == epoch).then_some(r.ok()).flatten());
    if keys.is_empty() && pasted.is_none() {
        return;
    }
    if let Some(text) = pasted
        && typing
    {
        state
            .lobby
            .builder_mut()
            .edit_buffer(field, |buffer| buffer.insert(&text));
    }
    if state.lobby.builder().panel().is_some()
        && matches!(field, BuildField::Search | BuildField::ListSearch)
        && typing
    {
        // The filter builder holds the search's words while it is open; Esc
        // still closes it.
        if codes.just_pressed(KeyCode::Escape) {
            escape(state, scrolled);
        }
        keys.clear();
        return;
    }
    let pressed: Vec<KeyboardInput> = keys
        .read()
        .filter(|k| k.state.is_pressed())
        .cloned()
        .collect();
    for key in pressed {
        if key.logical_key == Key::Escape {
            if !key.repeat {
                escape(state, scrolled);
            }
            continue;
        }
        // Renaming the deck is the builder's; a dialog over it keeps its keys.
        if key.key_code == KeyCode::F2
            && !state.lobby.builder().adventure()
            && state.lobby.builder().transfer().is_none()
        {
            state.lobby.builder_mut().focus_on(BuildField::Name);
            state
                .lobby
                .builder_mut()
                .edit_buffer(BuildField::Name, crate::buildui::select_all);
            crate::buildui::move_nav(state, Nav::Field);
            continue;
        }
        // The list editor stands over the sheet that opened it, and its boxes
        // are the ones with the caret.
        let in_a_list = state.lobby.builder().list_editor().is_some();
        if (state.build.covered() && !in_a_list) || state.confirm_leave {
            continue;
        }
        if state.lobby.builder().replacing().is_some() {
            // The sheet stands over both lists, and its box has the caret.
            if state.build.nav == Nav::Field {
                type_key(
                    state,
                    codes,
                    scrolled,
                    clipboard.as_deref_mut(),
                    paste,
                    &key,
                    mailbox,
                );
            }
            continue;
        }
        if !in_a_list && crate::buildui::board::key_press(state, codes, &key, mailbox) {
            continue;
        }
        match state.build.nav {
            Nav::Field => type_key(
                state,
                codes,
                scrolled,
                clipboard.as_deref_mut(),
                paste,
                &key,
                mailbox,
            ),
            Nav::Pool(at) => pool_key(state, codes, &key, at, mailbox),
            Nav::Deck(at) => deck_key(state, codes, &key, at, mailbox),
            Nav::Idle => {}
        }
    }
}

/// What is open in the builder, the innermost first.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Open {
    Menu,
    LeaveQuestion,
    Replace,
    Card,
    /// The list's own filters, over the list.
    ListPanel,
    List,
    Check,
    Stats,
    Syntax,
    Rail,
    Panel,
    Renaming,
    /// Words in the search.
    Search,
    Find,
    Tray,
}

pub(super) fn innermost(state: &LobbyState) -> Option<Open> {
    let deck = state.lobby.builder();
    let (list, panel) = (deck.list_editor().is_some(), deck.panel().is_some());
    let renaming = state.build.nav == Nav::Field && deck.focus() == BuildField::Name;
    [
        (state.build.menu.is_some(), Open::Menu),
        (state.confirm_leave, Open::LeaveQuestion),
        (deck.replacing().is_some(), Open::Replace),
        (deck.inspecting().is_some(), Open::Card),
        // The gear first, as on the pool: the list stays open behind it.
        (list && panel, Open::ListPanel),
        (list, Open::List),
        (state.build.check_sheet, Open::Check),
        (state.build.stats_sheet, Open::Stats),
        (state.build.syntax, Open::Syntax),
        (state.build.rail, Open::Rail),
        (panel, Open::Panel),
        (renaming, Open::Renaming),
        (
            state.build.board.active && state.build.board.tray,
            Open::Tray,
        ),
        (
            state.build.board.active
                && (deck.focus() == BuildField::DeckSearch && state.build.nav == Nav::Field
                    || !deck.buffer(BuildField::DeckSearch).text().is_empty()),
            Open::Find,
        ),
        (!deck.text().is_empty(), Open::Search),
    ]
    .into_iter()
    .find_map(|(open, what)| open.then_some(what))
}

/// Esc in the builder and in the windows that stand over it, the card sale's
/// question and the printing picker.
pub(super) fn escape_key(state: &mut ResMut<LobbyState>, scrolled: &mut Scrolled) {
    if state.build.confirm_sell.is_some() {
        state.build.confirm_sell = None;
        return;
    }
    let Some(picker) = state.lobby.builder().picker() else {
        escape(state, scrolled);
        return;
    };
    if picker.set_open() && crate::buildui::reader::room_slot(state).is_none() {
        state.lobby.builder_mut().picker_close_sets();
    } else {
        state.lobby.room_close_print();
    }
}

/// Esc in the builder (`docs/client/editor.md`): the innermost thing that
/// is open closes, else a renaming ends, else the search clears — and with
/// nothing left, nothing: Esc never leaves the builder.
fn escape(state: &mut ResMut<LobbyState>, scrolled: &mut Scrolled) {
    match innermost(state) {
        Some(Open::Menu) => state.build.menu = None,
        Some(Open::LeaveQuestion) => state.confirm_leave = false,
        Some(Open::Replace) => super::build_press::replace_close(state),
        Some(Open::Card) => state.lobby.builder_mut().stop_inspecting(),
        Some(Open::ListPanel | Open::Panel) => state.lobby.builder_mut().close_panel(),
        Some(Open::List) => state.lobby.builder_mut().close_list(),
        Some(Open::Check) => state.build.check_sheet = false,
        Some(Open::Stats) => state.build.stats_sheet = false,
        Some(Open::Syntax) => state.build.syntax = false,
        Some(Open::Rail) => state.build.rail = false,
        Some(Open::Renaming) => {
            state.lobby.builder_mut().focus_on(BuildField::Search);
            crate::buildui::move_nav(state, Nav::Idle);
        }
        Some(Open::Tray) => {
            crate::buildui::board::act(state, crate::buildui::board::Action::Tray);
        }
        Some(Open::Find) => {
            state.lobby.builder_mut().edit_buffer(
                BuildField::DeckSearch,
                baylee_client_core::textbuf::TextBuffer::clear,
            );
            crate::buildui::move_nav(state, Nav::Deck(0));
        }
        Some(Open::Search) => {
            state.lobby.builder_mut().set_text("");
            scrolled.set(List::Pool, 0.0);
        }
        None if state.build.nav == Nav::Field => crate::buildui::move_nav(state, Nav::Idle),
        None => {}
    }
}

/// Where a `+` lands: the list the deck side shows, or with Shift the other.
pub(super) fn target(state: &LobbyState, other: bool) -> Zone {
    if state.build.board.active {
        return if other { Zone::Side } else { Zone::Main };
    }
    let shown = state
        .build
        .zone()
        .unwrap_or_else(|| state.lobby.builder().zone());
    match (shown, other) {
        (zone, false) => zone,
        (Zone::Main, true) => Zone::Side,
        (Zone::Side, true) => Zone::Main,
    }
}

fn shifted(codes: &ButtonInput<KeyCode>) -> bool {
    codes.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight])
}

/// The next cursor of a list of `n` for a walking key, or `None` when the
/// key is not one.
/// Read by the physical key: Home, End and the page keys carry no
/// character, and a harness (or a layout) may send them unnamed.
fn walk(key: &KeyboardInput, at: usize, n: usize) -> Option<usize> {
    const PAGE: usize = 8;
    let last = n.saturating_sub(1);
    Some(match key.key_code {
        KeyCode::ArrowDown => (at + 1).min(last),
        KeyCode::ArrowUp => at.saturating_sub(1),
        KeyCode::Home => 0,
        KeyCode::End => last,
        KeyCode::PageDown => (at + PAGE).min(last),
        KeyCode::PageUp => at.saturating_sub(PAGE),
        _ => return None,
    })
}

/// Puts the cursor on a row. At the end of a list it stands there already: said
/// again, it would call the ring back from what a controller goes on to
/// (`spatial::Stayed`).
fn walked_to(state: &mut ResMut<LobbyState>, row: Nav) {
    if state.build.nav != row {
        crate::buildui::move_nav(state, row);
    }
}

/// The row's menu: the context-menu key, or Shift+F10.
fn menu_key(key: &KeyboardInput, codes: &ButtonInput<KeyCode>) -> bool {
    key.key_code == KeyCode::ContextMenu || (key.key_code == KeyCode::F10 && shifted(codes))
}

/// A key on a pool row.
fn pool_key(
    state: &mut ResMut<LobbyState>,
    codes: &ButtonInput<KeyCode>,
    key: &KeyboardInput,
    at: usize,
    mailbox: &super::Mailbox,
) {
    let shown: Vec<usize> = {
        let deck = state.lobby.builder();
        deck.results()
            .iter()
            .copied()
            .filter(|slot| match state.commander_pick {
                Some(true) => deck.can_partner(*slot),
                Some(false) => deck.card(*slot).is_some_and(|card| card.commander),
                None => true,
            })
            .collect()
    };
    if shown.is_empty() {
        return;
    }
    let at = at.min(shown.len() - 1);
    let slot = shown[at];
    // ↑ on the first row goes back up to the search (KEYBOARD §7.7).
    if key.key_code == KeyCode::ArrowUp && at == 0 {
        state.lobby.builder_mut().focus_on(BuildField::Search);
        crate::buildui::move_nav(state, Nav::Field);
        return;
    }
    if state.build.board.active {
        let cols = state.build.board.tray_columns.max(1);
        let step = match key.key_code {
            KeyCode::ArrowLeft => Some(at.saturating_sub(1)),
            KeyCode::ArrowRight => Some(at + 1),
            KeyCode::ArrowDown => Some(at + cols),
            KeyCode::ArrowUp => Some(at.saturating_sub(cols)),
            _ => None,
        };
        if let Some(to) = step {
            walked_to(state, Nav::Pool(to.min(shown.len() - 1)));
            return;
        }
    }
    if let Some(to) = walk(key, at, shown.len()) {
        walked_to(state, Nav::Pool(to));
        return;
    }
    let added = |state: &mut ResMut<LobbyState>, zone| {
        add_pool_card(state, mailbox, slot, zone);
    };
    match &key.logical_key {
        Key::Enter => {
            let zone = target(state, shifted(codes));
            added(state, zone);
        }
        Key::Space => {
            state.build.window_back = false;
            let request = state.lobby.builder_mut().inspect(slot);
            super::http::dispatch(state, mailbox, request);
        }
        _ if menu_key(key, codes) => {
            state.build.menu = Some(crate::buildui::BuildMenu::Pool(slot));
        }
        Key::Character(ch) if ch == "+" => {
            let zone = target(state, false);
            added(state, zone);
        }
        Key::Character(ch) if ch == "-" => {
            let zone = target(state, false);
            state.lobby.builder_mut().remove(slot, zone);
        }
        _ => {}
    }
}

/// A key on a deck row.
fn deck_key(
    state: &mut ResMut<LobbyState>,
    codes: &ButtonInput<KeyCode>,
    key: &KeyboardInput,
    at: usize,
    mailbox: &super::Mailbox,
) {
    let order = crate::buildui::deck_order(state);
    if order.is_empty() {
        return;
    }
    let cursor = at.min(order.len() - 1);
    if let Some(to) = walk(key, cursor, order.len()) {
        walked_to(state, Nav::Deck(to));
        return;
    }
    let row = order[cursor];
    let zone = state.lobby.builder().zone();
    match &key.logical_key {
        Key::Enter if shifted(codes) => {
            let to = match zone {
                Zone::Main => Zone::Side,
                Zone::Side => Zone::Main,
            };
            state.lobby.builder_mut().move_entry(row, zone, to);
        }
        Key::Enter => add_row(state, row, zone),
        Key::Character(ch) if ch == "+" => add_row(state, row, zone),
        Key::Character(ch) if ch == "-" => {
            state.lobby.builder_mut().remove_at(row, zone);
        }
        Key::Space => {
            state.build.window_back = false;
            let request = state.lobby.builder_mut().inspect_row(row, zone);
            super::http::dispatch(state, mailbox, request);
        }
        _ if menu_key(key, codes) => {
            state.build.menu = Some(crate::buildui::BuildMenu::Deck(row));
        }
        _ => {}
    }
    // A row that went keeps the cursor on the list.
    let left = crate::buildui::deck_order(state).len();
    if left > 0 && cursor >= left {
        crate::buildui::move_nav(state, Nav::Deck(left - 1));
    }
}

/// One more copy of a deck row, in its printing.
fn add_row(state: &mut ResMut<LobbyState>, row: usize, zone: Zone) {
    if let Some(entry) = state.lobby.builder().entries(zone).get(row).cloned()
        && !state
            .lobby
            .builder_mut()
            .add_print(entry.slot, zone, entry.print)
    {
        state.lobby.tell_refusal(Phrase::NoRoomForCopy, &[]);
    }
}

/// Adds a pool card, asking for required construction choices first.
pub(super) fn add_pool_card(
    state: &mut ResMut<LobbyState>,
    mailbox: &super::Mailbox,
    slot: usize,
    zone: Zone,
) {
    if state.build.board.active
        && let Some(partner) = state.commander_pick
    {
        let deck = state.lobby.builder_mut();
        let ok = if partner {
            deck.add_partner(slot)
        } else {
            deck.set_commander(slot)
        };
        if ok {
            deck.set_text("");
            state.commander_pick = None;
            state.build.board.arriving = Some((slot, Zone::Main));
        } else {
            state.lobby.tell_refusal(Phrase::BadgeNoLeader, &[]);
        }
        return;
    }
    let spires = state
        .lobby
        .builder()
        .card(slot)
        .is_some_and(|card| card.index == baylee_core::generated::index::CRYPTIC_SPIRES.get());
    if spires {
        let request = state.lobby.builder_mut().open_picker(slot, zone);
        super::http::dispatch(state, mailbox, request);
    } else if !state.lobby.builder_mut().add(slot, zone) {
        state.lobby.tell_refusal(Phrase::NoRoomForCopy, &[]);
    } else if state.build.board.active {
        state.build.board.arriving = Some((slot, zone));
        state.build.board.side |= zone == Zone::Side;
    }
}

/// A key while the caret is in the search or the name.
#[allow(clippy::too_many_lines)] // the text editing keys, one arm each
fn type_key(
    state: &mut ResMut<LobbyState>,
    codes: &ButtonInput<KeyCode>,
    scrolled: &mut Scrolled,
    mut clipboard: Option<&mut bevy::clipboard::Clipboard>,
    paste: &mut Option<Paste>,
    key: &KeyboardInput,
    mailbox: &super::Mailbox,
) {
    let field = state.lobby.builder().focus();
    let epoch = state.lobby.builder().focus_epoch();
    // ↓ in the search, with no suggestion open, steps down into the list.
    if field == BuildField::Search && key.key_code == KeyCode::ArrowDown {
        if !state.lobby.builder().results().is_empty() {
            crate::buildui::move_nav(state, Nav::Pool(0));
        }
        return;
    }
    if key.logical_key == Key::Enter {
        match field {
            // Enter in the search adds the top result (today's behaviour,
            // KEYBOARD §7.7).
            BuildField::DeckSearch => {
                crate::buildui::board::act(state, crate::buildui::board::Action::Next);
            }
            BuildField::Search => {
                let zone = target(state, shifted(codes));
                if let Some(slot) = state.lobby.builder().results().first().copied() {
                    add_pool_card(state, mailbox, slot, zone);
                }
            }
            // Enter on the name ends the renaming; the keyboard is free.
            BuildField::Name => {
                state.lobby.builder_mut().focus_on(BuildField::Search);
                crate::buildui::move_nav(state, Nav::Idle);
                if (!state.gateway.is_empty() && state.lobby.token().is_some())
                    || state.offline.is_some()
                    || state.central_without_gateway()
                {
                    super::decksave::auto_save_deck(state, mailbox);
                }
            }
            // Enter in the assistant's prompt sends it (`assistant::search`).
            BuildField::Assist => super::assistant::search::send(state),
            // The import dialog answers Enter in its own boxes
            // (`transfer_keys`), before a key gets here.
            BuildField::PickerSet
            | BuildField::ListName
            | BuildField::ListSearch
            | BuildField::ImportName
            | BuildField::ImportSearch => {}
            // Enter takes the first card found. Before anything is typed it
            // would take one nobody has looked at.
            BuildField::ReplaceSearch => {
                let first = state
                    .lobby
                    .builder()
                    .replacing()
                    .filter(|open| open.searching())
                    .and_then(|open| open.offers().first())
                    .map(|offer| offer.slot);
                if let Some(slot) = first {
                    super::build_press::replace_take(state, scrolled, slot);
                }
            }
        }
        return;
    }
    let shift = shifted(codes);
    let command = codes.any_pressed([
        KeyCode::SuperLeft,
        KeyCode::SuperRight,
        KeyCode::ControlLeft,
        KeyCode::ControlRight,
    ]);
    let reach = if codes.any_pressed([KeyCode::SuperLeft, KeyCode::SuperRight]) {
        Reach::Line
    } else if codes.any_pressed([
        KeyCode::AltLeft,
        KeyCode::AltRight,
        KeyCode::ControlLeft,
        KeyCode::ControlRight,
    ]) {
        Reach::Word
    } else {
        Reach::Char
    };
    let before = state.lobby.builder().focused_text().to_owned();
    state
        .lobby
        .builder_mut()
        .edit_buffer(field, |buffer| match &key.logical_key {
            Key::ArrowLeft => buffer.move_caret(reach, Dir::Left, shift),
            Key::ArrowRight => buffer.move_caret(reach, Dir::Right, shift),
            Key::Home => buffer.move_caret(Reach::Line, Dir::Left, shift),
            Key::End => buffer.move_caret(Reach::Line, Dir::Right, shift),
            Key::Backspace | Key::Delete => {
                if buffer.selection().is_none() && reach != Reach::Char {
                    buffer.move_caret(
                        reach,
                        if key.logical_key == Key::Backspace {
                            Dir::Left
                        } else {
                            Dir::Right
                        },
                        true,
                    );
                }
                if key.logical_key == Key::Backspace {
                    buffer.delete_back();
                } else {
                    buffer.delete_forward();
                }
            }
            Key::Tab | Key::Escape | Key::Enter => {}
            Key::Character(ch) if command => match ch.to_lowercase().as_str() {
                "a" => buffer.select_all(),
                "c" | "x" => {
                    if let (Some(range), Some(cb)) = (buffer.selection(), clipboard.as_deref_mut())
                    {
                        let copied = cb.set_text(buffer.text()[range].to_owned()).is_ok();
                        if copied && ch.eq_ignore_ascii_case("x") {
                            buffer.replace_selection("");
                        }
                    }
                }
                "v" => {
                    if let Some(cb) = clipboard.as_mut() {
                        let mut read = cb.fetch_text();
                        if let Some(result) = read.poll_result() {
                            if let Ok(text) = result {
                                buffer.insert(&text);
                            }
                        } else {
                            *paste = Some(Paste { field, epoch, read });
                        }
                    }
                }
                _ => {}
            },
            _ => {
                if let Some(text) = &key.text
                    && !text.chars().any(char::is_control)
                {
                    buffer.insert(text);
                }
            }
        });
    if before != state.lobby.builder().focused_text() {
        // New words, new results: read from their top.
        match field {
            BuildField::Search => scrolled.set(List::Pool, 0.0),
            BuildField::ImportSearch => scrolled.set(List::ImportFound, 0.0),
            BuildField::ReplaceSearch => scrolled.set(List::Replace, 0.0),
            _ => {}
        }
    }
}

/// The import and export dialogs' keys.
///
/// Only chords and navigation keys are read, and from `codes`, which the
/// browser's typing field does not take away: the dialogs answer the same
/// keys on every platform. Returns whether it used the frame's keys.
///
/// The one place something is typed is the import's review (the deck's name
/// and its card search). While the caret is in one of those, Esc and Enter
/// are answered here and every other key is left for the builder's typing
/// (`type_key`), so the box edits as every other box of the builder does.
#[allow(clippy::too_many_lines)] // one ladder of keys, innermost thing first
pub(super) fn transfer_keys(
    codes: &ButtonInput<KeyCode>,
    state: &mut ResMut<LobbyState>,
    scrolled: &mut Scrolled,
) -> bool {
    use crate::buildui::transfer::Ask;
    use baylee_client_core::deckbuilder::transfer::{Stage, Transfer};
    let enter = codes.any_just_pressed([KeyCode::Enter, KeyCode::NumpadEnter]);
    let escape = codes.just_pressed(KeyCode::Escape);
    if let Some(review) = state.lobby.builder().import_review() {
        if review.reading().is_some() {
            if escape {
                state.lobby.builder_mut().import_stop_reading();
            } else if codes.just_pressed(KeyCode::KeyF) {
                state.lobby.builder_mut().import_flip();
            }
            return true;
        }
        // The question stands over everything: back to the list, or import.
        if review.asking().is_some() {
            if escape {
                state.lobby.builder_mut().import_ask_dismiss();
            } else if enter {
                let lang = state.lobby.lang();
                if state.lobby.builder_mut().import_take(lang) {
                    scrolled.set(List::Deck, 0.0);
                    scrolled.set(List::Transfer, 0.0);
                }
            }
            return true;
        }
        let searching = review.searching();
        let first = review.results().first().copied();
        if state.build.nav == Nav::Field && state.lobby.builder().import_typing() {
            let search = state.lobby.builder().focus() == BuildField::ImportSearch;
            if escape || enter {
                match (search, enter) {
                    // Enter takes the first card found (Shift: the sideboard).
                    (true, true) => {
                        if let Some(slot) = first {
                            let side = shifted(codes);
                            state.lobby.builder_mut().import_pick(slot, side);
                        }
                    }
                    (true, false) => {
                        scrolled.set(List::ImportFound, 0.0);
                        state.lobby.builder_mut().import_search_close();
                    }
                    // The name is done either way.
                    (false, _) => state.lobby.builder_mut().import_blur(),
                }
                return true;
            }
            return false;
        }
        // The search stands in the list's place, the caret elsewhere: Esc
        // puts it away before it closes anything.
        if escape && searching {
            scrolled.set(List::ImportFound, 0.0);
            state.lobby.builder_mut().import_search_close();
            return true;
        }
    }
    let command = codes.any_pressed([
        KeyCode::SuperLeft,
        KeyCode::SuperRight,
        KeyCode::ControlLeft,
        KeyCode::ControlRight,
    ]);
    let chord = |key| command && codes.just_pressed(key);
    // Opening either is the shell keymap's (`Ctrl/Cmd+I`, `Ctrl/Cmd+E`,
    // rebindable; `shortcuts::press_for`); this answers the open dialog.
    let Some(open) = state.lobby.builder().transfer() else {
        return false;
    };
    let (importing, ready, done) = match open {
        Transfer::Import(it) => (true, it.ready(), matches!(it.stage(), Stage::Done(_))),
        Transfer::Export(_) => (false, false, false),
    };
    if escape {
        state.lobby.builder_mut().close_transfer();
    } else if importing {
        if chord(KeyCode::KeyV) {
            state.transfer_asks.push(Ask::Paste);
        } else if enter && ready {
            let lang = state.lobby.lang();
            if state.lobby.builder_mut().import_confirm(lang) {
                scrolled.set(List::Deck, 0.0);
                scrolled.set(List::Transfer, 0.0);
            }
        } else if enter && done {
            // A finished import's one button is Close, and Enter presses it.
            state.lobby.builder_mut().close_transfer();
        }
    } else if chord(KeyCode::KeyC) {
        state.transfer_asks.push(Ask::Copy);
    } else if chord(KeyCode::KeyS) {
        if crate::buildui::transfer::can_save_files() {
            state.transfer_asks.push(Ask::Save);
        }
    } else if codes.just_pressed(KeyCode::ArrowLeft) {
        state.lobby.builder_mut().export_step(false);
    } else if codes.just_pressed(KeyCode::ArrowRight) {
        state.lobby.builder_mut().export_step(true);
    }
    true
}

/// The card window's keys (windows-b6 §A.3): ← → the previous or next card
/// of the list it came from, or the printings while the strip has the
/// focus; `Home End PageUp PageDown` there too; `+ −` the main stepper,
/// with Shift the sideboard's; `f` Flip; `c` the commander; `⇧Enter` adds
/// to the other zone, from any stop (the kit leaves `⇧Enter` alone). Enter
/// is the focused control's (the kit's), so it is never answered twice;
/// nothing bare leaves the window.
fn window_keys(
    keys: &mut MessageReader<KeyboardInput>,
    codes: &ButtonInput<KeyCode>,
    state: &mut ResMut<LobbyState>,
    mailbox: &super::Mailbox,
) {
    let pressed: Vec<KeyboardInput> = keys
        .read()
        .filter(|k| k.state.is_pressed())
        .cloned()
        .collect();
    let strip = state.build.on_strip;
    let shift = shifted(codes);
    for key in pressed {
        let builder = state.lobby.builder_mut();
        match &key.logical_key {
            Key::ArrowLeft | Key::ArrowRight if strip => {
                builder.picker_step(if key.logical_key == Key::ArrowLeft {
                    -1
                } else {
                    1
                });
            }
            Key::Enter if shift && !key.repeat => {
                let other = match builder
                    .picker()
                    .map(baylee_client_core::deckbuilder::Picker::zone)
                {
                    Some(Zone::Side) => Zone::Main,
                    _ => Zone::Side,
                };
                if !builder.window_add(other) {
                    state.lobby.tell_refusal(Phrase::NoRoomForCopy, &[]);
                }
            }
            Key::Home if strip => builder.picker_go(0),
            Key::End if strip => {
                let last = builder.picker().map_or(0, |p| p.len().saturating_sub(1));
                builder.picker_go(last);
            }
            Key::PageUp | Key::PageDown if strip => {
                builder.picker_step(if key.logical_key == Key::PageUp {
                    -5
                } else {
                    5
                });
            }
            Key::ArrowLeft | Key::ArrowRight => {
                let by = if key.logical_key == Key::ArrowLeft {
                    -1
                } else {
                    1
                };
                let (moved, request) = builder.window_neighbour(by);
                if moved {
                    state.build.window_back = false;
                }
                super::http::dispatch(state, mailbox, request);
            }
            Key::Character(ch) if ch == "+" || ch == "-" => {
                let more = ch == "+";
                let side =
                    shift && matches!(key.key_code, KeyCode::NumpadAdd | KeyCode::NumpadSubtract);
                let zone = if side { Zone::Side } else { Zone::Main };
                if !builder.window_step(zone, more) && more {
                    state.lobby.tell_refusal(Phrase::NoRoomForCopy, &[]);
                }
            }
            Key::Character(ch) if ch.eq_ignore_ascii_case("f") && !key.repeat => {
                let two_faced = builder
                    .picker()
                    .and_then(baylee_client_core::deckbuilder::Picker::current)
                    .is_some_and(baylee_client_core::deckbuilder::Printing::has_back_image);
                if two_faced {
                    state.build.window_back = !state.build.window_back;
                }
            }
            Key::Character(ch) if ch.eq_ignore_ascii_case("c") && !key.repeat => {
                let Some(slot) = builder
                    .picker()
                    .map(baylee_client_core::deckbuilder::Picker::slot)
                else {
                    continue;
                };
                if builder.card(slot).is_some_and(|c| c.commander) {
                    if builder.is_commander(slot) {
                        builder.clear_commander();
                    } else {
                        builder.set_commander(slot);
                    }
                }
            }
            _ => {}
        }
    }
}

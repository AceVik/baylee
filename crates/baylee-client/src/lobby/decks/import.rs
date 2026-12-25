//! How a deck list comes in, and how text goes out to the clipboard.

#[allow(clippy::wildcard_imports)] // the deck library's own vocabulary
use super::*;

/// Opens the builder on a new deck with the import dialog over it, the
/// pasted or dropped list in its field when there is one (N-2).
pub(in crate::lobby) fn open_import(
    state: &mut LobbyState,
    scrolled: &mut Scrolled,
    mailbox: &Mailbox,
    text: Option<&str>,
) {
    state.commander_pick = None;
    state.build = crate::buildui::BuildUi::opened();
    let request = state.lobby.build_deck();
    dispatch(state, mailbox, request);
    if matches!(state.lobby.screen(), Screen::Build) {
        scrolled.set(List::Transfer, 0.0);
        let builder = state.lobby.builder_mut();
        builder.open_import();
        if let Some(text) = text {
            builder.import_paste(text);
        }
    }
}

/// Whether the Decks screen is up with nothing over it and no field typing:
/// where a paste or a dropped file means "import this" (N-2).
#[cfg(not(target_arch = "wasm32"))]
fn decks_bare(state: &LobbyState) -> bool {
    !state.settings_open()
        && matches!(state.lobby.screen(), Screen::Table)
        && (state.lobby.awaiting().is_none() || state.room_away)
        && state.reads(Chapter::Decks)
        && state.decks.tab == DecksTab::Mine
        && state.decks.preview.is_none()
        && state.menu.is_none()
        && state.confirmation.is_none()
        && !matches!(state.lobby.library().page, Some(Page::History(_)))
        && !(state.lobby.focus() == Field::DeckSearch && state.lobby.typing_here())
}

/// `Ctrl/Cmd+V` with a deck list on the clipboard, or a `.txt`, `.json`,
/// `.yaml` file dropped on the window, opens Import with the list in it
/// (N-2) — natively only: a browser's canvas sees neither (S4-5), and there
/// the Import sheet's own paste field is the door.
#[cfg(not(target_arch = "wasm32"))]
pub(in crate::lobby) fn paste_or_drop(
    keys: Option<Res<ButtonInput<KeyCode>>>,
    mut drops: MessageReader<bevy::window::FileDragAndDrop>,
    mut state: ResMut<LobbyState>,
    mut scrolled: ResMut<Scrolled>,
    mailbox: Res<Mailbox>,
    clipboard: Option<ResMut<bevy::clipboard::Clipboard>>,
    mut pending: Local<Option<bevy::clipboard::ClipboardRead>>,
) {
    let bare = decks_bare(&state);
    let mut text = None;
    for drop in drops.read() {
        if let bevy::window::FileDragAndDrop::DroppedFile { path_buf, .. } = drop
            && bare
            && path_buf
                .extension()
                .and_then(|e| e.to_str())
                .is_some_and(|e| {
                    matches!(
                        e.to_ascii_lowercase().as_str(),
                        "txt" | "json" | "yaml" | "yml" | "dek" | "dck"
                    )
                })
        {
            text = std::fs::read_to_string(path_buf).ok();
        }
    }
    if let Some(read) = pending.as_mut()
        && let Some(answer) = read.poll_result()
    {
        *pending = None;
        text = answer.ok();
    }
    let command = keys.as_deref().is_some_and(|keys| {
        if crate::shellkit::keys::mac() {
            keys.pressed(KeyCode::SuperLeft) || keys.pressed(KeyCode::SuperRight)
        } else {
            crate::shellkit::keys::command_held(keys)
        }
    });
    if bare
        && command
        && keys
            .as_deref()
            .is_some_and(|keys| keys.just_pressed(KeyCode::KeyV))
        && let Some(mut clipboard) = clipboard
    {
        let mut read = clipboard.fetch_text();
        match read.poll_result() {
            Some(answer) => text = answer.ok(),
            None => *pending = Some(read),
        }
    }
    if let Some(text) = text.filter(|t| !t.trim().is_empty()) {
        let request = state.lobby.flush_delete();
        dispatch(&mut state, &mailbox, request);
        open_import(&mut state, &mut scrolled, &mailbox, Some(&text));
    }
}

/// Puts on the clipboard what a press asked to (Copy invite).
pub(in crate::lobby) fn write_clipboard(
    mut state: ResMut<LobbyState>,
    clipboard: Option<ResMut<bevy::clipboard::Clipboard>>,
) {
    if state.clipboard_out.is_none() {
        return;
    }
    let Some(text) = state.clipboard_out.take() else {
        return;
    };
    let written = clipboard.is_some_and(|mut clipboard| clipboard.set_text(text).is_ok());
    #[cfg(any(target_arch = "wasm32", target_os = "android", target_os = "ios"))]
    let _ = written;
    #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
    if let Some(sheet) = state.room_mcp_sheet.as_mut() {
        sheet.clipboard_result(written);
    }
}

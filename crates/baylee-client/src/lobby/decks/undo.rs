//! The Undo of a deck taken off the shelf or of a restored version, and the
//! deletion that waits for it.

#[allow(clippy::wildcard_imports)] // the deck library's own vocabulary
use super::*;

/// Counts the Undo down, and sends what it was holding back when it runs
/// out or the player leaves the Decks screen (S-10). The countdown itself
/// marks nothing changed: a rebuild a frame would be a flicker a second.
pub(in crate::lobby) fn undo_clock(
    time: Res<Time>,
    mut state: ResMut<LobbyState>,
    mailbox: Res<Mailbox>,
    scrims: Query<
        Entity,
        (
            With<crate::shellkit::surfaces::ModalScrim>,
            Without<crate::shellkit::controls::FloatingTooltip>,
        ),
    >,
    parents: Query<&ChildOf>,
    vis: Query<&Visibility, Without<crate::shellkit::controls::FloatingTooltip>>,
    nodes: Query<&Node, Without<crate::shellkit::controls::FloatingTooltip>>,
) {
    // A restore that landed offers its Undo.
    if state.undo.is_none() && state.lobby.library().restored.is_some() {
        state.undo = Some(Undo {
            kind: UndoKind::Restore,
            left: UNDO_SECS,
        });
    }
    let Some(undo) = state.undo else {
        return;
    };
    if scrims.iter().any(|scrim| {
        crate::shellkit::controls::tooltip_owner_visible(scrim, &parents, &vis, &nodes)
    }) {
        return;
    }
    let on_decks = !state.settings_open()
        && matches!(state.lobby.screen(), Screen::Table)
        && state.lobby.awaiting().is_none()
        && state.reads(Chapter::Decks);
    let left = undo.left - time.delta_secs();
    let over = left <= 0.0
        || match undo.kind {
            UndoKind::Delete => !on_decks,
            UndoKind::Restore => false,
            UndoKind::Replace => !matches!(state.lobby.screen(), Screen::Build),
        };
    if !over {
        if let Some(u) = state.bypass_change_detection().undo.as_mut() {
            u.left = left;
        }
        return;
    }
    state.undo = None;
    match undo.kind {
        UndoKind::Delete => {
            let request = state.lobby.flush_delete();
            dispatch(&mut state, &mailbox, request);
        }
        UndoKind::Restore => state.lobby.forget_restore(),
        UndoKind::Replace => state.build.replaced = None,
    }
}

/// The client may be about to end: an edit younger than its save's wait has
/// no copy but this one, and no save may go out for it any more. It comes
/// back with the deck.
pub(in crate::lobby) fn keep_the_edit(mut state: ResMut<LobbyState>) {
    // Until a deck has arrived, the builder still holds the one before it.
    let deck = state.lobby.builder();
    let editing = matches!(state.lobby.screen(), Screen::Build) && deck.loaded();
    if !editing || !deck.dirty() || state.lobby.scoped_builder() {
        return;
    }
    crate::buildui::draft::Drafts::bind_private_owner(&mut state);
    let draft = state.lobby.builder().draft();
    if !draft.is_empty() {
        let visit = state.lobby.builder().visit();
        state.drafts.keep_visit(visit, &draft);
    }
}

/// The client may be about to end: a deletion still waiting for its Undo
/// goes out now, so a deck the player saw go does not come back (S-10).
/// Closed, it is sent on this thread and to the end. Off a phone's screen it
/// goes the ordinary way, as when the player leaves the Decks screen: the
/// client may well come back and takes the answer then. It is waited for all
/// the same, a moment, because the phone may end the process after this
/// frame. Natively only: a browser tab that closes takes its requests with
/// it, and the deck stays.
#[cfg(not(target_arch = "wasm32"))]
pub(in crate::lobby) fn send_the_deletion(
    mut exits: MessageReader<AppExit>,
    mut state: ResMut<LobbyState>,
    mailbox: Res<Mailbox>,
) {
    let closing = exits.read().count() > 0;
    if state.lobby.staged_delete().is_none() {
        return;
    }
    state.undo = None;
    let Some(request) = state.lobby.flush_delete() else {
        return;
    };
    if !closing {
        // Less than the phone's own thread waits for this frame
        // (`activity::LAST_FRAME`).
        let most = std::time::Duration::from_secs(1);
        // A mailbox of its own: what else comes meanwhile is no answer to this.
        let own = Mailbox::default();
        dispatch(&mut state, &own, Some(request));
        let sent = std::time::Instant::now();
        while !own.hand_on(&mailbox) {
            if sent.elapsed() >= most {
                state.late_mail.push(own);
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        return;
    }
    if let LobbyRequest::DeleteDeck { deck_id } = &request
        && state.has_central_account()
        && let Some(handle) = state.central_handle()
    {
        if let Err(error) = handle.flush_deck_delete(deck_id) {
            bevy::log::warn!(%error, "could not finish the Central deck deletion");
        }
        return;
    }
    let lang = state.lobby.lang();
    if let Some(offline) = state.offline.as_mut() {
        let _ = offline.perform(request, lang);
        return;
    }
    let token = state.lobby.token().map(str::to_string);
    let (http, _) = super::http::build(&state.gateway, token.as_deref(), &state.lang, request);
    // Without the transport's own words: they name the gateway's address.
    if let Ok(answer) = crate::transport::fetch_blocking(&http) {
        bevy::log::info!(
            "a deletion waiting for its Undo was sent on the way out: {}",
            answer.status
        );
    } else {
        bevy::log::warn!("a deletion waiting for its Undo reached no gateway");
    }
}

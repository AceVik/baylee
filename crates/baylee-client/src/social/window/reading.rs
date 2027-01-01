//! What the open window reads: arrivals stamped in order, what counts as
//! read, and what the machine is told of it.

#[allow(clippy::wildcard_imports)] // the window's own vocabulary
use super::*;
use crate::outside::OuterKeys;
use baylee_client_core::social::InView;

/// Stamps what arrived, in the order it arrived (§5, the All tab).
pub(super) fn stamp_arrivals(
    host: Res<SocialHost>,
    mut ui: ResMut<ChatUi>,
    duel: Option<Res<Duel>>,
    mut seen: Local<u64>,
) {
    if let Some(duel) = duel.as_ref() {
        let len = duel.log.len();
        ui.bypass_change_detection().arrivals.log_grew(len);
    }
    let Some(machine) = host.machine() else {
        return;
    };
    let revision = key_of(&(&machine.me().gateway, &machine.me().tag, machine.revision()));
    if *seen == revision {
        return;
    }
    *seen = revision;
    let ui = ui.bypass_change_detection();
    // What is new to this stamp arrives in its own time order: a session's
    // history loaded from disk reads as it was written, not conversation
    // by conversation.
    let mut fresh: Vec<(u64, &baylee_client_core::social::LineKey)> = machine
        .conversations()
        .iter()
        .flat_map(|conv| conv.lines.iter())
        .filter(|line| !ui.arrivals.chat.contains_key(&line.key))
        .map(|line| (line.at, &line.key))
        .collect();
    fresh.sort_by_key(|(at, _)| *at);
    for (_, key) in fresh {
        ui.arrivals.chat_line(key);
    }
}

/// Whether the client window is focused (or driven passively by `dev-control`).
pub(crate) fn window_focused(windows: &Query<&Window>) -> bool {
    windows.iter().any(crate::quality::in_front)
}

/// Whether the chat's own parts leave nothing of the conversation to see.
pub(super) fn covered(machine: &Social, ui: &ChatUi) -> bool {
    !ui.shown()
        || ui.tab() == ChatTab::Log
        || ui.history_find.is_some()
        || ui.sheet.is_some()
        || ui.filters.is_some()
        || ui.vault_open
        || ui.older.is_some()
        || filter::hidden_channel(ui.tab(), &machine.prefs().filter(ui.tab())).is_some()
}

/// Whether another surface stands over the chat: the report form over any of
/// its windows, and an account's pages and any of the lobby's sheets (`modal`:
/// a deck's picker, a chair's) over the one in the waiting room.
fn stood_over(ui: &ChatUi, outer: OuterKeys, modal: bool) -> bool {
    outer.report || ui.room.is_some() && (modal || outer.profile || outer.account)
}

/// Reading marks read (§3.3): while the panel shows a tab, the
/// conversations its filter admits have nothing unread.
#[allow(clippy::too_many_arguments)] // a Bevy system: the window, and what may stand over it
pub(super) fn mark_read(
    mut host: ResMut<SocialHost>,
    mut ui: ResMut<ChatUi>,
    windows: Query<&Window>,
    lists: Query<&LogFollow, With<Part>>,
    outer: Option<Res<OuterKeys>>,
    sheets: Option<Res<crate::shellkit::keys::ShellStack>>,
    mut previous: Local<Option<u64>>,
) {
    let visible = ui.shown() && ui.tab() != ChatTab::Log;
    let account = host
        .machine()
        .map(|m| key_of(&(&m.me().gateway, &m.me().tag, &m.me().handle)));
    let changed = previous.is_some() && *previous != account;
    *previous = account;
    if changed || account.is_none() {
        if ui.links.active() {
            ui.links = default();
        }
        if ui.share.is_some() {
            ui.share = None;
        }
        if ui.decks.is_some() {
            ui.decks = None;
        }
        if ui.row_menu.is_some() {
            ui.row_menu = None;
        }
    }
    if (!visible || changed || account.is_none()) && ui.history_find.is_some() {
        ui.history_find = None;
        if ui.field == Field::History {
            ui.typing = false;
            ui.field = Field::Composer;
        }
    }
    let Some(machine) = host.bypass_change_detection().machine.as_mut() else {
        return;
    };
    if ui.share.as_ref().is_some_and(|s| {
        !visible
            || !ui.typing
            || ui.field != Field::Composer
            || machine.composer().suggestions().is_none()
            || machine.target_conv(machine.composer().target()).as_ref() != Some(s.destination())
    }) {
        ui.share = None;
        machine.composer_mut().dismiss();
        ui.links = default();
    }
    let focused = window_focused(&windows);
    let shown = if covered(machine, &ui)
        || stood_over(
            &ui,
            outer.as_deref().copied().unwrap_or_default(),
            sheets.is_some_and(|s| s.sheet),
        ) {
        InView::Covered
    } else if !focused || !ui.follow && lists.iter().any(|f| !f.stuck) {
        // It is there to see, and nobody has: scrolled back, or Baylee is
        // not the window the player is in.
        InView::Standing
    } else {
        InView::Read
    };
    machine.set_in_view(shown);
    if shown != InView::Read {
        return;
    }
    let filter = machine.view_filter(&ui.view);
    let unread: Vec<ConvId> = machine
        .conversations()
        .iter()
        .filter(|c| c.unread > 0 && filter.admits_conv(&c.id) && machine.is_current(&c.id))
        .map(|c| c.id.clone())
        .collect();
    if !unread.is_empty() {
        ui.marker = first_unread(machine, &ui, &ui.view);
    }
    for conv in unread {
        host.act(Intent::MarkRead(conv));
    }
}

/// The machine is told when the window stops showing its conversation and
/// when it shows it again, however that came about (the cross, the header's
/// button, the pill, minimising): a line arriving under the pill is unread.
pub(super) fn panel_follows_the_window(
    mut host: ResMut<SocialHost>,
    mut ui: ResMut<ChatUi>,
    mut was: Local<(Option<ChatView>, Option<ConvId>)>,
) {
    let shown = ui.shown();
    let Some(machine) = host.machine() else {
        return;
    };
    let conv = machine.view_conv(&ui.view).filter(|_| shown);
    // The tab as well as its conversation: All and the log have none.
    let now = (shown.then(|| ui.view.clone()), conv.clone());
    if *was == now {
        return;
    }
    let became_shown = shown && was.0.is_none();
    *was = now;
    if !shown {
        host.act(Intent::Panel(None));
        return;
    }
    if became_shown {
        // Shown again: the divider is noted before the machine reads the tab.
        let marker = first_unread(machine, &ui, &ui.view);
        if marker.is_some() {
            ui.marker = marker;
        }
    }
    host.act(panel_intent(&ui.view, conv));
}

//! The tabs: which are drawn, what each reads and writes, and how the
//! window opens on one.

#[allow(clippy::wildcard_imports)] // the window's own vocabulary
use super::*;
use baylee_client_core::social::InView;

/// What a tab is called.
pub(crate) fn tab_name(tab: ChatTab, lang: Lang) -> &'static str {
    match tab {
        ChatTab::All => ChatPhrase::TabAll.text(lang),
        ChatTab::Log => ChatPhrase::TabLog.text(lang),
        ChatTab::Global => ChatPhrase::TabGlobal.text(lang),
        ChatTab::Table => ChatPhrase::TabTable.text(lang),
        ChatTab::Team => ChatPhrase::TabTeam.text(lang),
        ChatTab::Private => ChatPhrase::TabPrivate.text(lang),
        ChatTab::Group => ChatPhrase::TabGroup.text(lang),
    }
}

/// What a tab is called as it is drawn: a person by name, a group by its own.
pub(crate) fn view_name(machine: &Social, view: &ChatView, lang: Lang) -> String {
    machine
        .view_title(view)
        .filter(|title| !title.is_empty())
        .unwrap_or_else(|| tab_name(view.tab(), lang).to_owned())
}

/// What the machine is told of the tab shown: All writes to nobody until a
/// line names somebody, and the log is no chat.
pub(super) fn panel_intent(view: &ChatView, conv: Option<ConvId>) -> Intent {
    if *view == ChatView::Fixed(ChatTab::All) {
        Intent::AwaitRecipient(ChatTab::All)
    } else {
        Intent::Panel(conv)
    }
}

/// Shows `view`, telling the machine which conversation is read and written
/// there (the composer's target follows).
pub(crate) fn select(host: &mut SocialHost, ui: &mut ChatUi, view: ChatView) {
    ui.close_older();
    ui.follow = true;
    if view.tab() != ChatTab::Log {
        ui.last_view = Some(view.clone());
    }
    // The "New" divider is noted before the machine reads the tab's
    // conversation (`Intent::Panel` clears its count).
    ui.marker = host.machine().and_then(|m| first_unread(m, ui, &view));
    let conv = host.machine().and_then(|m| m.view_conv(&view));
    ui.view = view;
    if let Some(machine) = host.machine.as_mut() {
        // The selected tab follows its end. A previously closed or
        // scrolled-back viewport must not suppress the read on open.
        let covered = covered(machine, ui);
        machine.set_in_view(if covered {
            InView::Covered
        } else {
            InView::Read
        });
    }
    host.act(panel_intent(&ui.view, conv));
}

/// Shows the next tab one can write in, or the one before it.
pub(crate) fn select_next(host: &mut SocialHost, ui: &mut ChatUi, forward: bool) {
    let next = host.machine().and_then(|machine| {
        let mut views = rail_order(machine, &ui.view, ui.at_table);
        if !forward {
            views.reverse();
        }
        let start = views
            .iter()
            .position(|v| v == &ui.view)
            .map_or(0, |i| i + 1);
        views
            .iter()
            .cycle()
            .skip(start)
            .take(views.len())
            .find(|v| **v != ui.view && machine.view_conv(v).is_some())
            .cloned()
    });
    if let Some(next) = next {
        select(host, ui, next);
    }
}

/// Shows the only tab of its kind.
pub(crate) fn select_tab(host: &mut SocialHost, ui: &mut ChatUi, tab: ChatTab) {
    select(host, ui, ChatView::Fixed(tab));
}

/// Closes a person's tab: it is read, it comes back with the next message, and
/// where it was the one shown its neighbour takes its place.
pub(crate) fn close_view(host: &mut SocialHost, ui: &mut ChatUi, conv: ConvId) {
    let gone = ChatView::With(conv.clone());
    let next = host.machine().filter(|_| ui.view == gone).map(|machine| {
        let views = rail_order(machine, &ui.view, ui.at_table);
        let at = views.iter().position(|view| *view == gone).unwrap_or(0);
        let beside = |view: Option<&ChatView>| view.filter(|v| v.is_person()).cloned();
        beside(views.get(at + 1))
            .or_else(|| beside(at.checked_sub(1).and_then(|i| views.get(i))))
            .unwrap_or_else(|| home(&views))
    });
    host.act(Intent::CloseConv(conv));
    if ui.last_view.as_ref() == Some(&gone) {
        ui.last_view = None;
    }
    if let Some(next) = next {
        select(host, ui, next);
    }
}

/// The tab the window falls back to: the table's while there is one.
fn home(views: &[ChatView]) -> ChatView {
    let table = ChatView::Fixed(ChatTab::Table);
    if views.contains(&table) {
        table
    } else {
        ChatView::Fixed(ChatTab::Global)
    }
}

/// The first line of `view` that is not read yet, by arrival: where its
/// "New" divider stands.
pub(super) fn first_unread(
    machine: &Social,
    ui: &ChatUi,
    view: &ChatView,
) -> Option<(ChatView, baylee_client_core::social::LineKey)> {
    if view.tab() == ChatTab::Log {
        return None;
    }
    let filter = machine.view_filter(view);
    machine
        .conversations()
        .iter()
        .filter(|c| c.unread > 0 && filter.admits_conv(&c.id) && machine.is_current(&c.id))
        .filter_map(|c| c.unread_lines().next().map(|l| l.key.clone()))
        .min_by_key(|k| ui.arrivals.chat.get(k).copied().unwrap_or(u64::MAX))
        .map(|k| (view.clone(), k))
}

/// Opens the window on the last chat tab used (never Log): the chat door,
/// the lobby's pill, `/`, `R`, `Ctrl`/`Cmd`+`Enter` (§3.1).
pub(crate) fn open_on_chat(host: &mut SocialHost, ui: &mut ChatUi, duel: Option<&mut Duel>) {
    let Some(machine) = host.machine() else {
        return;
    };
    // Back to where the player last was; without that to the table's chat in a
    // game, else to what is unread, to whoever was last written with, to the
    // lobby.
    let views = machine.views(ui.last_view.as_ref().unwrap_or(&ui.view), duel.is_some());
    let table = ChatView::Fixed(ChatTab::Table);
    let view = ui
        .last_view
        .clone()
        .filter(|view| views.contains(view))
        .or_else(|| (duel.is_some() && views.contains(&table)).then_some(table))
        .or_else(|| machine.waiting_view(&ui.view, duel.is_some()))
        .or_else(|| views.iter().find(|view| view.is_person()).cloned())
        .unwrap_or_else(|| home(&views));
    ui.open = true;
    ui.minimised = false;
    if let Some(duel) = duel {
        duel.log_open = false;
        duel.ai_log_open = false;
        duel.game_menu = false;
    }
    select(host, ui, view);
}

/// Shuts the window; what was begun in its field waits there.
pub(crate) fn shut(host: &mut SocialHost, ui: &mut ChatUi) {
    ui.open = false;
    ui.typing = false;
    ui.walking = false;
    ui.filters = None;
    host.act(Intent::Panel(None));
}

/// The doors at the table (§4.1): the log's scroll and `L` open/close the
/// standalone game log panel (and shut the chat if it stood open); the
/// bubble opens the chat's window over the table and shuts it again.
pub(super) fn doors(
    mut host: ResMut<SocialHost>,
    mut ui: ResMut<ChatUi>,
    duel: Option<ResMut<Duel>>,
    phase: Option<Res<State<DuelPhase>>>,
) {
    let Some(mut duel) = duel else {
        return;
    };
    let playing = phase.is_some_and(|p| *p.get() != DuelPhase::Closed);
    let active = host.active() && playing;
    if duel.chat_panel != active {
        duel.chat_panel = active;
    }
    if active && duel.game_menu && ui.open {
        shut(&mut host, &mut ui);
    }
    // Asked before it is taken: `take` borrows the duel mutably, which marks
    // it changed on every frame and reruns every `duel.is_changed()` guard.
    if duel.chat_door.is_none() {
        return;
    }
    let Some(door) = duel.chat_door.take() else {
        return;
    };
    if !active {
        return;
    }
    let ui = &mut *ui;
    match door {
        ChatDoor::Log => {
            // `duel.log_open` was toggled by the input system for the
            // standalone game log panel; if it opened, close the chat window
            // so the two right-hand panels never overlap.
            if duel.log_open && ui.open {
                shut(&mut host, ui);
            }
        }
        ChatDoor::Chat => {
            if ui.open && !ui.minimised {
                shut(&mut host, ui);
            } else {
                // It leads to what is unread, the table's own first and then
                // the most personal, else to the table.
                let waiting = host.machine().and_then(|machine| {
                    let table = ChatView::Fixed(ChatTab::Table);
                    machine.waiting_view(&ui.view, true).or_else(|| {
                        let stands = machine.views(&ui.view, true).contains(&table);
                        stands.then_some(table)
                    })
                });
                open_on_chat(&mut host, ui, Some(&mut duel));
                if let Some(view) = waiting {
                    select(&mut host, ui, view);
                }
                ui.typing = true;
                ui.field = Field::Composer;
            }
        }
    }
}

/// Keeps the shown tab one that is drawn (a table ended, a group left).
pub(super) fn keep_the_tab(
    host: Res<SocialHost>,
    mut ui: ResMut<ChatUi>,
    phase: Option<Res<State<DuelPhase>>>,
) {
    let Some(machine) = host.machine() else {
        return;
    };
    let playing = phase.is_some_and(|p| *p.get() != DuelPhase::Closed);
    let entered_table = !ui.at_table && playing;
    if ui.at_table != playing {
        ui.at_table = playing;
        // Another place: the chat shows what is said there, not what was read
        // before.
        ui.close_older();
    }
    let table = ChatView::Fixed(ChatTab::Table);
    let views = machine.views(&ui.view, playing);
    if entered_table && views.contains(&table) && ui.view == ChatView::Fixed(ChatTab::Global) {
        ui.view = table;
    }
    if !views.contains(&ui.view) {
        ui.view = home(&views);
    }
}

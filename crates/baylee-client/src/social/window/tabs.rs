//! The tabs: which are drawn, what each reads and writes, and how the
//! window opens on one.

#[allow(clippy::wildcard_imports)] // the window's own vocabulary
use super::*;
use baylee_client_core::social::InView;

/// The tabs drawn, in order (§3.1): Lobby (everyone online); Table and Team
/// while seated; Private; Group for a registered account.
pub(crate) fn drawn_tabs(machine: &Social, _game_open: bool) -> Vec<ChatTab> {
    let table = machine.table();
    let seated = table.is_some_and(|t| t.table_conv().is_some());
    let team = table.is_some_and(|t| t.team_conv().is_some());
    ChatTab::ALL
        .into_iter()
        .filter(|tab| match tab {
            ChatTab::All | ChatTab::Log => false,
            ChatTab::Global | ChatTab::Private => true,
            ChatTab::Table => seated,
            ChatTab::Team => team,
            ChatTab::Group => !machine.me().guest,
        })
        .collect()
}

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

/// The conversation a chat tab writes to and reads (§3.1's "Composer
/// target"): the global lobby's, the table's, the team's, the last whisper
/// partner's, the shown group's.
pub(crate) fn tab_conv(machine: &Social, ui: &ChatUi, tab: ChatTab) -> Option<ConvId> {
    match tab {
        ChatTab::Global => Some(Conv::Global),
        ChatTab::Table => machine.table().and_then(TableContext::table_conv),
        ChatTab::Team => machine.table().and_then(TableContext::team_conv),
        ChatTab::Private => {
            // A new sender may become /r's target but cannot take over a
            // draft or steal the caret from the partner selected in the UI.
            let composer = machine.composer();
            if !composer.text().is_empty()
                || composer.quoted().is_some()
                || (ui.typing && ui.field == Field::Composer)
            {
                if let (true, Some(active @ Conv::Dm { .. })) = machine.panel() {
                    return Some(active.clone());
                }
                if !composer.text().is_empty()
                    && matches!(composer.target(), Target::Unaddressed(ChatTab::Private))
                {
                    return None;
                }
            }
            let partner = machine
                .last_whisper_partner()
                .map(str::to_string)
                .or_else(|| {
                    machine
                        .conversations()
                        .iter()
                        .filter(|c| matches!(c.id, Conv::Dm { .. }))
                        .max_by_key(|c| c.lines.last().map_or(0, |l| l.at))
                        .and_then(|c| c.id.partner(&machine.me().tag).map(str::to_string))
                })?;
            Conv::dm(&machine.me().tag, &partner)
        }
        ChatTab::Group => shown_group(machine, ui).map(|id| Conv::Group { id }),
        ChatTab::All | ChatTab::Log => None,
    }
}

pub(super) fn panel_intent(tab: ChatTab, conv: Option<ConvId>) -> Intent {
    if conv.is_none() && matches!(tab, ChatTab::Private | ChatTab::Group) {
        Intent::AwaitRecipient(tab)
    } else {
        Intent::Panel(conv)
    }
}

/// The group the Group tab shows: the picked one while it exists, else the
/// first.
pub(crate) fn shown_group(machine: &Social, ui: &ChatUi) -> Option<String> {
    let groups = &machine.contacts().groups;
    ui.shown_group
        .as_ref()
        .filter(|id| groups.iter().any(|g| &g.id == *id))
        .cloned()
        .or_else(|| groups.first().map(|g| g.id.clone()))
}

/// What a tab shows: the stored filter, with the Group tab narrowed to the
/// shown group.
pub(crate) fn tab_filter(machine: &Social, ui: &ChatUi, tab: ChatTab) -> TabFilter {
    let mut filter = machine.prefs().filter(tab);
    if tab == ChatTab::Group && filter.groups != baylee_client_core::social::GroupPick::None {
        filter.groups = shown_group(machine, ui)
            .map_or(baylee_client_core::social::GroupPick::None, |id| {
                baylee_client_core::social::GroupPick::Only(vec![id])
            });
    }
    filter
}

/// Shows `tab`, telling the machine which conversation is read and written
/// there (the composer's target follows).
pub(crate) fn select_tab(host: &mut SocialHost, ui: &mut ChatUi, tab: ChatTab) {
    ui.tab = tab;
    ui.close_older();
    ui.group_menu = false;
    ui.follow = true;
    if tab.is_chat() {
        ui.last_chat_tab = Some(tab);
    }
    // The "New" divider is noted before the machine reads the tab's
    // conversation (`Intent::Panel` clears its count).
    ui.marker = host.machine().and_then(|m| first_unread(m, ui, tab));
    let conv = host.machine().and_then(|m| tab_conv(m, ui, tab));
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
    host.act(panel_intent(tab, conv));
}

/// The first line of `tab` that is not read yet, by arrival: where its
/// "New" divider stands.
pub(super) fn first_unread(
    machine: &Social,
    ui: &ChatUi,
    tab: ChatTab,
) -> Option<(ChatTab, baylee_client_core::social::LineKey)> {
    if !tab.is_chat() && tab != ChatTab::All {
        return None;
    }
    let filter = tab_filter(machine, ui, tab);
    machine
        .conversations()
        .iter()
        .filter(|c| c.unread > 0 && filter.admits_conv(&c.id) && machine.is_current(&c.id))
        .filter_map(|c| c.unread_lines().next().map(|l| l.key.clone()))
        .min_by_key(|k| ui.arrivals.chat.get(k).copied().unwrap_or(u64::MAX))
        .map(|k| (tab, k))
}

/// Opens the window on the last chat tab used (never Log): the chat door,
/// the lobby's pill, `/`, `R`, `Ctrl`/`Cmd`+`Enter` (§3.1).
pub(crate) fn open_on_chat(host: &mut SocialHost, ui: &mut ChatUi, duel: Option<&mut Duel>) {
    let Some(machine) = host.machine() else {
        return;
    };
    let tabs = drawn_tabs(machine, duel.is_some());
    let first = if duel.is_some() {
        ChatTab::Table
    } else {
        ChatTab::Private
    };
    let tab = ui
        .last_chat_tab
        .filter(|t| tabs.contains(t))
        .or_else(|| tabs.contains(&first).then_some(first))
        .unwrap_or(ChatTab::Private);
    ui.open = true;
    ui.minimised = false;
    if let Some(duel) = duel {
        duel.log_open = false;
        duel.ai_log_open = false;
        duel.game_menu = false;
    }
    select_tab(host, ui, tab);
}

/// Where the table's button leads: to what is unread, the table's own first
/// and then the most personal, else to the table.
fn waiting(machine: &Social, ui: &ChatUi) -> Option<ChatTab> {
    let drawn = drawn_tabs(machine, true);
    let order = [
        ChatTab::Table,
        ChatTab::Team,
        ChatTab::Private,
        ChatTab::Group,
        ChatTab::Global,
    ];
    let mut tabs = order.into_iter().filter(|tab| drawn.contains(tab));
    tabs.clone()
        .find(|tab| machine.unread_where(&tab_filter(machine, ui, *tab)).0 > 0)
        .or_else(|| tabs.next().filter(|tab| *tab == ChatTab::Table))
}

/// Shuts the window; what was begun in its field waits there.
pub(crate) fn shut(host: &mut SocialHost, ui: &mut ChatUi) {
    ui.open = false;
    ui.typing = false;
    ui.walking = false;
    ui.filters = None;
    ui.group_menu = false;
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
                let waiting = host.machine().and_then(|m| waiting(m, ui));
                open_on_chat(&mut host, ui, Some(&mut duel));
                if let Some(tab) = waiting {
                    select_tab(&mut host, ui, tab);
                }
                ui.typing = true;
                ui.field = Field::Composer;
            }
        }
    }
}

/// Keeps the shown tab one that is drawn (a table ended, a guest).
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
    let tabs = drawn_tabs(machine, playing);
    if entered_table && tabs.contains(&ChatTab::Table) && ui.tab == ChatTab::Global {
        ui.tab = ChatTab::Table;
    }
    if !tabs.contains(&ui.tab) {
        let next = if playing && tabs.contains(&ChatTab::Table) {
            ChatTab::Table
        } else {
            ChatTab::Global
        };
        ui.tab = next;
    }
}

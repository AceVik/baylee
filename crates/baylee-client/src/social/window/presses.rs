//! The window's presses and the settings they change.

#[allow(clippy::wildcard_imports)] // the window's own vocabulary
use super::*;

/// Long press still opens the row menu. A deliberate horizontal pull
/// replies without stealing a list scroll.
pub(super) fn swipe(
    ends: Option<MessageReader<bevy::picking::events::PointerDragEnd>>,
    parents: Query<&ChildOf>,
    lines: Query<&rows::ChatRow>,
    mut host: ResMut<SocialHost>,
    mut ui: ResMut<ChatUi>,
) {
    let Some(mut ends) = ends else {
        return;
    };
    for end in ends.read() {
        let d = end.distance.abs();
        if !end.pointer.id.is_touch()
            || d.x < 48.
            || d.x < 2. * d.y
            || ui.older.is_some()
            || !ui.shown()
        {
            continue;
        }
        let Some(row) = std::iter::once(end.entity)
            .chain(parents.iter_ancestors(end.entity))
            .find_map(|e| lines.get(e).ok())
        else {
            continue;
        };
        if host
            .machine()
            .and_then(|m| m.conversation(&row.key.conv))
            .and_then(|conv| conv.line(&row.key.id))
            .is_some_and(|l| !l.hidden && l.body().is_some())
        {
            reply(&mut host, &mut ui, row.key.clone());
            break;
        }
    }
}

fn reply(host: &mut SocialHost, ui: &mut ChatUi, key: baylee_client_core::social::LineKey) {
    host.act(Intent::Quote(key));
    ui.history_find = None;
    ui.typing = true;
    ui.field = Field::Composer;
    ui.follow = true;
}

/// The window's presses.
#[allow(clippy::too_many_arguments, clippy::too_many_lines)] // one arm per control, read top to bottom
pub(super) fn presses(
    mut clicks: Clicks<ChatPress>,
    mut host: ResMut<SocialHost>,
    mut ui: ResMut<ChatUi>,
    (mut prefs, mut settings): (
        Option<ResMut<crate::prefs::Prefs>>,
        Option<ResMut<crate::settings::ClientSettings>>,
    ),
    lobby: Option<Res<crate::lobby::LobbyState>>,
    mut keyed: MessageReader<crate::shellkit::focus::Activated>,
    stops: Query<&ChatPress, With<stops::Walks>>,
) {
    let mut clicked: Vec<ChatPress> = clicks.read();
    let by_key = keyed.read().filter(|activated| activated.by_key);
    clicked.extend(by_key.filter_map(|activated| stops.get(activated.entity).ok().cloned()));
    if clicked.is_empty() {
        return;
    }
    clicked.dedup();
    let ui = &mut *ui;
    for press in clicked {
        if !matches!(
            press,
            ChatPress::Share
                | ChatPress::Field
                | ChatPress::Exchange(_)
                | ChatPress::LinkKind(_)
                | ChatPress::LinkSearch
                | ChatPress::Suggestion(_)
        ) {
            ui.share = None;
            ui.links = default();
            if let Some(m) = host
                .machine
                .as_mut()
                .filter(|m| m.composer().suggestions().is_some())
            {
                m.composer_mut().dismiss();
            }
        }
        if press != ChatPress::Start {
            ui.chip_menu = false;
        }
        let walked = ui.walking;
        // What the cursor does not walk to is not the cursor's.
        if !matches!(press, ChatPress::Older(_) | ChatPress::Close) {
            ui.walking = false;
        }
        if !matches!(press, ChatPress::Older(_)) {
            ui.older_armed = None;
        }
        match press {
            ChatPress::Start => ui.chip_menu = !ui.chip_menu,
            ChatPress::NewGroup => {
                // The name is asked for in the drawer.
                ui.drawer = true;
                ui.entry = Some((super::super::Entry::NewGroup, default()));
                ui.typing = true;
                ui.field = Field::Entry;
            }
            ChatPress::FindPerson => {
                ui.drawer = true;
                ui.typing = true;
                ui.field = Field::Find;
            }
            ChatPress::Reply(key) => reply(&mut host, ui, key),
            ChatPress::Copy(key) => {
                host.copy = host.machine().and_then(|m| {
                    let line = m.conversation(&key.conv)?.line(&key.id)?;
                    (!line.hidden && line.body().is_some())
                        .then(|| rows::plain_text(m, &key.conv, line))
                });
            }
            ChatPress::Share => {
                super::super::attach::toggle(&mut host, ui, lobby.as_deref());
            }
            ChatPress::LinkKind(kind) => {
                super::super::attach::open(&mut host, ui, lobby.as_deref(), kind);
            }
            ChatPress::LinkSearch => {
                if let Some(machine) = host.machine.as_mut() {
                    machine.composer_mut().focus_search();
                }
                ui.typing = true;
                ui.field = Field::Composer;
            }
            ChatPress::Tab(view) => {
                // A tab of the folded head opens the window on it.
                ui.unfold();
                select(&mut host, ui, view);
                ui.filters = None;
                if walked {
                    // Picked by key: the next key is a letter for it.
                    ui.typing = true;
                    ui.field = Field::Composer;
                }
            }
            ChatPress::CloseTab(conv) => close_view(&mut host, ui, conv),
            ChatPress::Layout(layout) => {
                if let Some(settings) = settings.as_deref_mut()
                    && settings.chat_layout != layout
                {
                    settings.chat_layout = layout;
                    settings.save();
                    ui.follow = true;
                }
            }
            ChatPress::Search | ChatPress::DismissSearch => {
                if ui.history_find.take().is_none() {
                    ui.search_all = false;
                    ui.history_find = Some(default());
                    ui.typing = true;
                    ui.field = Field::History;
                } else if ui.field == Field::History {
                    ui.field = Field::Composer;
                    ui.typing = false;
                }
            }
            ChatPress::SearchAll => {
                ui.search_all = !ui.search_all;
                ui.follow = true;
            }
            ChatPress::FocusSearch => {
                ui.typing = true;
                ui.field = Field::History;
            }
            ChatPress::DismissQuote => {
                if let Some(machine) = host.machine.as_mut() {
                    machine.composer_mut().quote(None);
                }
            }
            ChatPress::Gear => {
                ui.filters = if ui.filters.is_none() {
                    Some(ui.tab())
                } else {
                    None
                };
            }
            ChatPress::Lock => {
                let conv = host.machine().and_then(|m| m.view_conv(&ui.view));
                ui.sheet = Some(super::super::sheet::Sheet::Encryption(conv));
            }
            ChatPress::Close => {
                shut(&mut host, ui);
            }
            ChatPress::Minimise => {
                // The same button folds the window and unfolds it again:
                // a folded head had no other way back but the pill, which
                // stands only while the window is shut.
                ui.toggle_minimised();
            }
            ChatPress::Restore => {
                if ui.open && !ui.minimised {
                    ui.open = false;
                } else {
                    open_on_chat(&mut host, ui, None);
                    ui.typing = true;
                    ui.field = Field::Composer;
                }
            }
            // Who a line goes to is the tab: the chip goes to the next one.
            ChatPress::Chip => select_next(&mut host, ui, true),
            ChatPress::Field => {
                ui.history_find = None;
                ui.typing = true;
                ui.field = Field::Composer;
            }
            ChatPress::Send => {
                ui.history_find = None;
                if let Some(machine) = host.machine.as_mut() {
                    let (outcome, effects) = machine.key(
                        ComposerKey::Enter,
                        super::super::now_ms(),
                        &mut super::super::OsEntropy,
                    );
                    host.carry_out(effects);
                    if matches!(outcome, baylee_client_core::social::ComposerOutcome::Submit) {
                        ui.follow = true;
                    }
                }
            }
            ChatPress::Suggestion(pick) => {
                super::super::attach::pick(&mut host, ui, lobby.as_deref(), &pick);
            }
            ChatPress::ReadDeck(key) => {
                if let Some(lobby) = lobby.as_deref() {
                    super::super::attach::decks::received(&mut host, ui, lobby, &key);
                }
            }
            ChatPress::WatchReplay(key) => ui.replay = Some(key),
            ChatPress::Exchange(at) => {
                if let Some(m) = host.machine.as_mut()
                    && m.composer().suggestions().is_none()
                    && m.composer_mut().exchange(at)
                {
                    ui.links = default();
                    ui.typing = true;
                    ui.field = Field::Composer;
                }
            }
            ChatPress::Older(press) => older::press(&mut host, ui, press),
            ChatPress::Filter(kind) => {
                let Some(tab) = ui.filters else { continue };
                let Some(machine) = host.machine() else {
                    continue;
                };
                let mut chat = machine.prefs().clone();
                let mut filter = chat.filter(tab);
                toggle(&mut filter, kind);
                chat.set_filter(tab, filter);
                save_prefs(&mut host, prefs.as_deref_mut(), chat);
            }
            ChatPress::RevealChannel(tab) => {
                let Some(machine) = host.machine().filter(|_| ui.tab() == tab) else {
                    continue;
                };
                let mut chat = machine.prefs().clone();
                let mut filter = chat.filter(tab);
                let Some(kind) = filter::hidden_channel(tab, &filter) else {
                    continue;
                };
                toggle(&mut filter, kind);
                chat.set_filter(tab, filter);
                save_prefs(&mut host, prefs.as_deref_mut(), chat);
                ui.follow = true;
            }
            ChatPress::FilterReset => {
                let Some(tab) = ui.filters else { continue };
                let Some(machine) = host.machine() else {
                    continue;
                };
                let mut chat = machine.prefs().clone();
                chat.set_filter(tab, TabFilter::standard(tab));
                save_prefs(&mut host, prefs.as_deref_mut(), chat);
            }
            ChatPress::FilterDone => ui.filters = None,
            ChatPress::Friends => ui.drawer = !ui.drawer,
            ChatPress::Line(line, act) => match act {
                rows::LineAct::Again => host.act(Intent::Retry { line }),
                rows::LineAct::Remove => host.act(Intent::Forget { line }),
                rows::LineAct::UseNewKeys(tag, expected) => host.act(Intent::UseNewKeys {
                    conv: line.conv,
                    tag,
                    expected,
                }),
                rows::LineAct::Compare(tag) => {
                    // The number is of the keys the line's own service lists.
                    host.act(Intent::OpenConv(line.conv));
                    ui.sheet = Some(super::super::sheet::Sheet::Safety(tag));
                }
            },
        }
    }
}

/// Flips one box of a filter.
pub(super) fn toggle(filter: &mut TabFilter, kind: FilterKind) {
    use baylee_client_core::social::GroupPick;
    match kind {
        FilterKind::Log => filter.log = !filter.log,
        FilterKind::Global => filter.global = !filter.global,
        FilterKind::Table => filter.table = !filter.table,
        FilterKind::Team => filter.team = !filter.team,
        FilterKind::Whispers => filter.whispers = !filter.whispers,
        FilterKind::Groups => {
            filter.groups = if filter.groups == GroupPick::None {
                GroupPick::All
            } else {
                GroupPick::None
            };
        }
        FilterKind::Notices => filter.notices = !filter.notices,
        FilterKind::Presence => filter.friends_presence = !filter.friends_presence,
        FilterKind::Timestamps => filter.timestamps = !filter.timestamps,
    }
}

/// Hands the machine the changed chat settings and keeps them with the
/// account (`Preferences.chat`).
pub(crate) fn save_prefs(
    host: &mut SocialHost,
    prefs: Option<&mut crate::prefs::Prefs>,
    chat: baylee_client_core::social::ChatPrefs,
) {
    if let Some(prefs) = prefs {
        prefs.edit().chat = chat.clone();
    }
    host.act(Intent::SetPrefs(chat));
}

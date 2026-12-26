//! The window's presses and the settings they change.

#[allow(clippy::wildcard_imports)] // the window's own vocabulary
use super::*;

/// The window's presses.
#[allow(clippy::too_many_arguments, clippy::too_many_lines)] // one arm per control, read top to bottom
pub(super) fn presses(
    mut clicks: Clicks<ChatPress>,
    mut host: ResMut<SocialHost>,
    mut ui: ResMut<ChatUi>,
    mut prefs: Option<ResMut<crate::prefs::Prefs>>,
    lobby: Option<Res<crate::lobby::LobbyState>>,
    mut keyed: MessageReader<crate::shellkit::focus::Activated>,
    stops: Query<&ChatPress, With<stops::Walks>>,
) {
    let mut clicked: Vec<ChatPress> = clicks.read();
    let by_key = keyed.read().filter(|activated| activated.by_key);
    clicked.extend(by_key.filter_map(|activated| stops.get(activated.entity).ok().cloned()));
    clicked.dedup();
    let ui = &mut *ui;
    for press in clicked {
        if !matches!(
            press,
            ChatPress::Share | ChatPress::ShareNext(_) | ChatPress::ShareConfirm
        ) {
            ui.share = None;
        }
        // What the cursor does not walk to is not the cursor's.
        if !matches!(press, ChatPress::Older(_) | ChatPress::Close) {
            ui.walking = false;
        }
        if !matches!(press, ChatPress::Older(_)) {
            ui.older_armed = None;
        }
        match press {
            ChatPress::Share => {
                if ui.share.take().is_none()
                    && let (Some(machine), Some(lobby)) = (host.machine(), lobby.as_deref())
                {
                    ui.share = super::super::share::Selection::open(machine, lobby);
                    if ui.share.is_none() {
                        ui.hint = Some((ChatPhrase::SendNotAllowed, 4.));
                    }
                    ui.typing = false;
                }
            }
            ChatPress::ShareNext(forward) => {
                if let Some(selected) = ui.share.as_mut() {
                    selected.step(forward);
                }
            }
            ChatPress::ShareConfirm => {
                if let (Some(selected), Some(lobby)) = (ui.share.take(), lobby.as_deref()) {
                    selected.confirm(&mut host, lobby, ui);
                }
            }
            ChatPress::Tab(tab) => {
                // A tab of the folded head opens the window on it.
                ui.unfold();
                select_tab(&mut host, ui, tab);
                ui.filters = None;
            }
            ChatPress::Compact => ui.compact = !ui.compact,
            ChatPress::Search => {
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
                    Some(ui.tab)
                } else {
                    None
                };
            }
            ChatPress::Lock => {
                let conv = host.machine().and_then(|m| tab_conv(m, ui, ui.tab));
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
            ChatPress::Chip => {
                if let Some(machine) = host.machine.as_mut() {
                    let (_, effects) = machine.key(
                        ComposerKey::Tab,
                        super::super::now_ms(),
                        &mut super::super::OsEntropy,
                    );
                    host.carry_out(effects);
                }
            }
            ChatPress::Field => {
                ui.history_find = None;
                ui.typing = true;
                ui.field = Field::Composer;
                if ui.tab == ChatTab::Log
                    && let Some(machine) = host.machine()
                {
                    // Writing from the Log tab writes to the last chat tab's
                    // conversation; the tab stays.
                    let _ = machine;
                }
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
            ChatPress::Suggestion(index) => {
                if let Some(machine) = host.machine.as_mut() {
                    machine.composer_mut().choose(index);
                }
                ui.typing = true;
            }
            ChatPress::Older(press) => older::press(&mut host, ui, press),
            ChatPress::GroupMenu => ui.group_menu = !ui.group_menu,
            ChatPress::ShowGroup(id) => {
                ui.shown_group = Some(id);
                ui.group_menu = false;
                select_tab(&mut host, ui, ChatTab::Group);
            }
            ChatPress::NewGroup => {
                ui.group_menu = false;
                ui.entry = Some((
                    super::super::Entry::NewGroup,
                    baylee_client_core::textbuf::TextBuffer::default(),
                ));
                ui.field = Field::Entry;
                ui.typing = true;
            }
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
                let Some(machine) = host.machine().filter(|_| ui.tab == tab) else {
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

//! Header press handling.
#[allow(clippy::wildcard_imports)]
use super::*;

impl HeaderPress {
    /// What a press on the header or a strip does.
    pub(in crate::lobby) fn handle(self, cx: Cx<'_, '_, '_, '_, '_>) {
        match self {
            HeaderPress::Gateway => gateway(cx.state),
            HeaderPress::Language => toggle(cx.state, HeaderMenu::Language),
            HeaderPress::Account => toggle(cx.state, HeaderMenu::Account),
            HeaderPress::CardFill => toggle(cx.state, HeaderMenu::CardFill),
            HeaderPress::Bell => {
                toggle(cx.state, HeaderMenu::Bell);
                if cx.state.bell.unread() > 0 {
                    cx.state.bell.read_all();
                }
            }
            HeaderPress::CloseMenu => {
                cx.state.header_menu = None;
            }
            HeaderPress::Shortcuts => {
                cx.state.header_menu = None;
                cx.state.shell_asks.push(ShellAsk::Shortcuts);
            }
            HeaderPress::Report => {
                cx.state.header_menu = None;
                cx.state.shell_asks.push(ShellAsk::Report);
            }
            HeaderPress::Friends | HeaderPress::Chat => {
                if !cx.state.can_use_contacts() {
                    return;
                }
                let ask = if self == HeaderPress::Chat {
                    ShellAsk::Chat
                } else {
                    ShellAsk::Friends
                };
                if cx.state.header_menu.is_none() && !cx.state.front_menu {
                    cx.state.bypass_change_detection().shell_asks.push(ask);
                } else {
                    cx.state.header_menu = None;
                    cx.state.front_menu = false;
                    cx.state.shell_asks.push(ask);
                }
            }
            HeaderPress::ChatPrivacy => {
                if cx.state.can_use_contacts() {
                    cx.state.shell_asks.push(ShellAsk::ChatPrivacy);
                }
            }
            HeaderPress::TowerBadges => open_tower_badges(cx),
            HeaderPress::YourAccount => {
                cx.state.header_menu = None;
                if !cx.state.settings.is_open() {
                    cx.state.settings = SettingsPane::Open;
                }
                crate::settingsui::show(
                    cx.state,
                    baylee_client_core::settings_map::Section::Account,
                );
            }
            #[cfg(not(target_arch = "wasm32"))]
            HeaderPress::PlayerProfile => {
                cx.state.header_menu = None;
                cx.state.shell_asks.push(ShellAsk::PlayerProfile);
            }
            HeaderPress::SwitchGateway => {
                cx.state.header_menu = None;
                if cx.state.central_ready() {
                    let Cx {
                        state,
                        prefs,
                        scrolled,
                        mailbox,
                        settings,
                    } = cx;
                    super::clicks::switch_gateway(state, prefs, scrolled, mailbox, settings);
                    return;
                }
                HubPress::SignOut.handle(cx);
            }
            HeaderPress::SignOut => {
                cx.state.header_menu = None;
                HubPress::SignOut.handle(cx);
            }
            HeaderPress::Quit => {
                cx.state.header_menu = None;
                cx.state.shell_asks.push(ShellAsk::Quit);
            }
            HeaderPress::Nav(n) => navigate_hub(n, cx),
            HeaderPress::Return => back_to_the_table(cx),
            HeaderPress::Leave => {
                if let Some(Strip::Seated { index, .. }) = strips::strip(&cx.state.lobby) {
                    RoomPress::LeaveTable(index).handle(cx);
                }
            }
            HeaderPress::RetryNow => {
                cx.state.retry_feed = true;
                HubPress::Refresh.handle(cx);
            }
        }
    }
}

fn open_tower_badges(cx: Cx<'_, '_, '_, '_, '_>) {
    cx.state.header_menu = None;
    cx.state.front_menu = false;
    if cx.state.settings.is_open() {
        cx.state.settings = SettingsPane::Closed;
    }
    if cx.state.library_open() {
        cx.state.lobby.close_library();
    }
    echoes::press(
        echoes::Action::Open,
        Cx {
            state: cx.state,
            prefs: cx.prefs,
            scrolled: cx.scrolled,
            mailbox: cx.mailbox,
            settings: cx.settings,
        },
    );
    echoes::press(echoes::Action::Page(echoes::Page::Collection), cx);
}

fn navigate_hub(n: u8, cx: Cx<'_, '_, '_, '_, '_>) {
    cx.state.header_menu = None;
    cx.state.front_menu = false;
    if cx.state.lobby.awaiting().is_some() && !cx.state.room_away {
        cx.state.room_away = true;
    }
    if cx.state.settings.is_open() {
        cx.state.settings = SettingsPane::Closed;
    }
    if cx.state.library_open() {
        cx.state.lobby.close_library();
    }
    if cx.state.echoes.opened {
        cx.state.echoes.close();
    }
    let hub = match offered_nav(cx.state).get(usize::from(n)) {
        Some(NavTab::Decks) => Hub::Decks,
        Some(NavTab::Replays) => Hub::Replays,
        // The lobby itself, and not what lies open there.
        _ => {
            cx.state.book.open = false;
            crate::lobby::drafting::put_away(cx.state);
            Hub::Play
        }
    };
    HubPress::Tab(hub).handle(cx);
}

fn toggle(state: &mut LobbyState, menu: HeaderMenu) {
    state.front_menu = false;
    state.header_menu = if state.header_menu == Some(menu) {
        None
    } else {
        Some(menu)
    };
}

/// Return: to the waiting room (close what stands over it — Settings, the
/// house decks, the builder, which asks first when there is something
/// unsaved), or back into the game being played.
fn back_to_the_table(cx: Cx<'_, '_, '_, '_, '_>) {
    match strips::strip(&cx.state.lobby) {
        Some(Strip::Seated { .. }) => {
            if cx.state.room_away {
                cx.state.room_away = false;
            }
            if cx.state.hub != Hub::Play {
                cx.state.hub = Hub::Play;
            }
            if cx.state.settings.is_open() {
                cx.state.settings = SettingsPane::Closed;
            }
            if cx.state.library_open() {
                cx.state.lobby.close_library();
            }
            if matches!(cx.state.lobby.screen(), Screen::Build) {
                BuildPress::CloseBuilder.handle(cx);
            }
        }
        Some(Strip::Playing { game_id, .. }) => {
            let request = cx.state.lobby.return_to_game(&game_id);
            dispatch(cx.state, cx.mailbox, request);
        }
        None => {}
    }
}

/// What a press on the gateway's pill opens. An administrator's page says all
/// the popover does and more; a gateway that does not answer has only the
/// popover's Retry.
fn gateway(state: &mut LobbyState) {
    if state.administers && super::activity::reach(state) == Reach::Up {
        state.header_menu = None;
        state.administration = true;
    } else {
        toggle(state, HeaderMenu::Gateway);
    }
}

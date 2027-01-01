//! Header press handling.
#[allow(clippy::wildcard_imports)]
use super::*;

impl HeaderPress {
    /// What a press on the header or a strip does.
    pub(in crate::lobby) fn handle(self, cx: Cx<'_, '_, '_, '_, '_>) {
        match self {
            HeaderPress::Gateway => gateway(cx.state),
            HeaderPress::CheckAdministration => {
                if cx.state.quick().is_some_and(|v| v.unproven && !v.waiting) {
                    cx.state.header_menu = None;
                    super::super::quick::press(
                        cx.state,
                        super::super::quick::Act::CheckAdministration,
                    );
                }
            }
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
            HeaderPress::ShareTable => cx.state.shell_asks.push(ShellAsk::ShareTable),
            HeaderPress::FriendWatch => cx.state.shell_asks.push(ShellAsk::FriendWatch),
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
            HeaderPress::PlayerProfile => {
                cx.state.header_menu = None;
                cx.state.shell_asks.push(ShellAsk::PlayerProfile);
            }
            HeaderPress::SwitchGateway => switch_gateway(cx),
            HeaderPress::Administration => {
                cx.state.header_menu = None;
                cx.state.administration = cx.state.administers || cx.state.administers_central;
            }
            HeaderPress::ToGateway(at) => to_gateway(at, cx),
            HeaderPress::SignOut => {
                cx.state.header_menu = None;
                HubPress::SignOut.handle(cx);
            }
            HeaderPress::Quit => {
                cx.state.header_menu = None;
                cx.state.shell_asks.push(ShellAsk::Quit);
            }
            HeaderPress::Nav(n) => navigate_hub(n, cx),
            HeaderPress::Return => super::over::back(cx),
            HeaderPress::Leave => {
                if let Some(Strip::Seated { index, .. }) = strips::strip(&cx.state.lobby) {
                    RoomPress::LeaveTable(index).handle(cx);
                }
            }
            HeaderPress::LoadPage => crate::settings::store::load_the_page_again(),
            HeaderPress::RetryNow => {
                cx.state.retry_feed = true;
                HubPress::Refresh.handle(cx);
            }
        }
    }
}

/// Back to the account's list of gateways, or out of the one an own account
/// belongs to.
fn switch_gateway(cx: Cx<'_, '_, '_, '_, '_>) {
    cx.state.header_menu = None;
    if !cx.state.central_ready() {
        HubPress::SignOut.handle(cx);
        return;
    }
    let Cx {
        state,
        prefs,
        scrolled,
        mailbox,
        settings,
    } = cx;
    super::clicks::switch_gateway(state, prefs, scrolled, mailbox, settings, None);
}

/// Straight to another of the account's gateways, `at` in the list on screen.
fn to_gateway(at: usize, cx: Cx<'_, '_, '_, '_, '_>) {
    let Cx {
        state,
        prefs,
        scrolled,
        mailbox,
        settings,
    } = cx;
    state.header_menu = None;
    let Some(url) = state.displayed_gateways().get(at).cloned() else {
        return;
    };
    super::clicks::switch_gateway(state, prefs, scrolled, mailbox, settings, Some(url));
}

fn open_tower_badges(cx: Cx<'_, '_, '_, '_, '_>) {
    over::put_away(cx.state, over::To::Page);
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

/// The way into the player's book.
const fn chapter(at: Chapter) -> HubPress {
    HubPress::Book(super::super::home::BookPress::Chapter(at))
}

fn navigate_hub(n: u8, cx: Cx<'_, '_, '_, '_, '_>) {
    if cx.state.lobby.awaiting().is_some() && !cx.state.room_away {
        cx.state.room_away = true;
    }
    let (press, to) = match offered_nav(cx.state).get(usize::from(n)) {
        Some(NavTab::Decks) => (chapter(Chapter::Decks), over::To::Page),
        Some(NavTab::Replays) => (chapter(Chapter::Games), over::To::Page),
        // The lobby itself, and not what lies open there.
        _ => (HubPress::Tab(Hub::Play), over::To::Lobby),
    };
    over::put_away(cx.state, to);
    press.handle(cx);
}

fn toggle(state: &mut LobbyState, menu: HeaderMenu) {
    state.front_menu = false;
    state.header_menu = if state.header_menu == Some(menu) {
        None
    } else {
        Some(menu)
    };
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

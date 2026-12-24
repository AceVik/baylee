//! UI feature-visibility contracts across Offline, Guest, Local-Account, and
//! Central-Account sessions: unavailable features are omitted from headers,
//! menus, sheets, and toolbars rather than offered as failing buttons.

use super::super::header::{HeaderPress, NavTab, offered_nav};
use super::super::replays::ReplaysPress;
#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_client_core::lobby::KeptGuest;
use baylee_client_core::replay::library::SourceFilter;

fn offline_app() -> App {
    let mut app = headless();
    sized(&mut app, 1400.0);
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        let _ = state.lobby.play_offline();
        state.lobby.apply(LobbyEvent::Decks(vec![DeckSummary {
            id: "d1".to_string(),
            name: "Allytifact".to_string(),
            cards: 60,
            ..Default::default()
        }]));
        state.lobby.apply(LobbyEvent::Games(GameListing::default()));
        state.lobby.apply(LobbyEvent::Pool {
            cards: pool_cards(),
            has_text: true,
        });
    }
    settle(&mut app);
    app
}

fn guest_app() -> App {
    let mut app = headless();
    sized(&mut app, 1400.0);
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        state.lobby.apply(LobbyEvent::GuestIn(KeptGuest {
            token: "guest-tok".to_string(),
            handle: "Casper#0007".to_string(),
        }));
        state.lobby.apply(LobbyEvent::Decks(vec![DeckSummary {
            id: "d1".to_string(),
            name: "Allytifact".to_string(),
            cards: 60,
            ..Default::default()
        }]));
        state.lobby.apply(LobbyEvent::Seats(
            baylee_client_core::lobby::resume::Listing::default(),
        ));
        state.lobby.apply(LobbyEvent::Games(GameListing::default()));
    }
    settle(&mut app);
    app
}

#[test]
fn offline_and_guest_sessions_never_offer_contacts_or_challenges_in_header() {
    for mut app in [offline_app(), guest_app()] {
        let state = app.world().resource::<LobbyState>();
        assert!(!state.can_use_contacts());
        assert!(!state.can_enter_challenges());
        assert_eq!(offered_nav(state), super::super::header::NAV);
        assert!(state.chat_header.is_none());

        let found = presses(&mut app);
        assert!(
            !found.contains(&Press::Header(HeaderPress::Friends)),
            "Friends button must not render when contacts are unavailable: {found:?}"
        );
        assert!(
            !found.contains(&Press::Header(HeaderPress::Chat)),
            "Chat button must not render when contacts are unavailable: {found:?}"
        );
    }
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn activities_use_lobby_tiles_and_never_add_an_account_dependent_nav_tab() {
    let mut local = headless();
    sized(&mut local, 1400.0);
    stocked(&mut local);
    app_settle(&mut local);
    let local_nav = offered_nav(local.world().resource::<LobbyState>());
    assert_eq!(local_nav, &[NavTab::Play, NavTab::Decks, NavTab::Replays]);

    let mut central_app = headless();
    sized(&mut central_app, 1400.0);
    {
        let mut state = central_app.world_mut().resource_mut::<LobbyState>();
        central::restored_for_test(&mut state, Vec::new());
    }
    app_settle(&mut central_app);
    assert_eq!(
        offered_nav(central_app.world().resource::<LobbyState>()),
        local_nav
    );
}

fn app_settle(app: &mut App) {
    app.update();
    settle(app);
}

#[test]
fn offline_play_and_create_table_sheet_hide_online_only_controls() {
    let mut app = offline_app();
    let home_presses = presses(&mut app);
    assert!(
        !home_presses.contains(&Press::Shared(SharedPress::Focus(Field::Search))),
        "offline Play must not draw the online table search bar: {home_presses:?}"
    );

    press(&mut app, Press::Play(PlayPress::CreateTable));
    let sheet_presses = presses(&mut app);
    assert!(
        !sheet_presses.contains(&Press::Play(PlayPress::Spectators)),
        "offline CreateTable must hide AllowSpectators: {sheet_presses:?}"
    );
    assert!(
        !sheet_presses.contains(&Press::Shared(SharedPress::Focus(Field::RoomPassword))),
        "offline CreateTable must hide RoomPassword: {sheet_presses:?}"
    );
    assert!(
        !sheet_presses
            .iter()
            .any(|p| matches!(p, Press::Play(PlayPress::StepClock(_)))),
        "offline CreateTable must hide multiplayer turn clock: {sheet_presses:?}"
    );
    let words = labels(&mut app);
    let lang = app.world().resource::<LobbyState>().lobby.lang();
    assert!(
        !words.iter().any(|w| w == Phrase::CreateAccess.text(lang)),
        "offline CreateTable must not draw the Access row: {words:?}"
    );
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn offline_replays_omit_server_source_tabs_while_online_replays_offer_them() {
    let mut offline = offline_app();
    offline
        .world_mut()
        .resource_mut::<LobbyState>()
        .read_book(Chapter::Games);
    app_settle(&mut offline);
    let off_presses = presses(&mut offline);
    assert!(
        !off_presses.contains(&Press::Replays(ReplaysPress::Source(SourceFilter::Online))),
        "offline Replays must not offer an Online source tab: {off_presses:?}"
    );
    assert!(
        !off_presses.contains(&Press::Replays(ReplaysPress::Source(SourceFilter::House))),
        "offline Replays must not offer a redundant House source tab: {off_presses:?}"
    );
    assert!(
        off_presses.contains(&Press::Replays(ReplaysPress::Source(
            SourceFilter::Archived
        ))),
        "offline Replays still offers local Archived filter toggle: {off_presses:?}"
    );

    let mut online = headless();
    sized(&mut online, 1400.0);
    stocked(&mut online);
    online
        .world_mut()
        .resource_mut::<LobbyState>()
        .read_book(Chapter::Games);
    app_settle(&mut online);
    let on_presses = presses(&mut online);
    assert!(
        on_presses.contains(&Press::Replays(ReplaysPress::Source(SourceFilter::Online))),
        "online Replays offers Online source tab: {on_presses:?}"
    );
}

/// A page of the account's games that did not come: said, and it can be asked
/// for again. "Older games" stayed grey for the whole visit before.
#[test]
fn a_page_of_replays_that_did_not_come_can_be_asked_for_again() {
    use crate::lobby::replays::Online;
    use baylee_client_core::replay::words::ReplayPhrase;

    let mut app = headless();
    sized(&mut app, 1400.0);
    stocked(&mut app);
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        state.read_book(Chapter::Games);
        state.replays.local_read = true;
        state.replays.online = Online::Asking(20);
        state.replays.library.online_total = 40;
        let epoch = state.gateway_epoch;
        let mailbox = app.world().resource::<Mailbox>().clone();
        mailbox.0.lock().unwrap().push(Reply::Remote(
            epoch,
            Box::new(Reply::ReplaysUnread { archived: false }),
        ));
    }
    app.update();
    let state = app.world().resource::<LobbyState>();
    assert_eq!(state.replays.online, Online::Read);
    assert_eq!(
        state.lobby.status(),
        ReplayPhrase::OnlineUnread.text(state.lobby.lang())
    );
}

/// A gateway that answers the pages of `GET /replays` with `answers`, one
/// after another, and knows no other question; what it was asked for comes
/// out of the receiver.
fn replay_gateway(
    answers: Vec<(u16, &'static str)>,
) -> (String, std::sync::mpsc::Receiver<String>) {
    use std::io::{Read as _, Write as _};
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
    let base = format!("http://{}", listener.local_addr().expect("addr"));
    let (asked, heard) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let mut answers = answers.into_iter();
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { return };
            let mut raw = Vec::new();
            let mut buf = [0u8; 1024];
            while let Ok(n) = stream.read(&mut buf) {
                raw.extend_from_slice(&buf[..n]);
                if n == 0 || raw.windows(4).any(|w| w == b"\r\n\r\n") {
                    break;
                }
            }
            let text = String::from_utf8_lossy(&raw);
            let line = text.lines().next().unwrap_or_default().to_string();
            let (status, body) = if line.starts_with("GET /replays?offset") {
                let answer = answers.next().unwrap_or((404, "{}"));
                let _ = asked.send(line);
                answer
            } else {
                (404, "{}")
            };
            let _ = write!(
                stream,
                "HTTP/1.1 {status} Answer\r\nContent-Type: application/json\r\n\
                 Content-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
        }
    });
    (base, heard)
}

/// The first page of a visit: a gateway that is too busy for it, or answers
/// with something else, leaves a button to ask again. With nothing held there
/// was none, and the hosted games were missing until the tab was opened anew.
#[test]
fn a_first_page_of_replays_that_was_missed_leaves_a_button_to_ask_again() {
    use crate::lobby::replays::Online;
    use std::time::Duration;

    fn answered(app: &mut App) -> Online {
        for _ in 0..500 {
            app.update();
            let online = app.world().resource::<LobbyState>().replays.online;
            if !matches!(online, Online::Asking(_) | Online::Unasked) {
                return online;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        panic!("the page was never answered");
    }

    let older = Press::Replays(ReplaysPress::Older);
    for missed in [(429, "{}"), (503, "{}"), (200, "no page")] {
        let (base, heard) = replay_gateway(vec![missed, (200, r#"{"games":[],"total":0}"#)]);
        let mut app = headless();
        sized(&mut app, 1400.0);
        stocked(&mut app);
        {
            let mut state = app.world_mut().resource_mut::<LobbyState>();
            state.gateway = base;
            state.replays.local_read = true;
            // Held from an earlier visit: the first page is asked for all the
            // same.
            state.replays.library.online_held = 20;
            state.replays.library.online_total = 20;
            state.read_book(Chapter::Games);
        }
        assert_eq!(answered(&mut app), Online::Missed, "{missed:?}");
        app.update();
        assert!(presses(&mut app).contains(&older), "{missed:?}");

        press(&mut app, older);
        assert_eq!(answered(&mut app), Online::Read);
        app.update();
        assert!(!presses(&mut app).contains(&older));
        for _ in 0..2 {
            let asked = heard.recv_timeout(Duration::from_secs(5)).expect("asked");
            assert!(asked.starts_with("GET /replays?offset=0&"), "{asked}");
        }
    }
}

#[test]
fn deck_history_menu_item_requires_online_gateway_session() {
    let mut offline = offline_app();
    to_decks(&mut offline);
    press(
        &mut offline,
        Press::Shared(SharedPress::OpenMenu(ShellMenu::TableSort)),
    );
    let off_presses = presses(&mut offline);
    assert!(
        !off_presses.contains(&Press::Decks(DecksPress::History(0))),
        "offline deck menu must hide gateway-backed History: {off_presses:?}"
    );

    let mut online = headless();
    sized(&mut online, 1400.0);
    stocked(&mut online);
    to_decks(&mut online);
    press(
        &mut online,
        Press::Shared(SharedPress::OpenMenu(ShellMenu::TableSort)),
    );
    let on_presses = presses(&mut online);
    assert!(
        on_presses.contains(&Press::Decks(DecksPress::History(0))),
        "online deck menu offers History: {on_presses:?}"
    );
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn central_guest_door_suppresses_challenges_and_keeps_play_shortcuts_and_brand_stop() {
    use crate::shellkit::focus::Stop;
    use baylee_client_core::shellkeys::ShellAction;

    let mut app = headless();
    sized(&mut app, 1400.0);
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        central::restored_for_test(&mut state, Vec::new());
        state.lobby.apply(LobbyEvent::GuestIn(KeptGuest {
            token: "guest-tok".to_string(),
            handle: "Casper#0007".to_string(),
        }));
        state.lobby.apply(LobbyEvent::Decks(vec![DeckSummary {
            id: "d1".to_string(),
            name: "Allytifact".to_string(),
            cards: 60,
            ..Default::default()
        }]));
        state.lobby.apply(LobbyEvent::Seats(
            baylee_client_core::lobby::resume::Listing::default(),
        ));
        state.lobby.apply(LobbyEvent::Games(GameListing::default()));
    }
    app_settle(&mut app);

    {
        let state = app.world().resource::<LobbyState>();
        assert!(state.central_ready());
        assert!(state.lobby.guest());
        assert!(!state.can_use_contacts());
        assert!(!state.can_enter_challenges());
        assert!(!state.can_enter_tower());
        assert_eq!(offered_nav(state), super::super::header::NAV);
        assert_eq!(
            super::super::shortcuts::press_for(state, ShellAction::CreateTable),
            Some(Press::Play(PlayPress::CreateTable)),
        );
        assert_eq!(
            super::super::shortcuts::press_for(state, ShellAction::Search),
            Some(Press::Shared(SharedPress::Focus(Field::Search))),
        );
    }

    let brand_tables: Vec<&'static str> = app
        .world_mut()
        .query::<&Stop>()
        .iter(app.world())
        .filter(|s| s.id == "baylee")
        .map(|s| s.table)
        .collect();
    assert!(
        brand_tables.contains(&super::super::orders::PLAY.name)
            && !brand_tables.contains(&super::super::orders::CHALLENGES.name),
        "Central+Guest on Hub::Play must attach brand stop to PLAY, not CHALLENGES: {brand_tables:?}"
    );
}

#[test]
fn settings_account_section_is_offered_only_with_gateway_token_and_falls_back_cleanly() {
    use baylee_client_core::settings_map::Section;

    // 1. Signed-out Front Door: no gateway token -> Account section is hidden.
    let mut fresh = headless();
    {
        let mut state = fresh.world_mut().resource_mut::<LobbyState>();
        assert!(!state.settings_offered(Section::Account));
        state.set_settings_section(Section::Account);
        assert_eq!(state.settings_section(), Section::default());
        state.settings_view.section = Section::Account;
        assert_eq!(state.settings_section(), Section::default());
    }

    // 2. Offline mode: no gateway token -> Account section is hidden.
    let mut offline = offline_app();
    {
        let mut state = offline.world_mut().resource_mut::<LobbyState>();
        assert!(!state.settings_offered(Section::Account));
        state.set_settings_section(Section::Account);
        assert_eq!(state.settings_section(), Section::default());
    }

    // 3. Online Guest: has gateway token -> Account section is offered.
    let mut guest = guest_app();
    {
        let mut state = guest.world_mut().resource_mut::<LobbyState>();
        assert!(state.settings_offered(Section::Account));
        state.set_settings_section(Section::Account);
        assert_eq!(state.settings_section(), Section::Account);
    }

    // 4. Online Registered Gateway Account: has gateway token -> Account section is offered.
    let mut online = headless();
    stocked(&mut online);
    {
        let mut state = online.world_mut().resource_mut::<LobbyState>();
        assert!(state.settings_offered(Section::Account));
        state.set_settings_section(Section::Account);
        assert_eq!(state.settings_section(), Section::Account);
    }
}

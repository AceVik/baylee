//! The table screen: the listing, the chairs in a room, and taking one. A table that is full offers no join, one this seat is waiting at is announced and never sat at, a rematch room asks to be played rather than readied, and a listing still in flight when the seat was granted must not dial a second time. Offline is the same screen with this process answering the requests, so it is pressed through here as well — from the offline button to a room of four, a chair moved onto a side, ready, start, and a host installed at the end of it — together with the three gateway controls it must not draw, since a search, a refresh and a room password are all questions about other people. Leaving the game again is the end screen's part.

#[allow(clippy::wildcard_imports)] // this module's own vocabulary
use super::*;
use baylee_client_core::lobby::play::ClockChoice;

mod drag;
mod room;

#[test]
#[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
fn online_agent_menu_preserves_host_consent_and_adapter_choice() {
    use crate::lobby::room::{api, mcp};
    use baylee_client_core::lobby::{McpOffer, McpOfferAction as Action};
    let id = uuid::Uuid::now_v7();
    let menu = |host: bool, offered: bool, approved: bool, via_api: bool| {
        let mut app = llm_deck_room(false, host);
        {
            let mut state = app.world_mut().resource_mut::<LobbyState>();
            let mut games = state.lobby.games().to_vec();
            games[0].seats[1] = GameSeat {
                seat: 1,
                mcp_offer: offered.then_some(McpOffer {
                    id,
                    from: if host { 2 } else { 0 },
                    approved,
                    api: via_api,
                }),
                ..Default::default()
            };
            games[0].seats.push(GameSeat {
                seat: 2,
                taken: true,
                host: !host,
                ..Default::default()
            });
            state.lobby.apply(LobbyEvent::Games(GameListing::of(games)));
        }
        app.update();
        press(
            &mut app,
            Press::Shared(SharedPress::OpenMenu(ShellMenu::Seat(1))),
        );
        app.update();
        presses(&mut app)
    };
    let mcp = Press::Room(RoomPress::Mcp(mcp::Press::Pair(1)));
    let api = Press::Room(RoomPress::Api(api::Press::Open(1)));
    let decide = |action| Press::Room(RoomPress::McpOffer(1, action));
    let initial = menu(false, false, false, false);
    assert!(initial.contains(&decide(Action::OfferApi)));
    assert!(initial.contains(&decide(Action::OfferMcp)));
    assert!(!initial.contains(&mcp) && !initial.contains(&api));
    assert!(!initial.contains(&Press::Room(RoomPress::LifeOverride(1))));
    for via_api in [false, true] {
        for host in [false, true] {
            let pending = menu(host, true, false, via_api);
            assert!(pending.contains(&decide(Action::Dismiss { id })));
            assert_eq!(pending.contains(&decide(Action::Approve { id })), host);
            assert!(!pending.contains(&mcp) && !pending.contains(&api));
        }
        let approved = menu(false, true, true, via_api);
        assert_eq!(approved.contains(&api), via_api);
        assert_eq!(approved.contains(&mcp), !via_api);
    }
}

#[test]
fn touch_create_explains_the_details_without_hover() {
    let mut app = headless();
    stocked(&mut app);
    let mut phone = Window::default();
    phone.resolution.set(844., 390.);
    app.world_mut().spawn(phone);
    app.insert_resource(crate::shellkit::InputClass::Touch)
        .insert_resource(UiScale(390. / 720.));
    app.update();
    press(&mut app, Press::Play(PlayPress::CreateTable));
    press(&mut app, Press::Play(PlayPress::Details));
    let lang = app.world().resource::<LobbyState>().lobby.lang();
    for action in [
        PlayPress::Life(-1),
        PlayPress::Life(1),
        PlayPress::StepClock(true),
    ] {
        let hit = press_target(&mut app, Press::Play(action));
        let node = app.world().get::<Node>(hit).unwrap();
        for size in [node.min_height, node.min_width] {
            assert!(
                matches!(size, Val::Px(n) if n * (390. / 720.) >= 32.),
                "{action:?}: {size:?}"
            );
        }
    }
    let text = labels(&mut app);
    for wanted in [
        Phrase::TableWatchOn.text(lang),
        Phrase::TableTimeFormat.text(lang),
        "1–999",
    ] {
        assert!(text.iter().any(|label| label == wanted), "{wanted}");
    }
    press(&mut app, Press::Play(PlayPress::Spectators));
    let text = labels(&mut app);
    assert!(
        text.iter()
            .any(|label| label == Phrase::TableWatchOff.text(lang))
    );
    assert!(
        !text
            .iter()
            .any(|label| label == Phrase::TableWatchOn.text(lang))
    );
}

#[test]
fn create_shortcuts_use_the_gateways_order_and_keep_single_steps() {
    let mut app = headless();
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        state.lobby.apply(LobbyEvent::LoggedIn {
            token: "tok".into(),
            username: None,
        });
        state.lobby.apply(LobbyEvent::Decks(Vec::new()));
        state.lobby.apply(LobbyEvent::Games(GameListing::default()));
        let mut clocks = baylee_client_core::lobby::play::known_clocks();
        clocks.reverse();
        clocks.truncate(6);
        state.lobby.set_clocks(clocks);
    }
    app.update();
    press(&mut app, Press::Play(PlayPress::CreateTable));
    press(&mut app, Press::Play(PlayPress::Details));
    for action in [
        PlayPress::LifePreset(60),
        PlayPress::Life(-1),
        PlayPress::ClockPreset(5),
        PlayPress::StepClock(true),
    ] {
        tap_control(&mut app, &format!("visible {action:?}"), |p| {
            *p == Press::Play(action)
        });
    }
    let state = app.world().resource::<LobbyState>();
    let (draft, _) = state.play.sheet.as_ref().unwrap();
    assert_eq!(draft.life, 59);
    assert_eq!(draft.clock, ClockChoice::Preset(4));
    assert_eq!(state.lobby.field(Field::TableLife), "59");
    assert_eq!(state.lobby.field(Field::TableTime), "15:00");
}

#[test]
fn create_sends_the_exact_custom_duration_or_a_named_preset() {
    use baylee_client_core::lobby::play::TableDraft;
    for secs in [0, 10, 77, 180, 3599, 3600] {
        let mut app = headless();
        stocked(&mut app);
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        let draft = TableDraft {
            clock: ClockChoice::from_seconds(secs, &state.lobby.clocks()).unwrap(),
            ..TableDraft::default()
        };
        let request = state.lobby.open_table(&draft).unwrap();
        let (http, _) = build("http://gw", None, "de", request);
        let json = body(&http);
        if let Some(name) = match secs {
            0 => Some("untimed"),
            180 => Some("classic"),
            3600 => Some("marathon"),
            _ => None,
        } {
            assert_eq!(json["clock"], name);
            assert!(json.get("decision_timeout_secs").is_none());
        } else {
            assert_eq!(json["decision_timeout_secs"], secs);
            assert!(json.get("clock").is_none());
        }
        assert!(json.get("reconnect_window_secs").is_none());
    }
}

#[test]
fn create_values_replace_on_focus_and_reject_invalid_submissions() {
    let mut app = headless();
    stocked(&mut app);
    app.update();
    press(&mut app, Press::Play(PlayPress::CreateTable));
    app.update();
    press(&mut app, Press::Play(PlayPress::Details));
    app.update();
    let enter = |app: &mut App, field: Field, input: &str| {
        press(app, Press::Shared(SharedPress::Focus(field)));
        for ch in input.chars() {
            app.world_mut().write_message(typed(ch));
        }
        app.update();
        app.world_mut()
            .write_message(pressed(KeyCode::Enter, Key::Enter));
        app.update();
        assert!(app.world().resource::<LobbyState>().play.sheet.is_some());
    };
    enter(&mut app, Field::TableLife, "37");
    enter(&mut app, Field::TableTime, "90");
    press(&mut app, Press::Play(PlayPress::MulliganPreset(6)));
    let state = app.world().resource::<LobbyState>();
    let (draft, _) = state.play.sheet.as_ref().unwrap();
    assert_eq!(draft.spectators, None);
    assert_eq!((draft.life, draft.mulligans), (37, 6));
    assert_eq!(draft.clock.seconds(&state.lobby.clocks()), Some(90));
    assert_eq!(state.lobby.field(Field::TableTime), "1:30");
    enter(&mut app, Field::TableTime, "1:17");
    let state = app.world().resource::<LobbyState>();
    let (draft, _) = state.play.sheet.as_ref().unwrap();
    assert_eq!(draft.clock, ClockChoice::Seconds(77));
    assert_eq!(state.lobby.field(Field::TableTime), "1:17");
    press(&mut app, Press::Play(PlayPress::Spectators));
    for (field, invalid, reset) in [
        (Field::TableLife, "1000", PlayPress::LifePreset(40)),
        (Field::TableTime, "1:xx", PlayPress::ClockPreset(0)),
    ] {
        press(&mut app, Press::Play(PlayPress::MulliganPreset(2)));
        enter(&mut app, field, invalid);
        let open = press_target(&mut app, Press::Play(PlayPress::Open));
        assert!(
            app.world()
                .get::<crate::shellkit::controls::Disabled>(open)
                .is_some()
        );
        press(&mut app, Press::Play(PlayPress::Open));
        assert!(app.world().resource::<LobbyState>().play.sheet.is_some());
        press(&mut app, Press::Play(reset));
        let open = press_target(&mut app, Press::Play(PlayPress::Open));
        assert!(
            app.world()
                .get::<crate::shellkit::controls::Disabled>(open)
                .is_none()
        );
    }
    let state = app.world().resource::<LobbyState>();
    let (draft, _) = state.play.sheet.as_ref().unwrap();
    assert_eq!(draft.spectators, Some(false));
    assert_eq!(
        (draft.life, draft.mulligans, draft.clock),
        (40, 2, ClockChoice::Preset(0))
    );
}

#[test]
fn an_empty_search_has_a_working_way_back_to_all_tables() {
    let mut app = headless();
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        state.lobby.apply(LobbyEvent::LoggedIn {
            token: "tok".into(),
            username: None,
        });
        state.lobby.apply(LobbyEvent::Decks(Vec::new()));
        state.lobby.apply(LobbyEvent::Games(GameListing::default()));
        state.lobby.set_field(Field::Search, "an absent table");
    }
    app.update();
    assert!(
        presses(&mut app).contains(&Press::Play(PlayPress::CreateTable)),
        "room creation works before choosing a deck"
    );
    tap_control(&mut app, "clear the table search", |p| {
        *p == Press::Play(PlayPress::ClearSearch)
    });
    assert_eq!(
        app.world()
            .resource::<LobbyState>()
            .lobby
            .field(Field::Search),
        ""
    );
    // The fresh response restores the first-deck invitation, not an empty
    // search and not an enabled action that would try to host without a deck.
    app.world_mut()
        .resource_mut::<LobbyState>()
        .lobby
        .apply(LobbyEvent::Games(GameListing::default()));
    app.update();
    assert!(labels(&mut app).contains(&Phrase::ShellNoOneWaiting.text(Lang::En).to_owned()));
    assert!(labels(&mut app).contains(&Phrase::RankedModeEntry.text(Lang::En).to_owned()));
    assert!(!presses(&mut app).contains(&Press::Play(PlayPress::ChangeDeck)));
    assert!(presses(&mut app).contains(&Press::Play(PlayPress::CreateTable)));
    assert!(!presses(&mut app).contains(&Press::Play(PlayPress::ClearSearch)));
}

#[test]
fn the_table_screen_builds_once_there_is_a_deck() {
    let mut app = headless();
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        state.lobby.apply(LobbyEvent::LoggedIn {
            token: "tok".to_string(),
            username: None,
        });
        state.lobby.apply(LobbyEvent::Decks(vec![DeckSummary {
            id: "d1".to_string(),
            name: "Allytifact".to_string(),
            cards: 96,
            copies: 100,
            sideboard: 2,
            side_copies: 4,
            commanders: Vec::new(),
            ..Default::default()
        }]));
        state
            .lobby
            .apply(LobbyEvent::Games(GameListing::of(vec![GameSummary {
                id: "0123456789abcdef".to_string(),
                state: "waiting".to_string(),
                seats: vec![
                    GameSeat {
                        seat: 0,
                        taken: true,
                        ..GameSeat::default()
                    },
                    GameSeat {
                        seat: 1,
                        taken: false,
                        ..GameSeat::default()
                    },
                ],
                ..GameSummary::default()
            }])));
    }
    app.update();
    assert!(labels(&mut app).contains(&Phrase::RankedTitle.text(Lang::En).to_owned()));
    assert!(!labels(&mut app).contains(&Phrase::DiscoveryGateway.text(Lang::En).to_owned()));
    assert!(!labels(&mut app).iter().any(|text| text == "Allytifact"));
    let found = presses(&mut app);
    for wanted in [
        // Signing out is in the account pill's menu (the shell design, §2.1).
        Press::Header(super::super::header::HeaderPress::Account),
        Press::Play(PlayPress::CreateTable),
        Press::Play(PlayPress::Join(0)),
        // The chairs of a waiting table are drawn for everyone, so a
        // player can take the one they want rather than whichever the
        // gateway would have handed them.
    ] {
        assert!(found.contains(&wanted), "{wanted:?} missing from {found:?}");
    }
}

/// A running table with this player's chair, laid out with the shipped fonts.
fn returning_game(width: f32, height: f32, lang: &str) -> App {
    let (mut app, fonts) = crate::face::testing::layout_app();
    app.init_resource::<Assets<Mesh>>()
        .init_resource::<Assets<bevy::mesh::skinning::SkinnedMeshInverseBindposes>>()
        .init_asset::<bevy::shader::Shader>()
        .add_plugins(bevy::camera::visibility::VisibilityPlugin)
        .add_plugins(bevy::state::app::StatesPlugin)
        .init_state::<DuelPhase>()
        .add_message::<DuelCommand>()
        .add_message::<KeyboardInput>()
        .add_message::<PointerClick>()
        .add_message::<PointerScroll>()
        .add_message::<PointerDrag>()
        .add_message::<PointerDragEnd>()
        .insert_resource(fonts)
        .init_resource::<ButtonInput<KeyCode>>()
        .add_plugins(LobbyPlugin);
    {
        let mut state = LobbyState::from_settings(crate::settings::ClientSettings {
            lang: lang.to_string(),
            ..crate::settings::ClientSettings::default()
        });
        state.gateway.clear();
        state.gateway_selected = true;
        state.lobby.set_gateway_ready(true);
        state.lobby.set_registration(Registration::Open);
        state.probes.insert(
            baylee_client_core::lobby::gateway_list::PINNED.to_string(),
            Probe::Asking,
        );
        state.lobby.apply(LobbyEvent::LoggedIn {
            token: "tok".into(),
            username: None,
        });
        state.lobby.apply(LobbyEvent::Decks(vec![DeckSummary {
            id: "d1".into(),
            name: "Deck".into(),
            ..Default::default()
        }]));
        state
            .lobby
            .apply(LobbyEvent::Games(GameListing::of(vec![GameSummary {
                id: "g".into(),
                state: "playing".into(),
                seats: vec![GameSeat {
                    seat: 0,
                    taken: true,
                    you: true,
                    ready: true,
                    ..GameSeat::default()
                }],
                ..GameSummary::default()
            }])));
        *app.world_mut().resource_mut::<LobbyState>() = state;
    }
    let mut window = Window::default();
    window.resolution.set(width, height);
    app.world_mut().spawn(window);
    app.update();
    app.update();
    app
}

/// Report `01a16cc3`: the way back to a running game is a compact action in
/// the row, not a separate 132-pixel block. Its hit area stays at least 44 px.
#[test]
fn return_to_game_is_compact_in_both_languages_and_desktop_sizes() {
    for lang in ["en", "de"] {
        for (width, height) in [(960.0, 584.0), (1728.0, 1052.0)] {
            let mut app = returning_game(width, height, lang);
            let mut query = app.world_mut().query::<(&Press, &Node, &ComputedNode)>();
            let (node, computed) = query
                .iter(app.world())
                .find_map(|(press, node, computed)| {
                    matches!(press, Press::Play(PlayPress::Return)).then_some((node, computed))
                })
                .expect("the running table offers its way back");
            assert_eq!(node.width, Val::Auto, "the wide action width returned");
            let logical = computed.size() * computed.inverse_scale_factor();
            assert!(
                logical.x < 132.0,
                "{lang} at {width}x{height}: {} px wide",
                logical.x
            );
            assert!(
                logical.x >= 44.0 && logical.y >= 44.0,
                "{lang} at {width}x{height}: hit area shrank to {logical}"
            );
        }
    }
}

#[test]
fn waiting_table_says_return_to_table_while_playing_table_says_return_to_game() {
    for (lang, expected_waiting, expected_playing) in [
        (
            Lang::En,
            Phrase::ShellReturnToTable.text(Lang::En),
            Phrase::ShellReturnToGame.text(Lang::En),
        ),
        (
            Lang::De,
            Phrase::ShellReturnToTable.text(Lang::De),
            Phrase::ShellReturnToGame.text(Lang::De),
        ),
    ] {
        for (state_name, expected, forbidden) in [
            ("waiting", expected_waiting, expected_playing),
            ("playing", expected_playing, expected_waiting),
        ] {
            let mut app = headless();
            {
                let mut state = app.world_mut().resource_mut::<LobbyState>();
                state.lobby.set_lang(lang);
                state.lobby.apply(LobbyEvent::LoggedIn {
                    token: "tok".into(),
                    username: None,
                });
                state
                    .lobby
                    .apply(LobbyEvent::Games(GameListing::of(vec![GameSummary {
                        id: "table-1".into(),
                        name: "Test table".into(),
                        state: state_name.into(),
                        yours: true,
                        seats: vec![
                            GameSeat {
                                seat: 0,
                                taken: true,
                                you: true,
                                ready: true,
                                ..GameSeat::default()
                            },
                            GameSeat {
                                seat: 1,
                                taken: false,
                                ..GameSeat::default()
                            },
                        ],
                        ..GameSummary::default()
                    }])));
            }
            settle(&mut app);
            let words = labels(&mut app);
            assert!(
                words.iter().any(|w| w == expected),
                "{lang:?} {state_name}: expected '{expected}' in {words:?}"
            );
            assert!(
                !words.iter().any(|w| w == forbidden),
                "{lang:?} {state_name}: unexpected '{forbidden}' in {words:?}"
            );
        }
    }
}

#[test]
fn giant_controls_open_a_paired_room_and_preserve_its_rules_on_edit() {
    use baylee_client_core::lobby::play::{Decks, Kind};
    let mut app = headless();
    app.world_mut().resource_mut::<LobbyState>().offline =
        Some(super::offline::Offline::without_a_file());
    tap_control(&mut app, "play offline", |p| {
        *p == Press::Front(FrontPress::PlayOffline)
    });
    press(&mut app, Press::Play(PlayPress::CreateTable));
    tap_control(&mut app, "Giant", |p| {
        *p == Press::Play(PlayPress::Kind(Kind::Giant))
    });
    // It takes four seats and no other number.
    let seats: Vec<Press> = presses(&mut app)
        .into_iter()
        .filter(|p| matches!(p, Press::Play(PlayPress::Players(_))))
        .collect();
    assert_eq!(seats, [Press::Play(PlayPress::Players(4))]);
    press(&mut app, Press::Play(PlayPress::Details));
    assert!(
        !presses(&mut app)
            .iter()
            .any(|p| matches!(p, Press::Play(PlayPress::Life(_))))
    );
    {
        let state = app.world().resource::<LobbyState>();
        let draft = &state.play.sheet.as_ref().unwrap().0;
        let known = state.lobby.admittable_formats();
        let lit = draft.decks(&known).into_iter().find(|(_, on)| *on);
        assert_eq!(lit.unwrap().0, Decks::Of("commander".into()));
        assert_eq!(draft.life, 60, "a pair of commanders shares sixty");
    }
    tap_control(&mut app, "Commander life", |p| {
        *p == Press::Play(PlayPress::LifePreset(60))
    });
    tap_control(&mut app, "open table", |p| {
        *p == Press::Play(PlayPress::Open)
    });
    let state = app.world().resource::<LobbyState>();
    let game = &state.lobby.games()[0];
    assert!(game.setup.two_headed_giant);
    assert_eq!(game.setup.starting_life, 60);
    assert_eq!(
        game.seats.iter().map(|s| s.team).collect::<Vec<_>>(),
        [Some(1), Some(1), Some(2), Some(2)]
    );
    tap_control(&mut app, "edit rules", |p| {
        *p == Press::Room(RoomPress::EditRules)
    });
    let state = app.world().resource::<LobbyState>();
    let (draft, editing) = state.play.sheet.as_ref().unwrap();
    assert!(*editing);
    assert_eq!(draft.kind, Kind::Giant);
    assert_eq!(draft.life, 60);
}

/// Offline play, pressed all the way through to a table.
///
/// Every decision in this sequence has a test of its own — the lobby's
/// screens, the performer's room, the preset the start button builds — and
/// not one of them says the buttons are wired to any of it. This is the path
/// a player's finger takes: the same `clicks` system, the same mailbox a
/// gateway's answers would arrive through, and at the end a host actually
/// installed for a table of four.
#[test]
fn offline_play_can_be_pressed_all_the_way_to_a_table() {
    let mut app = headless();
    app.world_mut().resource_mut::<LobbyState>().offline =
        Some(super::offline::Offline::without_a_file());

    tap_control(&mut app, "play offline", |p| {
        *p == Press::Front(FrontPress::PlayOffline)
    });
    assert_eq!(
        *app.world().resource::<LobbyState>().lobby.screen(),
        Screen::Table,
        "offline play opens the table screen, not a duel"
    );

    // The sheet opens a table of four (the Commander template's).
    open_a_table(&mut app);
    {
        let state = app.world().resource::<LobbyState>();
        let room = state.lobby.games().first().expect("the room is listed");
        assert_eq!(room.seats.len(), 4);
        assert!(!state.connected, "nothing has started yet");
    }

    // A chair moved onto a side, to prove the room's own controls reach the
    // performer and not only the two buttons that open and close it.
    tap_control(&mut app, "open chair details", |p| {
        *p == Press::Room(RoomPress::Inspect(0))
    });
    tap_control(&mut app, "chair one onto a side", |p| {
        matches!(p, Press::Room(RoomPress::SeatTeam(0, 0, 1)))
    });
    assert_eq!(
        app.world().resource::<LobbyState>().lobby.games()[0].seats[0].team,
        Some(1)
    );

    assert!(
        !presses(&mut app)
            .iter()
            .any(|p| matches!(p, Press::Room(RoomPress::Ready(..)))),
        "the host starts directly"
    );
    tap_control(&mut app, "the start button", |p| {
        *p == Press::Room(RoomPress::StartRoom(0))
    });

    let state = app.world().resource::<LobbyState>();
    let Screen::Seated(handover) = state.lobby.screen() else {
        panic!("the start button seats you: {:?}", state.lobby.screen())
    };
    assert!(handover.local, "and the game it seats you at runs here");
    assert!(state.connected, "with a host installed for it");
    assert!(app.world().contains_resource::<InstalledHost>());
}

#[test]
fn room_tab_visits_only_expanded_inputs_in_both_directions() {
    let mut app = headless();
    hold_the_clock(&mut app);
    app.world_mut().resource_mut::<LobbyState>().offline =
        Some(super::offline::Offline::without_a_file());
    tap_control(&mut app, "play offline", |p| {
        *p == Press::Front(FrontPress::PlayOffline)
    });
    open_a_table(&mut app);
    // Every field the caret visits on a whole round of Tab, either way: the
    // kit's walker over the room's stops (`lobby::orders::ROOM`).
    let round = |app: &mut App, backwards: bool| {
        let mut seen = Vec::new();
        for _ in 0..40 {
            if backwards {
                app.world_mut()
                    .resource_mut::<ButtonInput<KeyCode>>()
                    .press(KeyCode::ShiftLeft);
            }
            app.world_mut()
                .resource_mut::<Messages<KeyboardInput>>()
                .write(pressed(KeyCode::Tab, Key::Tab));
            app.update();
            app.world_mut()
                .resource_mut::<ButtonInput<KeyCode>>()
                .release(KeyCode::ShiftLeft);
            let state = app.world().resource::<LobbyState>();
            if state.lobby.typing_here() {
                let field = state.lobby.focus();
                if !seen.contains(&field) {
                    seen.push(field);
                }
            }
        }
        seen
    };
    // The room draws no box until a drawer is open: a round of Tab types
    // into nothing (the room's name is the Create-table sheet's, WP2).
    assert_eq!(round(&mut app, false), Vec::<Field>::new());
    assert_eq!(round(&mut app, true), Vec::<Field>::new());
    open_drawer(&mut app, 1);
    assert_eq!(round(&mut app, false), vec![Field::RoomBoard(1)]);
    assert_eq!(round(&mut app, true), vec![Field::RoomBoard(1)]);
    // The drawer stays open through Edit rules.
    five_lands(&mut app);
    tap_control(&mut app, "edit a starting card", |p| {
        *p == Press::Room(RoomPress::RoomCardEdit(1, 0))
    });
    let both = round(&mut app, false);
    assert!(
        both.contains(&Field::RoomBoard(1))
            && both.contains(&Field::RoomCounter)
            && both.len() == 2,
        "{both:?}"
    );
    open_drawer(&mut app, 1);
    assert_eq!(round(&mut app, true), Vec::<Field>::new());
}

/// A still clock for a test that presses Apply in an open room. The room's
/// two-second re-read of the table list (`systems::watch`; offline there is
/// no feed) marks the lobby busy for a few frames, and an Apply pressed in
/// one of them is refused: on the wall clock those frames fell wherever a
/// loaded machine put them.
fn hold_the_clock(app: &mut App) {
    app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
        std::time::Duration::ZERO,
    ));
}

#[test]
fn keyboard_follows_the_player_and_a_custom_house_swap_waits_for_the_host() {
    use crate::lobby::room::{places::Action, presets::Action as Preset};
    use baylee_protocol::seating::SeatAction;
    let mut app = seated_in_a_room();
    hold_the_clock(&mut app);
    for action in [
        Preset::Open(None),
        Preset::Target(0),
        Preset::Life(30),
        Preset::Take,
    ] {
        tap_control(&mut app, "prepare P1", |p| {
            *p == Press::Room(RoomPress::Preset(action))
        });
    }
    tap_control(&mut app, "save draft", |p| {
        *p == Press::Room(RoomPress::SaveRoom(false))
    });
    for _ in 0..5 {
        app.update();
    }
    let choose =
        |app: &mut App, a| tap_control(app, "seating", |p| *p == Press::Room(RoomPress::Places(a)));
    let submit = |app: &mut App, action| {
        tap_control(
            app,
            "placement decision",
            |p| matches!(p,Press::Room(RoomPress::Places(Action::Submit(cmd))) if cmd.action==action),
        );
        for _ in 0..5 {
            app.update();
        }
    };
    choose(&mut app, Action::Toggle);
    choose(&mut app, Action::Destination(1));
    submit(&mut app, SeatAction::Choose);
    let state = app.world().resource::<LobbyState>();
    assert_eq!(state.lobby.awaiting().unwrap().seat, 0);
    assert!(state.lobby.games()[0].places.as_ref().unwrap().offers[0].setup);
    submit(&mut app, SeatAction::Follow);
    let state = app.world().resource::<LobbyState>();
    let game = &state.lobby.games()[0];
    assert_eq!(state.lobby.awaiting().unwrap().seat, 1);
    assert!(game.seats[1].you && game.seats[1].host);
    assert_eq!(game.seats[0].kind, baylee_client_core::lobby::SeatKind::Ai);
    assert_eq!(game.setup.seats[1].life, Some(30));
    assert!(!state.lobby.room_dirty());
    choose(&mut app, Action::Destination(0));
    submit(&mut app, SeatAction::SwapSetup);
    let state = app.world().resource::<LobbyState>();
    assert_eq!(state.lobby.games()[0].setup.seats[0].life, Some(30));
    assert_eq!(state.lobby.awaiting().unwrap().seat, 1);
    assert!(!state.lobby.room_dirty());
    tap_control(&mut app, "start after moving", |p| {
        *p == Press::Room(RoomPress::StartRoom(0))
    });
    let state = app.world().resource::<LobbyState>();
    assert!(matches!(state.lobby.screen(),Screen::Seated(h) if h.local && h.seat==1));
    assert!(app.world().contains_resource::<InstalledHost>());
}

#[test]
fn a_listing_while_the_first_chair_is_pending_does_not_cancel_the_split() {
    let mut app = headless();
    hold_the_clock(&mut app);
    app.world_mut().resource_mut::<LobbyState>().offline =
        Some(super::offline::Offline::without_a_file());
    tap_control(&mut app, "offline", |p| {
        *p == Press::Front(FrontPress::PlayOffline)
    });
    open_a_table(&mut app);
    let mailbox = app.world().resource::<Mailbox>().clone();
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        state.teams_edit = true;
        crate::lobby::room::teams::arrange(&mut state, &mailbox, 2);
        assert!(state.team_batch.is_some());
        crate::lobby::room::teams::advance(&mut state, &mailbox);
        assert!(state.team_batch.is_some());
    }
    for _ in 0..15 {
        app.update();
    }
    let state = app.world().resource::<LobbyState>();
    let teams: Vec<_> = state.lobby.games()[0]
        .seats
        .iter()
        .map(|s| s.team)
        .collect();
    assert_eq!(teams, [Some(1), Some(2), Some(1), Some(2)]);
    assert!(state.team_batch.is_none());
}

#[test]
fn a_move_that_fails_after_one_chair_restores_the_original_teams() {
    let mut app = headless();
    hold_the_clock(&mut app);
    app.world_mut().resource_mut::<LobbyState>().offline =
        Some(super::offline::Offline::without_a_file());
    tap_control(&mut app, "offline", |p| {
        *p == Press::Front(FrontPress::PlayOffline)
    });
    open_a_table(&mut app);
    let mailbox = app.world().resource::<Mailbox>().clone();
    let teams = |state: &LobbyState| {
        state.lobby.games()[0]
            .seats
            .iter()
            .map(|s| s.team)
            .collect::<Vec<_>>()
    };
    let original = teams(app.world().resource::<LobbyState>());
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        state.teams_edit = true;
        crate::lobby::room::teams::arrange(&mut state, &mailbox, 2);
    }
    // The change reached the table but the reply did not reach the host.
    let mut replies = mailbox.0.lock().unwrap();
    assert!(matches!(
        replies.pop(),
        Some(Reply::Event(LobbyEvent::Moved))
    ));
    replies.push(Reply::Event(LobbyEvent::Failed("test".into())));
    drop(replies);
    for _ in 0..15 {
        app.update();
    }
    let state = app.world().resource::<LobbyState>();
    assert_eq!(teams(state), original);
    assert!(state.team_batch.is_none());
}

#[test]
fn host_splits_the_room_and_applies_starting_cards_to_one_team() {
    use crate::lobby::room::presets::Action;
    let mut app = headless();
    hold_the_clock(&mut app);
    app.world_mut().resource_mut::<LobbyState>().offline =
        Some(super::offline::Offline::without_a_file());
    tap_control(&mut app, "offline", |p| {
        *p == Press::Front(FrontPress::PlayOffline)
    });
    open_a_table(&mut app);
    press(&mut app, Press::Room(RoomPress::SetTeams));
    tap_control(&mut app, "split into two teams", |p| {
        *p == Press::Room(RoomPress::Balance(2))
    });
    for _ in 0..15 {
        app.update();
    }
    let state = app.world().resource::<LobbyState>();
    let teams = state.lobby.games()[0]
        .seats
        .iter()
        .map(|s| s.team)
        .collect::<Vec<_>>();
    assert_eq!(teams, [Some(1), Some(2), Some(1), Some(2)]);
    assert!(state.team_batch.is_none());
    let pick = |app: &mut App, a| {
        tap_control(app, "preset control", |p| {
            *p == Press::Room(RoomPress::Preset(a))
        });
    };
    pick(&mut app, Action::Open(None));
    pick(&mut app, Action::Team(2));
    pick(&mut app, Action::Lands);
    assert!(!app.world().resource::<LobbyState>().lobby.room_dirty());
    pick(&mut app, Action::Take);
    let state = app.world().resource::<LobbyState>();
    let setup = &state.lobby.room_draft().unwrap().setup;
    assert_eq!(
        setup
            .seats
            .iter()
            .map(|s| s.permanents.len())
            .collect::<Vec<_>>(),
        [0, 5, 0, 5]
    );
    pick(&mut app, Action::Undo);
    assert!(!app.world().resource::<LobbyState>().lobby.room_dirty());
    pick(&mut app, Action::Life(30));
    pick(&mut app, Action::Take);
    tap_control(&mut app, "save draft", |p| {
        *p == Press::Room(RoomPress::SaveRoom(false))
    });
    let state = app.world().resource::<LobbyState>();
    let setup = &state.lobby.games()[0].setup;
    assert_eq!(
        setup.seats.iter().map(|s| s.life).collect::<Vec<_>>(),
        [None, Some(30), None, Some(30)]
    );
}

/// Opens (or shuts) a seat's drawer the way the host does: its `⋯`, then
/// Starting position.
fn open_drawer(app: &mut App, seat: u8) {
    press(
        app,
        Press::Shared(SharedPress::OpenMenu(ShellMenu::Seat(seat))),
    );
    app.update();
    tap_control(app, "starting position", |p| {
        *p == Press::Room(RoomPress::RoomSetup(seat))
    });
}

/// Five lands on every seat's board, as the host's assistant gives them, and
/// the room saved through Edit rules (WP2).
fn five_lands(app: &mut App) {
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        let lobby = &mut state.lobby;
        let id = lobby.games()[0].id.clone();
        let (chairs, before) = {
            let room = lobby.room_draft().expect("the host's room");
            (room.chairs, room.setup.clone())
        };
        let lands = client_core::lobby::room::StartChange::Rules {
            life: None,
            mulligans: None,
            lands: true,
        };
        let everyone = u8::try_from((1_u16 << chairs) - 1).expect("eight seats at most");
        let next = lands.preview(&before, chairs, everyone).expect("they fit");
        assert!(lobby.stage_start(&id, chairs, &before, next));
    }
    press(app, Press::Room(RoomPress::EditRules));
    app.update();
    tap_control(app, "apply", |p| *p == Press::Play(PlayPress::Open));
}

#[test]
fn starting_cards_expand_per_seat_without_losing_the_draft_or_hidden_focus() {
    let mut app = headless();
    hold_the_clock(&mut app);
    app.world_mut().resource_mut::<LobbyState>().offline =
        Some(super::offline::Offline::without_a_file());
    tap_control(&mut app, "play offline", |p| {
        *p == Press::Front(FrontPress::PlayOffline)
    });
    open_a_table(&mut app);
    assert!(!presses(&mut app).contains(&Press::Shared(SharedPress::Focus(Field::RoomBoard(0)))));
    // A nonempty preset stays visible as a count even while its editor is shut.
    five_lands(&mut app);
    assert!(
        labels(&mut app)
            .iter()
            .any(|s| s.contains("Starting cards · 5"))
    );
    open_drawer(&mut app, 0);
    tap_control(&mut app, "focus card search", |p| {
        *p == Press::Shared(SharedPress::Focus(Field::RoomBoard(0)))
    });
    app.world_mut()
        .resource_mut::<LobbyState>()
        .lobby
        .set_field(Field::RoomBoard(0), "island");
    open_drawer(&mut app, 1);
    let controls = presses(&mut app);
    assert!(!controls.contains(&Press::Shared(SharedPress::Focus(Field::RoomBoard(0)))));
    assert!(controls.contains(&Press::Shared(SharedPress::Focus(Field::RoomBoard(1)))));
    let state = app.world().resource::<LobbyState>();
    // Never the hidden box: seat one's board search is gone with its drawer.
    assert!(!matches!(
        state.lobby.focus(),
        Field::RoomBoard(0) | Field::RoomCounter | Field::RoomName
    ));
    assert_eq!(state.lobby.field(Field::RoomBoard(0)), "island");
    assert_eq!(
        state.lobby.room_draft().unwrap().setup.seats[0]
            .permanents
            .len(),
        5
    );
    open_drawer(&mut app, 1);
    assert!(!presses(&mut app).contains(&Press::Shared(SharedPress::Focus(Field::RoomBoard(1)))));
}

/// And the one-tap duel is one tap.
///
/// `mode: "ai"` seats you at once — the lobby takes that handover straight
/// to the table without waiting for anybody — so a performer that opened a
/// room and started nothing would hand over a seat with no game behind it,
/// and this button would fail every single press.
#[test]
fn playing_the_house_offline_is_still_one_press() {
    let mut app = headless();
    app.world_mut().resource_mut::<LobbyState>().offline =
        Some(super::offline::Offline::without_a_file());

    tap_control(&mut app, "play offline", |p| {
        *p == Press::Front(FrontPress::PlayOffline)
    });
    let words = labels(&mut app);
    assert!(words.contains(&Phrase::OfflineReadyToPlay.text(Lang::En).to_string()));
    assert!(!words.contains(&Phrase::NoTablesOpen.text(Lang::En).to_string()));
    let mut text = app.world_mut().query::<(&Text, &ChildOf)>();
    let (_, parent) = text
        .iter(app.world())
        .find(|(t, _)| t.0 == Phrase::OfflineReadyToPlay.text(Lang::En))
        .expect("one hint");
    let panel = app.world().entity(parent.parent());
    assert!(panel.contains::<BackgroundGradient>());
    // Every Node requires ScrollPosition in Bevy 0.20. Overflow decides
    // whether the hint actually scrolls or clips its contents.
    let node = panel.get::<Node>().unwrap();
    assert_eq!(node.overflow, Overflow::visible());
    assert_eq!(node.height, Val::Auto);
    let mut controls = app.world_mut().query::<&Press>();
    assert_eq!(
        controls
            .iter(app.world())
            .filter(|p| **p == Press::Play(PlayPress::PlayHouse))
            .count(),
        1
    );
    let mut lists = app.world_mut().query::<&Scrollable>();
    assert!(!lists.iter(app.world()).any(|list| list.0 == List::Games));
    tap_control(&mut app, "play the house", |p| {
        *p == Press::Play(PlayPress::PlayHouse)
    });

    let state = app.world().resource::<LobbyState>();
    assert!(
        matches!(state.lobby.screen(), Screen::Seated(h) if h.local),
        "one press seats you: {:?}",
        state.lobby.screen()
    );
    assert!(state.connected, "with a host installed for it");
}

/// Offline, the screen asks nothing that only a gateway could answer.
///
/// A search over open tables, the refresh beside it and a room password are
/// three questions about other people, and offline there are none: the only
/// table that can exist is the one this process is holding, and it is on the
/// screen already. They were drawn anyway, and pressing either button sent a
/// request the performer answered with "that needs a gateway" — a control
/// whose whole behaviour is a refusal.
#[test]
fn the_offline_lobby_draws_none_of_the_gateways_controls() {
    let mut app = headless();
    app.world_mut().resource_mut::<LobbyState>().offline =
        Some(super::offline::Offline::without_a_file());

    tap_control(&mut app, "play offline", |p| {
        *p == Press::Front(FrontPress::PlayOffline)
    });
    let presses: Vec<Press> = {
        let mut query = app.world_mut().query::<&Press>();
        query.iter(app.world()).copied().collect()
    };
    assert!(
        presses.contains(&Press::Play(PlayPress::CreateTable)),
        "the table's own controls stay: {presses:?}"
    );
    assert!(
        !presses.contains(&Press::Shared(SharedPress::Focus(Field::Search))),
        "nothing to search: {presses:?}"
    );
    assert!(
        !presses
            .iter()
            .any(|p| matches!(p, Press::Play(PlayPress::Chip(_)))),
        "nothing to filter: {presses:?}"
    );
    let words = labels(&mut app);
    assert!(
        !words.iter().any(|l| l.contains("ROOM PASSWORD")),
        "and no lock on a room nobody else can reach: {words:?}"
    );
}

#[test]
fn a_table_we_are_waiting_at_is_announced_and_not_sat_at() {
    let mut app = headless();
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        state.lobby.apply(LobbyEvent::LoggedIn {
            token: "tok".to_string(),
            username: None,
        });
        state.lobby.apply(LobbyEvent::Decks(vec![DeckSummary {
            id: "d1".to_string(),
            name: "Allytifact".to_string(),
            cards: 96,
            sideboard: 0,
            commanders: Vec::new(),
            ..Default::default()
        }]));
        state.lobby.apply(LobbyEvent::Games(GameListing::default()));
        state.lobby.host(GameMode::Open);
        state.lobby.apply(LobbyEvent::Seated(SeatHandover {
            game_id: "0123456789".to_string(),
            seat: 0,
            seat_token: "st".to_string(),
            local: false,
        }));
    }
    app.update();
    assert!(
        labels(&mut app)
            .iter()
            .any(|l| l.contains("waiting for an opponent")),
        "the open table is on screen"
    );
    // And no duel was opened: a socket here would be closed straight back.
    assert!(app.world().get_resource::<InstalledHost>().is_none());
}

#[test]
fn a_reply_that_lands_after_the_seat_was_taken_does_not_dial_again() {
    let mut app = headless();
    stocked(&mut app);
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        // Against the house, which is the one seat that is playable the
        // moment it is granted: `mode:"ai"` orders an engine before the
        // gateway answers. A chair at a *room* is held rather than played,
        // so asking for one of those would set up a different situation
        // altogether — the seat screen would still be waiting.
        state.lobby.host(GameMode::Ai);
        state.lobby.apply(LobbyEvent::Seated(SeatHandover {
            game_id: "g1".to_string(),
            seat: 0,
            seat_token: "st".to_string(),
            local: false,
        }));
        // Stand in for a dial that already succeeded.
        state.connected = true;
    }
    // A `ListGames` that was already in flight when the seat was granted.
    app.world()
        .resource::<Mailbox>()
        .0
        .lock()
        .expect("mailbox")
        .push(Reply::Event(LobbyEvent::Games(GameListing::default())));
    app.update();
    assert!(
        matches!(
            app.world().resource::<LobbyState>().lobby.screen(),
            Screen::Seated(_)
        ),
        "a second dial would have failed and unseated us"
    );
}

/// The other end of the same press. A room opened by somebody else's rematch
/// is a waiting table with this player's chair in it, and the only thing that
/// distinguishes it is the flag the gateway sets — without which the row
/// would offer *ready*, be answered `200`, and change nothing at all.
#[test]
fn a_rematch_room_in_the_list_asks_to_be_played_rather_than_readied() {
    let mut app = headless();
    stocked(&mut app);
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        state
            .lobby
            .apply(LobbyEvent::Games(GameListing::of(vec![GameSummary {
                id: "g2".to_string(),
                name: "Kitchen".to_string(),
                state: "waiting".to_string(),
                rematch: true,
                seats: vec![
                    GameSeat {
                        seat: 0,
                        taken: true,
                        you: true,
                        ready: false,
                        ..GameSeat::default()
                    },
                    GameSeat {
                        seat: 1,
                        taken: true,
                        ready: true,
                        ..GameSeat::default()
                    },
                ],
                ..GameSummary::default()
            }])));
    }
    app.update();
    let found = presses(&mut app);
    assert!(
        found.contains(&Press::Play(PlayPress::PlayAgain(0))),
        "{found:?}"
    );
    assert!(
        !found.contains(&Press::Room(RoomPress::Ready(0, true))),
        "ready cannot claim a reserved chair: {found:?}"
    );
}

#[test]
fn a_table_that_is_full_offers_no_join() {
    let mut app = headless();
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        state.lobby.apply(LobbyEvent::LoggedIn {
            token: "tok".to_string(),
            username: None,
        });
        state
            .lobby
            .apply(LobbyEvent::Games(GameListing::of(vec![GameSummary {
                id: "g".to_string(),
                state: "playing".to_string(),
                seats: vec![
                    GameSeat {
                        seat: 0,
                        taken: true,
                        ..GameSeat::default()
                    },
                    GameSeat {
                        seat: 1,
                        taken: true,
                        ..GameSeat::default()
                    },
                ],
                ..GameSummary::default()
            }])));
    }
    app.update();
    assert!(!presses(&mut app).contains(&Press::Play(PlayPress::Join(0))));
}

/// `KEYBOARD.md` §1.7: the room opens with the ring's place on the first
/// seat (hidden until a key is pressed).
#[test]
fn the_room_opens_on_its_first_seat() {
    let mut app = headless();
    app.world_mut().resource_mut::<LobbyState>().offline =
        Some(super::offline::Offline::without_a_file());
    tap_control(&mut app, "play offline", |p| {
        *p == Press::Front(FrontPress::PlayOffline)
    });
    open_a_table(&mut app);
    for _ in 0..4 {
        app.update();
    }
    let focused = app
        .world()
        .resource::<bevy::input_focus::InputFocus>()
        .get();
    let stop = focused.and_then(|e| app.world().get::<crate::shellkit::focus::Stop>(e).copied());
    assert_eq!(stop.map(|s| (s.table, s.id)), Some(("room", "seats")));
}

/// Into a room of a table opened offline.
fn seated_in_a_room() -> App {
    let mut app = headless();
    app.insert_resource(crate::settings::ClientSettings::default());
    app.world_mut().resource_mut::<LobbyState>().offline =
        Some(super::offline::Offline::without_a_file());
    tap_control(&mut app, "play offline", |p| {
        *p == Press::Front(FrontPress::PlayOffline)
    });
    open_a_table(&mut app);
    for _ in 0..4 {
        app.update();
    }
    app
}

/// Another player's chair says "Guest", because a handle does not; the
/// reader's own chair says nothing of the kind.
#[test]
fn a_guest_at_the_table_is_marked_and_the_reader_is_not() {
    let listed = |app: &mut App, you: bool| {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        let mut games = state.lobby.games().to_vec();
        games[0].seats[0].guest = true;
        games[0].seats[0].you = you;
        state.lobby.apply(LobbyEvent::Games(GameListing::of(games)));
        app.update();
        app.update();
        labels(app)
    };
    let mut app = llm_deck_room(false, true);
    let drawn = listed(&mut app, true);
    assert!(!drawn.iter().any(|l| l.contains("Guest")), "{drawn:?}");
    let drawn = listed(&mut app, false);
    assert!(drawn.iter().any(|l| l.contains("Guest")), "{drawn:?}");
}

#[test]
fn host_and_guest_read_every_casual_violation_on_another_seat() {
    let ring = baylee_cards::decks::by_name("Sol Ring").unwrap().get();
    for host in [true, false] {
        let mut app = llm_deck_room(false, host);
        {
            let mut state = app.world_mut().resource_mut::<LobbyState>();
            let mut games = state.lobby.games().to_vec();
            let seat = &mut games[0].seats[1];
            seat.deck = "Visitor".into();
            seat.format = "standard".into();
            seat.deck_warning = Some(baylee_cardtext::DeckWarning {
                format: seat.format.clone(),
                problems: vec![
                    baylee_cardtext::Problem::Banned { card: ring },
                    baylee_cardtext::Problem::TooManyCopies {
                        card: ring,
                        have: 5,
                        limit: 4,
                    },
                ],
                unchecked: true,
                ..baylee_cardtext::DeckWarning::default()
            });
            state.lobby.apply(LobbyEvent::Games(GameListing::of(games)));
        }
        app.update();
        app.update();
        let lines = labels(&mut app).join("\n");
        for expected in [
            "Visitor · Standard",
            "Sol Ring is banned in Standard.",
            "Sol Ring: 5 copies, at most 4 allowed.",
            Phrase::RoomDeckUnchecked.text(Lang::En),
        ] {
            assert!(lines.contains(expected), "{expected}: {lines}");
        }
    }
}

#[test]
fn a_format_change_retains_public_reasons_and_removes_private_names() {
    use baylee_cardtext::{DeckWarning, HiddenViolation, Problem};
    let mut app = llm_deck_room(false, false);
    let show = |app: &mut App, warning: DeckWarning| {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        let mut games = state.lobby.games().to_vec();
        let seat = &mut games[0].seats[1];
        seat.deck = "Visitor".into();
        seat.deck_warning = Some(warning);
        // A table that keeps to its rules; one that only warns calls no
        // deck illegal.
        games[0].rules.terms = Some(baylee_cardtext::TableTerms {
            strict: true,
            ..baylee_cardtext::TableTerms::default()
        });
        state.lobby.apply(LobbyEvent::Games(GameListing::of(games)));
        app.update();
        app.update();
        labels(app).join("\n")
    };
    let emperor = show(
        &mut app,
        DeckWarning {
            format: "freeform".into(),
            emperor: true,
            ..DeckWarning::default()
        },
    );
    assert!(
        emperor.contains(Phrase::RoomDeckEmperor.text(Lang::En)),
        "{emperor}"
    );
    let visible = show(
        &mut app,
        DeckWarning {
            format: "commander".into(),
            problems: vec![Problem::Banned {
                card: baylee_cards::decks::by_name("Black Lotus").unwrap().get(),
            }],
            ..DeckWarning::default()
        },
    );
    assert!(visible.contains("Black Lotus"), "{visible}");
    let private = show(
        &mut app,
        DeckWarning {
            format: "standard".into(),
            hidden: vec![HiddenViolation::TooManyCopies, HiddenViolation::RoomList],
            unchecked: true,
            catalog_missing: true,
            ..DeckWarning::default()
        },
    );
    assert!(!private.contains("Black Lotus"), "{private}");
    for reason in [
        Phrase::DeckTileIllegal,
        Phrase::BadgeTooMany,
        Phrase::RoomOffList,
        Phrase::RoomDeckNoCatalog,
    ] {
        assert!(private.contains(reason.text(Lang::En)), "{private}");
    }
    assert!(private.contains("Card names are private"), "{private}");
    assert!(!private.contains(Phrase::RoomDeckUnchecked.text(Lang::En)));
}

/// A press keeps a deck's reasons in view, another one or `Esc` puts them
/// away, and a press elsewhere lets them go. At a table that only warns
/// they say that the deck may be played.
#[test]
fn a_decks_reasons_stay_on_a_press_and_go_on_the_next_or_on_escape() {
    use crate::shellkit::controls::TooltipHold;
    let mut app = llm_deck_room(false, true);
    let warn = |app: &mut App, list: Option<client_core::lobby::TableList>| {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        let mut games = state.lobby.games().to_vec();
        games[0].rules.list = list;
        games[0].seats[1].deck = "Visitor".into();
        games[0].seats[1].deck_warning = Some(baylee_cardtext::DeckWarning {
            format: "standard".into(),
            unchecked: true,
            ..baylee_cardtext::DeckWarning::default()
        });
        state.lobby.apply(LobbyEvent::Games(GameListing::of(games)));
        app.update();
        app.update();
        labels(app)
    };
    let plays = Phrase::RulesLenientHelp.text(Lang::En).to_string();
    assert!(warn(&mut app, None).contains(&plays));
    let listed = client_core::lobby::TableList {
        builtin: true,
        name: Some("standard".into()),
        version: None,
        frozen: false,
    };
    assert!(!warn(&mut app, Some(listed)).contains(&plays));

    let holds = |app: &mut App| {
        let mut held = app.world_mut().query::<&TooltipHold>();
        held.iter(app.world()).copied().collect::<Vec<_>>()
    };
    let tab = Press::Room(RoomPress::DeckReasons(1));
    let keep = |app: &mut App| {
        press(app, tab);
        app.update();
        assert_eq!(holds(app), [TooltipHold::Open]);
    };
    keep(&mut app);
    press(&mut app, tab);
    app.update();
    app.update();
    assert_eq!(holds(&mut app), [], "nothing rests on it any more");

    keep(&mut app);
    super::front_keys::press_key(&mut app, KeyCode::Escape, Key::Escape, &[]);
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .reset_all();
    app.update();
    assert_eq!(holds(&mut app), [], "Escape put it away");
    assert!(
        presses(&mut app).contains(&tab),
        "and the room stands as before"
    );

    keep(&mut app);
    let elsewhere = press_target(&mut app, Press::Room(RoomPress::RoomDeckPicker(1)));
    app.world_mut()
        .resource_mut::<Messages<bevy::picking::events::PointerPress>>()
        .write(aimed(
            elsewhere,
            crate::test_pointer::Press {
                button: bevy::picking::pointer::PointerButton::Primary,
                hit: bevy::picking::backend::HitData::new(Entity::PLACEHOLDER, 0.0, None, None),
                count: 1,
            },
        ));
    app.update();
    app.update();
    assert_eq!(holds(&mut app), [], "a press elsewhere lets it go");
}

/// A deck the table's list would turn away does not stand there as fitting.
#[test]
fn a_deck_off_the_list_is_not_said_to_fit() {
    let mut app = llm_deck_room(false, true);
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        let mut games = state.lobby.games().to_vec();
        games[0].seats[0].format = "commander".into();
        games[0].seats[0].off_list = true;
        state.lobby.apply(LobbyEvent::Games(GameListing::of(games)));
    }
    app.update();
    app.update();
    let drawn = labels(&mut app);
    let said = Phrase::RoomOffList.text(Lang::En);
    assert!(drawn.iter().any(|l| l.contains(said)), "{drawn:?}");
    assert!(!drawn.iter().any(|l| l == "fits"), "{drawn:?}");
}

/// What the Create-table sheet says of formats and bans is what the room it
/// opens says of itself, also where no other rule of the table goes out first.
#[test]
fn a_new_table_keeps_the_rules_its_sheet_was_given() {
    use crate::lobby::room::table_rules::RulesTap;

    let mut app = headless();
    app.insert_resource(crate::settings::ClientSettings::default());
    app.world_mut().resource_mut::<LobbyState>().offline =
        Some(super::offline::Offline::without_a_file());
    tap_control(&mut app, "play offline", |p| {
        *p == Press::Front(FrontPress::PlayOffline)
    });
    press(&mut app, Press::Play(PlayPress::CreateTable));
    app.update();
    press(&mut app, Press::Play(PlayPress::Details));
    app.update();
    press(&mut app, Press::Room(RoomPress::OpenLists));
    app.update();
    let [commander, modern] = {
        let lobby = &app.world().resource::<LobbyState>().lobby;
        let formats = lobby.admittable_formats();
        ["commander", "modern"].map(|key| {
            let at = formats.iter().position(|format| format == key);
            RulesTap::Format(at.expect("it is offered"))
        })
    };
    // The page opens with the format of the player's own deck.
    for tap in [commander, modern, RulesTap::Strict(true)] {
        press(&mut app, Press::Room(RoomPress::Rules(tap)));
        app.update();
    }
    press(&mut app, Press::Room(RoomPress::CloseLists));
    app.update();
    let drawn = labels(&mut app);
    let said = |l: &String| l.ends_with(" \u{b7} Ban list: must be kept");
    let line = "Modern: official, must be kept";
    assert!(drawn.iter().any(|l| l == line), "{drawn:?}");
    assert!(!drawn.iter().any(said), "said twice: {drawn:?}");
    assert!(
        drawn.iter().any(|l| l.starts_with("Modern for ")),
        "{drawn:?}"
    );
    press(&mut app, Press::Play(PlayPress::Details));
    app.update();
    let drawn = labels(&mut app);
    assert!(drawn.iter().any(said), "{drawn:?}");
    assert!(!drawn.iter().any(|l| l == line), "said twice: {drawn:?}");
    press(&mut app, Press::Play(PlayPress::Open));
    for _ in 0..6 {
        app.update();
    }
    let lobby = &app.world().resource::<LobbyState>().lobby;
    let rules = lobby.games()[0].rules.all();
    assert!(rules.strict);
    assert_eq!(rules.formats.len(), 1);
    assert_eq!(rules.formats[0].format, "modern");
}

/// A room says what it holds a deck to, its host may choose where a gateway
/// holds lists, and those at the table read the list.
#[test]
fn a_room_says_what_it_holds_a_deck_to() {
    use crate::lobby::room::table_rules::RulesTap;
    use client_core::lobby::tablerules::BansChoice;

    let mut app = seated_in_a_room();
    let drawn = labels(&mut app);
    assert!(
        drawn
            .iter()
            .any(|l| l == "Ban list: Official \u{b7} Only a warning"),
        "{drawn:?}"
    );
    assert!(presses(&mut app).contains(&Press::Room(RoomPress::OpenLists)));

    // The same room as a gateway's.
    app.world_mut().resource_mut::<LobbyState>().offline = None;
    app.update();
    app.update();
    press(&mut app, Press::Room(RoomPress::OpenLists));
    app.update();
    app.update();
    let state = app.world().resource::<LobbyState>();
    assert!(state.lists_sheet && state.rules_draft.is_some());
    assert!(state.lobby.room_draft().is_some(), "the host's own room");
    let found = presses(&mut app);
    for wanted in [
        Press::Room(RoomPress::Rules(RulesTap::Strict(true))),
        Press::Room(RoomPress::Rules(RulesTap::Bans(None, BansChoice::None))),
        Press::Room(RoomPress::CloseLists),
        Press::Room(RoomPress::ApplyRules),
    ] {
        assert!(found.contains(&wanted), "{wanted:?} in {found:?}");
    }
    // The page of ban lists stands in for the choice, and gives it back.
    let page = |press| Press::Shared(SharedPress::Bans(press));
    press(&mut app, page(crate::lobby::bans::BansPress::Open));
    let state = app.world().resource::<LobbyState>();
    assert!(state.lobby.bans_open() && !state.lists_sheet);
    press(&mut app, page(crate::lobby::bans::BansPress::Close));
    let state = app.world().resource::<LobbyState>();
    assert!(!state.lobby.bans_open() && state.lists_sheet && state.rules_draft.is_some());
    // Twenty-odd lists stand taller than a window: the sheet has to scroll,
    // or the last of them, a player's own, are out of reach.
    let scrolls = app
        .world_mut()
        .query::<&Scrollable>()
        .iter(app.world())
        .any(|list| list.0 == List::Check);
    assert!(scrolls, "the lists do not scroll");
    press(&mut app, Press::Room(RoomPress::CloseLists));
    assert!(!app.world().resource::<LobbyState>().lists_sheet);
    assert!(
        app.world().resource::<LobbyState>().rules_draft.is_none(),
        "what was not applied is gone"
    );

    // Those at the table read the cards.
    app.world_mut()
        .resource_mut::<LobbyState>()
        .lobby
        .apply(LobbyEvent::RoomList(Some(baylee_cardtext::ListBody {
            row: baylee_cardtext::ListRow {
                name: "No rings".to_string(),
                ..baylee_cardtext::ListRow::default()
            },
            entries: vec![baylee_cardtext::ListEntry {
                oracle_id: "o1".to_string(),
                status: baylee_cardtext::ListStatus::Banned,
                index: None,
                name: "Sol Ring".to_string(),
            }],
        })));
    app.update();
    app.update();
    let drawn = labels(&mut app);
    assert!(drawn.iter().any(|l| l.contains("Sol Ring")), "{drawn:?}");
    press(&mut app, Press::Room(RoomPress::CloseList));
    assert!(
        app.world()
            .resource::<LobbyState>()
            .lobby
            .room_list()
            .is_none()
    );
}

/// A listed local delegate or hosted model, without any provider or bridge.
fn llm_deck_room(hosted: bool, host: bool) -> App {
    let mut app = headless();
    stocked(&mut app);
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        state.lobby.apply(LobbyEvent::Decks(vec![
            DeckSummary {
                id: "mine".into(),
                name: "Mine".into(),
                ..Default::default()
            },
            DeckSummary {
                id: "chosen".into(),
                name: "For the model".into(),
                ..Default::default()
            },
        ]));
        state.lobby.apply(LobbyEvent::Seated(SeatHandover {
            game_id: "deck-room".into(),
            seat: 0,
            seat_token: "seat".into(),
            local: false,
        }));
        let followup = state
            .lobby
            .apply(LobbyEvent::Games(GameListing::of(vec![GameSummary {
                id: "deck-room".into(),
                state: "waiting".into(),
                yours: host,
                seats: vec![
                    GameSeat {
                        seat: 0,
                        taken: true,
                        you: true,
                        host,
                        deck: "Mine".into(),
                        ..Default::default()
                    },
                    GameSeat {
                        seat: 1,
                        taken: true,
                        delegated_by: (!hosted).then(|| "Host".into()),
                        hosted: hosted.then(|| client_core::lobby::hosted::HostedChair {
                            profile: "test".into(),
                            label: "Hosted model".into(),
                            vendor: "Test".into(),
                            model: "model".into(),
                            state: "starting".into(),
                            note: None,
                        }),
                        ..Default::default()
                    },
                ],
                ..Default::default()
            }])));
        if host {
            // Opening the host's room also asks for hosted profiles. Finish
            // that exchange, just as the real mailbox does; dropping the
            // returned request would leave this fixture busy forever.
            assert_eq!(followup, Some(LobbyRequest::HostedProfiles));
            assert!(state.lobby.busy());
            assert!(super::super::room::deck_request(&mut state, 0, 1, 1).is_none());
            assert_eq!(
                state.lobby.apply(LobbyEvent::HostedProfiles(Vec::new())),
                None
            );
        } else {
            assert_eq!(followup, None);
        }
        // Nor does this gateway know of several decks for one chair.
        state.lobby.apply(LobbyEvent::ChairDecks(
            client_core::lobby::Reading::Unsupported,
        ));
        assert!(!state.lobby.busy());
    }
    app.update();
    app
}

#[test]
fn local_and_hosted_llm_chairs_offer_saved_decks_to_the_host() {
    use super::super::room::{RoomPress, deck_request};
    for hosted in [false, true] {
        let mut app = llm_deck_room(hosted, true);
        tap_control(&mut app, "the model's deck picker", |p| {
            *p == Press::Room(RoomPress::RoomDeckPicker(1))
        });
        assert!(presses(&mut app).contains(&Press::Room(RoomPress::RoomDeck(0, 1, 1))));
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        let selected = state.lobby.selected();
        assert!(
            !state.lobby.busy(),
            "the room's initial reads have completed"
        );
        assert_eq!(
            deck_request(&mut state, 0, 1, 1),
            Some(LobbyRequest::SetSeat {
                game_id: "deck-room".into(),
                seat: 1,
                kind: None,
                ai: None,
                deck_id: Some("chosen".into()),
                team: None,
            }),
            "hosted={hosted}: the chosen user deck goes to the model's chair"
        );
        assert_eq!(
            state.lobby.selected(),
            selected,
            "the host keeps their own pick"
        );
    }
}

#[test]
fn local_and_hosted_llm_deck_presses_recheck_host_authority() {
    use super::super::room::{RoomPress, deck_request};
    for hosted in [false, true] {
        let mut app = llm_deck_room(hosted, false);
        assert!(!presses(&mut app).contains(&Press::Room(RoomPress::RoomDeckPicker(1))));
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        assert!(deck_request(&mut state, 0, 1, 1).is_none());
        assert!(!state.lobby.busy());
    }
    let mut app = llm_deck_room(false, true);
    tap_control(&mut app, "the model's deck picker", |p| {
        *p == Press::Room(RoomPress::RoomDeckPicker(1))
    });
    let mut state = app.world_mut().resource_mut::<LobbyState>();
    let mut games = state.lobby.games().to_vec();
    games[0].seats[1].delegated_by = None; // A person took this chair meanwhile.
    state.lobby.apply(LobbyEvent::Games(GameListing::of(games)));
    assert!(deck_request(&mut state, 0, 1, 1).is_none());
}

#[test]
fn protected_table_password_is_requested_only_after_selecting_it() {
    let mut app = headless();
    stocked(&mut app);
    app.world_mut()
        .resource_mut::<LobbyState>()
        .lobby
        .apply(LobbyEvent::Games(GameListing::of(vec![GameSummary {
            id: "protected-room".into(),
            name: "Friends".into(),
            locked: true,
            state: "waiting".into(),
            seats: vec![
                GameSeat::default(),
                GameSeat {
                    seat: 1,
                    ..default()
                },
            ],
            ..default()
        }])));
    app.update();
    assert!(!presses(&mut app).contains(&Press::Shared(SharedPress::Focus(Field::RoomPassword))));
    press(&mut app, Press::Play(PlayPress::Join(0)));
    app.update();
    assert_eq!(
        app.world()
            .resource::<LobbyState>()
            .play
            .password_for
            .as_deref(),
        Some("protected-room")
    );
    assert!(presses(&mut app).contains(&Press::Play(PlayPress::JoinProtected)));
    assert!(
        !app.world().resource::<LobbyState>().lobby.busy(),
        "opening the prompt sends no request"
    );
    app.world_mut()
        .resource_mut::<Messages<KeyboardInput>>()
        .write(pressed(KeyCode::Tab, Key::Tab));
    app.update();
    let focused = app
        .world()
        .resource::<bevy::input_focus::InputFocus>()
        .get()
        .expect("modal focus");
    let stop = app
        .world()
        .get::<crate::shellkit::focus::Stop>(focused)
        .expect("modal stop");
    assert_eq!(stop.table, orders::CREATE.name);
    assert_eq!(stop.id, "cancel");
    for _ in 0..2 {
        app.world_mut()
            .resource_mut::<Messages<KeyboardInput>>()
            .write(pressed(KeyCode::Tab, Key::Tab));
        app.update();
    }
    assert_eq!(
        app.world().resource::<LobbyState>().lobby.focus(),
        Field::RoomPassword
    );
    press(&mut app, Press::Play(PlayPress::CloseSheet));
    app.update();
    assert!(
        app.world()
            .resource::<LobbyState>()
            .play
            .password_for
            .is_none()
    );
    assert!(
        !app.world().resource::<LobbyState>().lobby.typing_here(),
        "closing the password sheet parks the caret instead of trapping focus in search"
    );
}

#[test]
fn discovery_sidebar_restores_its_own_scroll_after_search_rebuilds() {
    let mut app = headless();
    stocked(&mut app);
    app.world_mut()
        .resource_mut::<Scrolled>()
        .set(List::Discovery, 80.0);
    app.world_mut()
        .resource_mut::<Scrolled>()
        .set(List::Games, 112.0);
    app.world_mut()
        .resource_mut::<LobbyState>()
        .lobby
        .set_field(Field::Search, "friends");
    app.update();
    let mut lists = app.world_mut().query::<(&Scrollable, &ScrollPosition)>();
    let sidebar = lists
        .iter(app.world())
        .find(|(list, _)| list.0 == List::Discovery)
        .expect("scrollable gateway sidebar");
    assert!((sidebar.1.y - 80.0).abs() < f32::EPSILON);
    assert!((app.world().resource::<Scrolled>().get(List::Games) - 112.0).abs() < f32::EPSILON);
}

/// Play's deck picker scrolls a long shelf: its body is a `Scrollable` the
/// wheel moves, and a bar stands beside it aimed at that body (report
/// 30.10.2026: the body was only clipped, so the wheel moved nothing and
/// no bar said there was more).
#[test]
fn the_deck_picker_scrolls_and_has_its_bar() {
    let mut app = headless();
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        state.lobby.apply(LobbyEvent::LoggedIn {
            token: "tok".to_string(),
            username: None,
        });
        state.lobby.apply(LobbyEvent::Decks(
            (0..24)
                .map(|n| DeckSummary {
                    id: format!("d{n}"),
                    name: format!("Deck {n}"),
                    cards: 60,
                    copies: 60,
                    ..Default::default()
                })
                .collect(),
        ));
        state.lobby.apply(LobbyEvent::Games(GameListing::default()));
        state.play.picker = true;
    }
    app.update();
    let picker = app
        .world_mut()
        .query::<(Entity, &Scrollable)>()
        .iter(app.world())
        .find(|(_, s)| s.0 == List::DeckPicker)
        .map(|(entity, _)| entity)
        .expect("the picker's body scrolls to the wheel");
    let aimed = app
        .world_mut()
        .query::<&bevy::ui_widgets::Scrollbar>()
        .iter(app.world())
        .any(|bar| bar.target == picker);
    assert!(aimed, "and a bar is aimed at it");
}

/// The tables of a gateway the player has signed in to, at `address`.
fn at_the_tables_of(address: &str, name: Option<&str>) -> App {
    let mut app = headless();
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        state.gateway = address.to_string();
        state.probes.insert(
            address.to_string(),
            Probe::Known(baylee_client_core::lobby::gateway_info::GatewayInfo {
                name: name.map(str::to_string),
                ..Default::default()
            }),
        );
        state.lobby.apply(LobbyEvent::LoggedIn {
            token: "tok".into(),
            username: None,
        });
        state.lobby.apply(LobbyEvent::Decks(Vec::new()));
        state.lobby.apply(LobbyEvent::Games(GameListing::default()));
    }
    app.update();
    app
}

/// How often the panel says `words`.
fn said(app: &mut App, words: &str) -> usize {
    labels(app).iter().filter(|l| *l == words).count()
}

/// Connection details appear only when requested, without repeating an unnamed address.
#[test]
fn an_unnamed_gateway_shows_its_address_once_in_the_connection_popover() {
    let address = "https://nameless.test";
    let mut app = at_the_tables_of(address, None);
    let eyebrow = Phrase::DiscoveryGateway.text(Lang::En);
    assert_eq!(said(&mut app, eyebrow), 0);
    assert_eq!(said(&mut app, address), 0);
    press(
        &mut app,
        Press::Header(super::super::header::HeaderPress::Gateway),
    );
    app.update();
    assert_eq!(said(&mut app, address), 1);
}

/// The wide bar names the chosen gateway. Its address belongs to the
/// popover, which identifies the same gateway above the statistics.
#[test]
fn a_named_gateway_keeps_its_name_and_address_in_the_connection_popover() {
    let address = "https://named.test";
    let mut app = at_the_tables_of(address, Some("The Back Room"));
    assert_eq!(said(&mut app, "The Back Room"), 1);
    assert_eq!(said(&mut app, address), 0);
    press(
        &mut app,
        Press::Header(super::super::header::HeaderPress::Gateway),
    );
    app.update();
    assert_eq!(said(&mut app, "The Back Room"), 2);
    assert_eq!(said(&mut app, address), 1);
}

/// Active filter chips hiding every table show the filter empty state with a
/// clear-filters action, use the chair glyph, avoid a duplicate Create table
/// button, and capitalise the search no-match sentence.
#[test]
fn filtered_tables_empty_state_offers_clear_filters_and_no_second_create_table() {
    use baylee_client_core::lobby::play::{Chip, TableFilter};

    let mut app = headless();
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        state.lobby.apply(LobbyEvent::LoggedIn {
            token: "tok".into(),
            username: None,
        });
        state.lobby.apply(LobbyEvent::Decks(Vec::new()));
        state
            .lobby
            .apply(LobbyEvent::Games(GameListing::of(vec![GameSummary {
                id: "0123456789abcdef".to_string(),
                state: "waiting".to_string(),
                seats: vec![
                    GameSeat {
                        seat: 0,
                        taken: true,
                        ..GameSeat::default()
                    },
                    GameSeat {
                        seat: 1,
                        taken: false,
                        ..GameSeat::default()
                    },
                ],
                ..GameSummary::default()
            }])));
    }
    app.update();

    press(&mut app, Press::Play(PlayPress::Chip(Chip::Commander)));
    app.update();
    let shown = labels(&mut app);
    assert!(
        shown.contains(&Phrase::NoTableMatchesFilters.text(Lang::En).to_owned()),
        "filtered empty state should say no table matches these filters: {shown:?}"
    );
    assert!(
        !shown.contains(&Phrase::ShellNoOneWaiting.text(Lang::En).to_owned()),
        "filtered empty state must not claim no one is waiting"
    );
    assert!(
        !shown.contains(&crate::hud::glyph::HOUSE.to_string()),
        "tables empty state must not use the robot icon"
    );
    assert!(shown.contains(&crate::hud::glyph::CHAIR.to_string()));
    let drawn = presses(&mut app);
    assert!(drawn.contains(&Press::Play(PlayPress::ClearFilters)));
    assert_eq!(
        drawn
            .iter()
            .filter(|p| **p == Press::Play(PlayPress::CreateTable))
            .count(),
        1,
        "only the header Create table button should appear"
    );

    press(&mut app, Press::Play(PlayPress::ClearFilters));
    app.update();
    assert_eq!(
        app.world().resource::<LobbyState>().play.filter,
        TableFilter::default()
    );
    assert!(
        !labels(&mut app).contains(&Phrase::NoTableMatchesFilters.text(Lang::En).to_owned()),
        "clearing filters brings the waiting table back"
    );
    assert!(
        Phrase::NoTableMatches
            .fill(Lang::En, &["Abend"])
            .starts_with("No table matches")
    );
    assert!(
        Phrase::NoTableMatches
            .fill(Lang::De, &["Abend"])
            .starts_with("Kein Tisch passt")
    );
}

#[test]
fn frozen_and_unwatchable_stranger_tables_are_hidden_while_mine_and_watchable_remain() {
    let mut app = headless();
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        state.lobby.apply(LobbyEvent::LoggedIn {
            token: "tok".into(),
            username: None,
        });
        state.lobby.apply(LobbyEvent::Games(GameListing::of(vec![
            GameSummary {
                id: "frozen-play".into(),
                name: "Frozen Ghost".into(),
                state: "playing".into(),
                spectators_allowed: false,
                seats: vec![
                    GameSeat {
                        seat: 0,
                        taken: true,
                        ..GameSeat::default()
                    },
                    GameSeat {
                        seat: 1,
                        taken: true,
                        ..GameSeat::default()
                    },
                ],
                ..GameSummary::default()
            },
            GameSummary {
                id: "over-table".into(),
                name: "Ended Table".into(),
                state: "over".into(),
                yours: true,
                seats: vec![GameSeat {
                    seat: 0,
                    taken: true,
                    you: true,
                    ..GameSeat::default()
                }],
                ..GameSummary::default()
            },
            GameSummary {
                id: "live-watch".into(),
                name: "Watchable Match".into(),
                state: "playing".into(),
                spectators_allowed: true,
                seats: vec![
                    GameSeat {
                        seat: 0,
                        taken: true,
                        ..GameSeat::default()
                    },
                    GameSeat {
                        seat: 1,
                        taken: true,
                        ..GameSeat::default()
                    },
                ],
                ..GameSummary::default()
            },
            GameSummary {
                id: "open-room".into(),
                name: "Open Room".into(),
                state: "waiting".into(),
                seats: vec![
                    GameSeat {
                        seat: 0,
                        taken: true,
                        ..GameSeat::default()
                    },
                    GameSeat {
                        seat: 1,
                        taken: false,
                        ..GameSeat::default()
                    },
                ],
                ..GameSummary::default()
            },
        ])));
    }
    app.update();
    let shown = labels(&mut app);
    assert!(
        !shown.iter().any(|l| l.contains("Frozen Ghost")),
        "unwatchable stranger playing table must be hidden: {shown:?}"
    );
    assert!(
        !shown.iter().any(|l| l.contains("Ended Table")),
        "over table must be hidden: {shown:?}"
    );
    assert!(
        shown.iter().any(|l| l.contains("Watchable Match")),
        "watchable playing table stays visible: {shown:?}"
    );
    assert!(
        shown.iter().any(|l| l.contains("Open Room")),
        "open waiting room stays visible: {shown:?}"
    );
}

use super::{Action, Desk, DraftLobby, DraftSource, LobbyState, Source};
use crate::lobby::{
    DuelPhase, EndPress, Hub, LobbyEvent, Press, Screen,
    tests::{headless, phase, press},
};
use baylee_cards::draft::{DraftPhase, DraftRoom, DraftTable};
use baylee_client_core::lobby::{DeckSummary, GameMode, SeatHandover};
use baylee_draft::Draft;
use bevy::prelude::*;

fn desk() -> App {
    let mut app = headless();
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        state.lobby.apply(LobbyEvent::LoggedIn {
            token: "draft-test".into(),
            username: None,
        });
        state.lobby.apply(LobbyEvent::Decks(vec![]));
        state.hub = Hub::Play;
        state.draft = Desk {
            open: true,
            session: state.lobby.session_serial(),
            epoch: state.gateway_epoch,
            ..default()
        };
    }
    app.update();
    app
}

fn table(draft: &Draft) -> DraftLobby {
    DraftLobby {
        rooms: Vec::new(),
        current: Some(DraftTable {
            room: DraftRoom {
                id: "pod".into(),
                name: "The Dark".into(),
                seats: 2,
                players: vec!["Host".into(), "AI".into()],
                product: None,
            },
            host: true,
            view: draft.view(0),
            game_id: None,
            seconds_left: Some(30),
            round: 1,
            rounds: 1,
            opponent: Some(1),
            waiting: false,
            done: false,
        }),
    }
}

fn actions(app: &mut App) -> Vec<Action> {
    let mut query = app.world_mut().query::<&Press>();
    query
        .iter(app.world())
        .filter_map(|p| {
            if let Press::Draft(action) = p {
                Some(*action)
            } else {
                None
            }
        })
        .collect()
}

#[test]
fn draft_controls_keep_the_selected_product_and_seat_count() {
    let mut app = desk();
    press(&mut app, Press::Draft(Action::Source(Source::Edition)));
    press(&mut app, Press::Draft(Action::Select(1)));
    press(&mut app, Press::Draft(Action::Seats(4)));
    let state = app.world().resource::<LobbyState>();
    assert_eq!(state.draft.seats, Some(4));
    let (source, _, _) = state.draft.selected_source(state).unwrap();
    assert_eq!(source, DraftSource::Edition { set: "FEM".into() });
    press(&mut app, Press::Draft(Action::Source(Source::Cube)));
    assert!(!actions(&mut app).contains(&Action::Create));
}

/// What a background reading could not reach is said while it holds, not for
/// the rest of the visit; the refusal of a player's own press stays.
#[test]
fn a_reading_that_arrives_takes_back_the_one_that_did_not() {
    for (writing, stands) in [(false, false), (true, true)] {
        let mut app = desk();
        let answer = |app: &mut App, writing, result| {
            let mut state = app.world_mut().resource_mut::<LobbyState>();
            state.draft.request = Some(super::InFlight {
                reply: std::sync::Arc::new(std::sync::Mutex::new(Some(result))),
                writing,
                age: 0.,
            });
            app.update();
        };
        answer(&mut app, writing, Err("no way through".to_owned()));
        assert_eq!(
            app.world().resource::<LobbyState>().draft.error,
            "no way through"
        );
        answer(&mut app, false, Ok(DraftLobby::default()));
        assert_eq!(
            !app.world().resource::<LobbyState>().draft.error.is_empty(),
            stands
        );
    }
}

#[test]
fn draft_shows_the_actual_pack_then_edits_the_suggested_deck_and_forgets_it_on_logout() {
    let mut app = desk();
    let mut draft = Draft::new(
        &DraftSource::Edition { set: "DRK".into() },
        vec![false, true],
        42,
    )
    .unwrap();
    app.world_mut()
        .resource_mut::<LobbyState>()
        .draft
        .apply(table(&draft));
    app.update();
    let mut clocks = app
        .world_mut()
        .query_filtered::<Entity, With<super::DraftClock>>();
    let clock = clocks.single(app.world()).unwrap();
    let mut next = table(&draft);
    next.current.as_mut().unwrap().seconds_left = Some(29);
    let response = super::Reply::default();
    *response.lock().unwrap() = Some(Ok(next));
    app.world_mut()
        .resource_mut::<LobbyState>()
        .bypass_change_detection()
        .draft
        .request = Some(super::InFlight {
        reply: response,
        writing: false,
        age: 0.,
    });
    app.update();
    assert_eq!(app.world().get::<Text>(clock).unwrap().0, "00:29");
    let first = actions(&mut app);
    for i in 0..8 {
        assert!(first.contains(&Action::Pick(1, 1, i)));
    }
    for _ in 0..48 {
        draft.timeout();
    }
    assert_eq!(draft.phase(), DraftPhase::Building);
    let island = draft.view(0).unwrap().basics[1];
    app.world_mut()
        .resource_mut::<LobbyState>()
        .draft
        .apply(table(&draft));
    app.update();
    assert!(actions(&mut app).contains(&Action::Submit));
    press(&mut app, Press::Draft(Action::Adjust(island, true)));
    assert_eq!(
        app.world().resource::<LobbyState>().draft.edit.main().len(),
        41
    );
    app.world_mut().resource_mut::<LobbyState>().gateway_epoch += 1;
    app.update();
    assert!(actions(&mut app).iter().all(|a| *a == Action::Open));
    assert!(
        app.world()
            .resource::<LobbyState>()
            .draft
            .data
            .current
            .is_none()
    );
}

/// The ways on the end sheet in their order, less the consent over them.
fn ways(app: &mut App) -> Vec<EndPress> {
    let mut rows = app
        .world_mut()
        .query_filtered::<&Children, With<crate::hud::FinishExits>>();
    let row: Vec<Entity> = rows.single(app.world()).unwrap().iter().collect();
    row.into_iter()
        .filter_map(|way| match app.world().get::<Press>(way) {
            Some(Press::End(way)) => Some(*way),
            _ => None,
        })
        .collect()
}

/// The match a draft started ends in the draft, whose next round is there.
/// *Play again* would open a room with no deck in either chair, and with it
/// gone Space opened the replay. A client started again in the middle of the
/// match has never read the draft: it asks once, whose match this is.
#[test]
fn a_draft_match_ends_with_the_way_back_and_no_rematch() {
    use EndPress::{Leave, PlayAgain, Replay};
    // Takes the question and never answers.
    let silent = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let gateway = format!("http://{}", silent.local_addr().unwrap());
    for (game, restarted, sheet) in [
        ("the-match", false, vec![Leave, Replay]),
        ("the-match", true, vec![Leave, Replay]),
        ("another-table", false, vec![PlayAgain, Replay, Leave]),
        ("another-table", true, vec![PlayAgain, Replay, Leave]),
    ] {
        let mut app = desk();
        let draft = Draft::new(&DraftSource::Baylee { set: None }, vec![false, true], 7).unwrap();
        let mut data = table(&draft);
        data.current.as_mut().unwrap().game_id = Some("the-match".into());
        {
            let mut state = app.world_mut().resource_mut::<LobbyState>();
            state.gateway.clone_from(&gateway);
            if restarted {
                state.draft = Desk::default();
            } else {
                state.draft.apply(data.clone());
            }
            // A seat is taken up only when one was asked for, with a deck.
            state.lobby.apply(LobbyEvent::Decks(vec![DeckSummary {
                id: "d1".into(),
                ..default()
            }]));
            state.lobby.apply(LobbyEvent::Pool {
                cards: Vec::new(),
                has_text: true,
            });
            assert!(state.lobby.host(GameMode::Ai).is_some());
            state.lobby.apply(LobbyEvent::Seated(SeatHandover {
                game_id: game.into(),
                seat: 0,
                seat_token: "st".into(),
                local: false,
            }));
            assert!(matches!(state.lobby.screen(), Screen::Seated(_)), "{game}");
            state.connected = true;
        }
        phase(&mut app, DuelPhase::Playing);
        if restarted {
            let mut state = app.world_mut().resource_mut::<LobbyState>();
            assert!(state.draft.request.is_some(), "the draft was asked");
            state.draft.request = Some(super::InFlight {
                reply: std::sync::Arc::new(std::sync::Mutex::new(Some(Ok(data)))),
                writing: false,
                age: 0.,
            });
            app.update();
        }
        app.world_mut().spawn(crate::hud::FinishExits);
        phase(&mut app, DuelPhase::Finished);
        app.update();
        assert_eq!(ways(&mut app), sheet, "{game}, restarted: {restarted}");

        // Space takes the first, and the draft's page is there again.
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::Space);
        app.update();
        let state = app.world().resource::<LobbyState>();
        assert!(state.replays.next.is_none(), "Space opened the replay");
        assert_eq!(
            state.lobby.rematch_wanted().is_some(),
            game == "another-table"
        );
        assert_eq!(state.draft.open, !restarted || game == "the-match");
    }
}

/// The time runs out while the player looks into the library, has closed the
/// page or plays another game: the deck they changed goes out all the same,
/// once. It was the suggested one that was registered.
#[test]
fn a_changed_draft_deck_is_submitted_wherever_the_player_is() {
    use std::time::Duration;
    let sent = |app: &App| {
        app.world()
            .resource::<LobbyState>()
            .draft
            .request
            .as_ref()
            .is_some_and(|r| r.writing)
    };
    for place in ["library", "closed", "game"] {
        let (mut app, mut data) = building(300);
        let mine = app
            .world()
            .resource::<LobbyState>()
            .draft
            .edit
            .main()
            .to_vec();
        match place {
            "library" => app.world_mut().resource_mut::<LobbyState>().hub = Hub::Decks,
            "closed" => press(&mut app, Press::Draft(Action::Close)),
            _ => phase(&mut app, DuelPhase::Playing),
        }
        app.update();
        assert!(!sent(&app), "{place}: five minutes left");
        let soon = |app: &mut App| {
            app.world_mut().resource_mut::<LobbyState>().draft.ends =
                web_time::Instant::now().checked_add(Duration::from_secs(4));
        };
        soon(&mut app);
        app.update();
        assert!(sent(&app), "{place}: four seconds left");

        // The gateway has it, and it does not go out again.
        let view = data.current.as_mut().unwrap().view.as_mut().unwrap();
        view.ready[0] = true;
        view.main.clone_from(&mine);
        app.world_mut().resource_mut::<LobbyState>().draft.request = Some(super::InFlight {
            reply: std::sync::Arc::new(std::sync::Mutex::new(Some(Ok(data)))),
            writing: true,
            age: 0.,
        });
        app.update();
        soon(&mut app);
        app.update();
        assert!(!sent(&app), "{place}: sent twice");
        assert_eq!(app.world().resource::<LobbyState>().draft.edit.main(), mine);
    }

    // What the gateway refuses is said, also away from the page.
    let (mut app, _) = building(300);
    press(&mut app, Press::Draft(Action::Close));
    app.world_mut().resource_mut::<LobbyState>().draft.request = Some(super::InFlight {
        reply: std::sync::Arc::new(std::sync::Mutex::new(Some(Err("too late".to_owned())))),
        writing: true,
        age: 0.,
    });
    app.update();
    assert_eq!(
        app.world().resource::<LobbyState>().lobby.status(),
        "too late"
    );

    // Another session's deck stays where it is, and so does one whose time
    // is over.
    for gone in [true, false] {
        let (mut app, _) = building(300);
        press(&mut app, Press::Draft(Action::Close));
        {
            let mut state = app.world_mut().resource_mut::<LobbyState>();
            state.draft.ends = web_time::Instant::now().checked_add(Duration::from_secs(4));
            if gone {
                state.gateway_epoch += 1;
            } else {
                state.draft.ends = web_time::Instant::now().checked_sub(Duration::from_secs(1));
            }
        }
        app.update();
        assert!(!sent(&app), "another session: {gone}");
    }
}

/// A page with a deck to build and one Island more in it than was suggested.
fn building(left: u64) -> (App, DraftLobby) {
    let mut app = desk();
    let mut draft = Draft::new(&DraftSource::Baylee { set: None }, vec![false, true], 7).unwrap();
    while draft.phase() == DraftPhase::Picking {
        draft.timeout();
    }
    let island = draft.view(0).unwrap().basics[1];
    let mut data = table(&draft);
    data.current.as_mut().unwrap().seconds_left = Some(left);
    app.world_mut()
        .resource_mut::<LobbyState>()
        .draft
        .apply(data.clone());
    app.world_mut()
        .resource_mut::<LobbyState>()
        .draft
        .edit
        .add(island);
    (app, data)
}

/// The library is one press away while a deck is built, and the way back led
/// to the suggested deck: every change was gone without a word.
#[test]
fn a_draft_deck_survives_a_look_into_the_library() {
    let (mut app, data) = building(300);
    let mine = |app: &App| {
        app.world()
            .resource::<LobbyState>()
            .draft
            .edit
            .main()
            .to_vec()
    };
    let before = mine(&app);
    app.world_mut().resource_mut::<LobbyState>().hub = Hub::Decks;
    app.update();
    app.world_mut().resource_mut::<LobbyState>().hub = Hub::Play;
    app.update();
    press(&mut app, Press::Draft(Action::Open));
    app.world_mut()
        .resource_mut::<LobbyState>()
        .draft
        .apply(data.clone());
    assert_eq!(mine(&app), before);
    press(&mut app, Press::Draft(Action::Close));
    press(&mut app, Press::Draft(Action::Open));
    app.world_mut()
        .resource_mut::<LobbyState>()
        .draft
        .apply(data.clone());
    assert_eq!(mine(&app), before);
    // Another session never sees it.
    press(&mut app, Press::Draft(Action::Close));
    app.world_mut().resource_mut::<LobbyState>().gateway_epoch += 1;
    press(&mut app, Press::Draft(Action::Open));
    app.world_mut()
        .resource_mut::<LobbyState>()
        .draft
        .apply(data.clone());
    assert_eq!(
        mine(&app),
        data.current.as_ref().unwrap().view.as_ref().unwrap().main
    );
}

/// When the building time runs out the server registers its own suggestion,
/// so the deck on the page goes out before, once.
#[test]
fn a_changed_draft_deck_is_submitted_before_the_time_runs_out() {
    for (left, goes) in [(30, false), (4, true)] {
        let (mut app, _) = building(left);
        let writing = |app: &App| {
            app.world()
                .resource::<LobbyState>()
                .draft
                .request
                .as_ref()
                .is_some_and(|r| r.writing)
        };
        app.update();
        assert_eq!(writing(&app), goes, "{left} s left");
        app.world_mut().resource_mut::<LobbyState>().draft.request = None;
        app.update();
        assert!(!writing(&app), "sent twice");
    }
    // The suggested deck needs nobody to send it.
    let (mut app, _) = building(4);
    app.world_mut()
        .resource_mut::<LobbyState>()
        .draft
        .edit
        .reset();
    app.update();
    let state = app.world().resource::<LobbyState>();
    assert!(state.draft.request.as_ref().is_none_or(|r| !r.writing));
}

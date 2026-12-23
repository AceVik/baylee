use super::{Action, Desk, DraftLobby, DraftSource, LobbyState, Source};
use crate::lobby::{
    EndPress, Hub, LobbyEvent, Press, Screen,
    tests::{headless, phase, press, presses},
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

/// The match a draft started ends in the draft, whose next round is there.
/// *Play again* would open a room with no deck in either chair.
#[test]
fn a_draft_match_ends_with_the_way_back_and_no_rematch() {
    for (game, rematch) in [("the-match", false), ("another-table", true)] {
        let mut app = desk();
        let draft = Draft::new(&DraftSource::Baylee { set: None }, vec![false, true], 7).unwrap();
        {
            let mut state = app.world_mut().resource_mut::<LobbyState>();
            let mut data = table(&draft);
            data.current.as_mut().unwrap().game_id = Some("the-match".into());
            state.draft.data = data;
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
        app.world_mut().spawn(crate::hud::FinishExits);
        phase(&mut app, crate::DuelPhase::Finished);
        let ways = presses(&mut app);
        assert!(ways.contains(&Press::End(EndPress::Leave)), "{ways:?}");
        assert_eq!(
            ways.contains(&Press::End(EndPress::PlayAgain)),
            rematch,
            "{game}: {ways:?}"
        );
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

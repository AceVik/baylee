use super::{Action, Desk, DraftLobby, DraftSource, LobbyState, Source};
use crate::lobby::{
    EndPress, Hub, LobbyEvent, Press,
    tests::{headless, phase, press, presses},
};
use baylee_cards::draft::{Draft, DraftPhase, DraftRoom, DraftTable};
use baylee_client_core::lobby::SeatHandover;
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
            state.lobby.apply(LobbyEvent::Seated(SeatHandover {
                game_id: game.into(),
                seat: 0,
                seat_token: "st".into(),
                local: false,
            }));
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

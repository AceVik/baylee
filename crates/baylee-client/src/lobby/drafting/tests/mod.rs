use super::{
    Action, Ask, Desk,
    desk::{InFlight, Reply, SetCode, Slot, Tab, What},
    fixture::Pod,
    http::Fault,
    live::{self, DraftClock},
};
use crate::lobby::{
    BuildPress, EndPress, Hub, LobbyEvent, LobbyState, Press, Screen, SharedPress,
    tests::{headless, phase, press, presses},
};
use baylee_cards::draft::{
    DraftAction, DraftLobby, DraftPhase, DraftRequest, DraftRoom, DraftSource, DraftTable,
};
use baylee_client_core::lobby::{DeckSummary, GameMode, SeatHandover};
use baylee_draft::Draft;
use bevy::prelude::*;
use std::sync::{Arc, Mutex};

mod acceptance;
mod journey;
mod layout;

fn lobby(app: &App) -> &LobbyState {
    app.world().resource::<LobbyState>()
}

fn lobby_mut(app: &mut App) -> Mut<'_, LobbyState> {
    app.world_mut().resource_mut::<LobbyState>()
}

/// A signed-in lobby with the draft's page open, and no gateway behind it.
fn desk() -> App {
    desk_at(None)
}

/// The same in front of a pretended gateway.
fn desk_at(pod: Option<&Pod>) -> App {
    let mut app = headless();
    {
        let mut state = lobby_mut(&mut app);
        state.lobby.apply(LobbyEvent::LoggedIn {
            token: "draft-test".into(),
            username: None,
        });
        state.lobby.apply(LobbyEvent::Decks(vec![]));
        state.draft_fixture = pod.cloned();
        state.hub = Hub::Play;
        state.draft = Desk {
            open: true,
            asked: true,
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
            seconds_left: None,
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
        .filter_map(|p| match p {
            Press::Draft(action) => Some(*action),
            _ => None,
        })
        .collect()
}

/// Everything the page says, for a test that looks for a sentence.
fn said(app: &mut App) -> String {
    let mut texts = app.world_mut().query::<&Text>();
    let lines: Vec<_> = texts.iter(app.world()).map(|text| text.0.clone()).collect();
    lines.join("\n")
}

/// Has `result` arrive as the answer to a request of this kind.
fn answer(app: &mut App, what: What, result: Result<DraftLobby, Fault>) {
    lobby_mut(app).bypass_change_detection().draft.request = Some(InFlight {
        reply: Arc::new(Mutex::new(Some(result))),
        what,
        age: 0.,
    });
    app.update();
}

fn slot(round: u8, pick: u8, index: usize) -> Slot {
    Slot { round, pick, index }
}

#[test]
fn an_older_gateway_still_offers_its_sets_and_the_choice_is_kept() {
    let mut app = desk();
    {
        let mut state = lobby_mut(&mut app);
        state.draft.shelf.older_gateway();
        state.draft.door.tab = Tab::Sets;
    }
    app.update();
    let fem = Action::Set(SetCode::of("FEM").unwrap());
    let tab = if actions(&mut app).contains(&fem) {
        Tab::Sets
    } else {
        Tab::Baylee
    };
    press(&mut app, Press::Draft(Action::Tab(tab)));
    press(&mut app, Press::Draft(fem));
    press(&mut app, Press::Draft(Action::Seats(4)));
    let state = lobby(&app);
    assert_eq!(state.draft.seats(), 4);
    let (source, name, _) = state.draft.product(state).unwrap();
    assert_eq!(source, DraftSource::Edition { set: "FEM".into() });
    assert_eq!(name, "Fallen Empires");
    press(&mut app, Press::Draft(Action::Tab(Tab::Cube)));
    assert!(
        !presses(&mut app).contains(&Press::Draft(Action::Create)),
        "nothing chosen, nothing to create"
    );
}

/// What a background reading could not reach is said while it holds, not for
/// the rest of the visit; the refusal of a player's own press stays.
#[test]
fn a_reading_that_arrives_takes_back_the_one_that_did_not() {
    for (what, stands) in [(What::Read, false), (What::Act, true)] {
        let mut app = desk();
        answer(&mut app, what, Err(Fault::said("no way through".into())));
        assert_eq!(lobby(&app).draft.error, "no way through");
        answer(&mut app, What::Read, Ok(DraftLobby::default()));
        assert_eq!(!lobby(&app).draft.error.is_empty(), stands);
    }
}

#[test]
fn the_clock_ticks_where_it_stands_and_another_session_sees_no_draft() {
    let mut app = desk();
    let draft = Draft::new(
        &DraftSource::Edition { set: "DRK".into() },
        vec![false, true],
        42,
    )
    .unwrap();
    let mut data = table(&draft);
    data.current.as_mut().unwrap().seconds_left = Some(30);
    answer(&mut app, What::Read, Ok(data.clone()));
    app.update();
    let mut clocks = app.world_mut().query_filtered::<Entity, With<DraftClock>>();
    let clock = clocks.single(app.world()).unwrap();
    data.current.as_mut().unwrap().seconds_left = Some(20);
    answer(&mut app, What::Read, Ok(data));
    assert_eq!(app.world().get::<Text>(clock).unwrap().0, "0:20");
    let first = actions(&mut app);
    for i in 0..8 {
        assert!(first.contains(&Action::Choose(slot(1, 1, i))));
    }
    lobby_mut(&mut app).gateway_epoch += 1;
    app.update();
    assert!(actions(&mut app).iter().all(|a| *a == Action::Open));
    assert!(lobby(&app).draft.data.current.is_none());
}

#[test]
fn the_clock_reads_as_minutes_and_warns_twice() {
    use crate::hud::palette;
    assert_eq!(live::countdown(599.2), "10:00");
    assert_eq!(live::countdown(9.1), "0:10");
    assert_eq!(live::countdown(-3.), "0:00");
    assert_eq!(live::urgency(10.5), palette::INK);
    assert_eq!(live::urgency(9.9), palette::ACTIVE);
    assert_eq!(live::urgency(5.), palette::DANGER);
}

/// The match a draft started ends in the draft, whose next round is there.
/// *Play again* would open a room with no deck in either chair.
#[test]
fn a_draft_match_ends_with_the_way_back_and_no_rematch() {
    for (game, rematch) in [("the-match", false), ("another-table", true)] {
        let mut app = desk();
        let draft = Draft::new(&DraftSource::Baylee { set: None }, vec![false, true], 7).unwrap();
        {
            let mut state = lobby_mut(&mut app);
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
    answer(&mut app, What::Read, Ok(data.clone()));
    assert!(super::builds(lobby(&app)), "the builder opens by itself");
    let mut main = lobby(&app).draft.edit.main().to_vec();
    main.push(island);
    lobby_mut(&mut app).lobby.builder_mut().lay_out(&main);
    app.update();
    (app, data)
}

fn mine(app: &App) -> Vec<baylee_core::ids::CardIndex> {
    let mut main = lobby(app).draft.edit.main().to_vec();
    main.sort_unstable();
    main
}

/// A look into the library and back to the lobby's first page.
fn away(app: &mut App) {
    for hub in [Hub::Decks, Hub::Play] {
        lobby_mut(app).hub = hub;
        app.update();
    }
}

/// The library is one press away while a deck is built, and the way back led
/// to the suggested deck: every change was gone without a word.
#[test]
fn a_draft_deck_survives_a_look_into_the_library() {
    let (mut app, data) = building(300);
    let mut suggested = data
        .current
        .as_ref()
        .unwrap()
        .view
        .as_ref()
        .unwrap()
        .main
        .clone();
    suggested.sort_unstable();
    let before = mine(&app);
    assert_eq!(before.len(), suggested.len() + 1);
    press(&mut app, Press::Build(BuildPress::CloseBuilder));
    assert!(!super::builds(lobby(&app)));
    lobby_mut(&mut app).hub = Hub::Decks;
    app.update();
    lobby_mut(&mut app).hub = Hub::Play;
    app.update();
    press(&mut app, Press::Draft(Action::Open));
    assert!(super::builds(lobby(&app)), "the way back leads to the deck");
    answer(&mut app, What::Read, Ok(data.clone()));
    assert_eq!(mine(&app), before);
    press(&mut app, Press::Build(BuildPress::CloseBuilder));
    press(&mut app, Press::Draft(Action::Build));
    assert!(super::builds(lobby(&app)));
    assert_eq!(mine(&app), before);
    press(&mut app, Press::Build(BuildPress::CloseBuilder));
    away(&mut app);
    press(&mut app, Press::Draft(Action::Open));
    answer(&mut app, What::Read, Ok(data.clone()));
    assert_eq!(mine(&app), before);
    press(&mut app, Press::Build(BuildPress::CloseBuilder));
    // Another session never sees it.
    away(&mut app);
    lobby_mut(&mut app).gateway_epoch += 1;
    app.update();
    press(&mut app, Press::Draft(Action::Open));
    answer(&mut app, What::Read, Ok(data));
    assert_eq!(mine(&app), suggested);
}

/// When the building time runs out the server registers its own suggestion,
/// so the deck on the page goes out before, once.
#[test]
fn a_changed_draft_deck_is_submitted_before_the_time_runs_out() {
    let writing = |app: &App| {
        lobby(app)
            .draft
            .request
            .as_ref()
            .is_some_and(InFlight::writing)
    };
    for (left, goes) in [(30, false), (4, true)] {
        let (mut app, _) = building(left);
        assert_eq!(writing(&app), goes, "{left} s left");
        lobby_mut(&mut app).draft.request = None;
        app.update();
        assert!(!writing(&app), "sent twice");
    }
    // The suggested deck needs nobody to send it.
    let (mut app, _) = building(30);
    super::build::suggest(&mut lobby_mut(&mut app));
    lobby_mut(&mut app).draft.clock = Some(4.);
    app.update();
    assert!(!writing(&app));
}

/// Ready is final, so it is asked about once; over the player's own changes
/// the suggestion asks too.
#[test]
fn ready_and_the_suggestion_ask_before_they_act() {
    let (mut app, data) = building(300);
    press(&mut app, Press::Build(BuildPress::SaveDeck));
    assert!(matches!(
        lobby(&app).confirmation,
        Some(crate::lobby::confirm::Destructive::Draft(Ask::Ready))
    ));
    press(&mut app, Press::Shared(SharedPress::CancelDestructive));
    assert!(super::builds(lobby(&app)), "still building");
    press(&mut app, Press::Draft(Action::Ask(Ask::Suggest)));
    press(&mut app, Press::Shared(SharedPress::ConfirmDestructive));
    let mut suggested = data
        .current
        .as_ref()
        .unwrap()
        .view
        .as_ref()
        .unwrap()
        .main
        .clone();
    suggested.sort_unstable();
    assert_eq!(mine(&app), suggested);
}

#[test]
fn a_reply_that_never_came_is_a_lost_line() {
    let mut app = desk();
    let draft = Draft::new(&DraftSource::Baylee { set: None }, vec![false, true], 7).unwrap();
    answer(&mut app, What::Read, Ok(table(&draft)));
    lobby_mut(&mut app).draft.request = Some(InFlight {
        reply: Reply::default(),
        what: What::Read,
        age: 31.,
    });
    app.update();
    assert!(lobby(&app).draft.line_down());
    assert!(lobby(&app).draft.picking().is_some(), "the pack stays");
}

/// The picks and decks that reached the pretended gateway.
fn acts(pod: &Pod) -> Vec<DraftAction> {
    pod.asked()
        .into_iter()
        .filter_map(|request| match request {
            DraftRequest::Act { action, .. } => Some(action),
            _ => None,
        })
        .collect()
}

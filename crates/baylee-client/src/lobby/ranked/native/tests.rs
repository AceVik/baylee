use super::*;
use baylee_account::{RankedDeck, RankedSeat, ranked::Assignment};
use baylee_client_core::aiplayers::Opponents;
use bevy::tasks::block_on;

mod refresh;
mod settlement;

fn frozen() -> deck::Frozen {
    let id = Uuid::now_v7();
    deck::Frozen {
        summary: Box::new(baylee_client_core::lobby::DeckSummary {
            id: id.to_string(),
            name: "Test deck".into(),
            format: "standard".into(),
            ..default()
        }),
        version: (id, 1),
        rating_pool: Arc::from([]),
        look: baylee_account::advent::Equipment::default(),
        deck: RankedDeck {
            format: Format::Standard,
            cards: vec!["1 Island".into()],
            sideboard: Vec::new(),
            commanders: Vec::new(),
        },
        digest: [1; 32],
    }
}

pub(super) fn assigned_match(id: Uuid) -> QueueState {
    let mut queue = assigned(*Uuid::now_v7().as_bytes());
    if let QueueState::Assigned { assignment, .. } = &mut queue {
        assignment.match_id = id.into_bytes();
    }
    queue
}

fn assigned(key: Id) -> QueueState {
    QueueState::Assigned {
        key,
        assignment: Assignment {
            match_id: *Uuid::now_v7().as_bytes(),
            host_id: *Uuid::now_v7().as_bytes(),
            origin: "https://playing.invalid".into(),
            format: Format::Standard,
            account: *Uuid::now_v7().as_bytes(),
            seat: 1,
            deck: [1; 32],
            game: None,
            opponent_ai: None,
        },
    }
}

#[test]
fn switching_league_and_division_keeps_the_last_board_while_loading() {
    let previous = Response::Board {
        season: baylee_account::ranked::Season {
            id: [1; 16],
            name: "Season".into(),
            starts: 1,
            ends: None,
        },
        entries: Vec::new(),
        next: None,
    };
    let mut worker = Worker {
        board: Some(previous.clone()),
        ..Worker::default()
    };
    let filter = |division| Request::Board {
        season: None,
        format: Format::Standard,
        track: baylee_account::ranked::Track::Player,
        league: baylee_account::ranked::League::Gold,
        division,
        after: None,
        players: baylee_account::ranked::ai::BoardPlayers::Everyone,
    };
    public::request(&mut worker, filter(None));
    public::request(&mut worker, filter(Some(2)));

    assert!(worker.board_busy);
    assert_eq!(worker.board, Some(previous));
    assert_eq!(
        worker.read_wanted,
        Some(public::BoardJob::Direct(filter(Some(2))))
    );
}

#[test]
fn queue_keeps_its_operation_and_deck_after_an_ambiguous_reply() {
    let mut w = Worker::default();
    finish(&mut w, 7, Reply::Frozen(7, Ok(frozen())));
    let Some(request @ Request::Join { key, .. }) = w.intent.clone() else {
        panic!("join expected")
    };
    finish(
        &mut w,
        7,
        Reply::Queue(request.clone(), Err(Error::Unavailable)),
    );
    assert_eq!(w.intent.as_ref(), Some(&request));
    assert_eq!(w.frozen.as_ref().unwrap().1.digest, [1; 32]);
    finish(&mut w, 7, Reply::Queue(request, Ok(assigned(key))));
    assert!(w.intent.is_none());
    assert!(!w.needs_deck);
}

#[test]
fn assignment_asks_for_the_opponent_once_without_waiting_for_the_next_poll() {
    let (handle, jobs) = central::Handle::queued_for_test();
    let mut worker = Worker::default();
    worker.session(Some(handle));
    let assignment = assigned(*Uuid::now_v7().as_bytes());
    finish(
        &mut worker,
        0,
        Reply::Queue(Request::Status, Ok(assignment.clone())),
    );
    assert!(worker.next.is_some_and(|at| at <= Instant::now()));
    let (match_id, _) = worker.unnamed_match().expect("new match");
    dispatch(&mut worker, true, false, None);
    assert!(jobs.try_recv().is_ok());
    assert!(worker.unnamed_match().is_none());
    worker.inbox = None;
    let opponent = Opponent {
        match_id,
        name: Some("Sam#0012".into()),
        ai: None,
    };
    finish(&mut worker, 0, Reply::Opponent(match_id, Ok(opponent)));
    assert_eq!(worker.active_opponent_handle(), Some("Sam#0012"));
    finish(
        &mut worker,
        0,
        Reply::Queue(Request::Status, Ok(assignment)),
    );
    assert!(worker.unnamed_match().is_none());
    assert!(jobs.try_recv().is_err());
}

#[test]
fn a_busy_account_mailbox_does_not_consume_the_opponent_lookup() {
    let (handle, jobs) = central::Handle::queued_for_test();
    drop(jobs);
    let mut worker = Worker::default();
    worker.session(Some(handle));
    worker.observe(assigned(*Uuid::now_v7().as_bytes()));
    dispatch(&mut worker, true, false, None);
    assert!(worker.inbox.is_none());
    assert!(worker.unnamed_match().is_some());
}

#[test]
fn another_devices_queue_with_identical_cards_does_not_wear_this_devices_frozen_look() {
    let mut worker = Worker::default();
    finish(&mut worker, 7, Reply::Frozen(7, Ok(frozen())));
    let Some(Request::Join { key, .. }) = worker.intent.clone() else {
        panic!("expected an admission key")
    };
    worker.observe(assigned(key));
    assert!(worker.frozen.is_some());
    let (id, shown) = worker.registered_deck().unwrap();
    assert_eq!(id.to_string(), shown.id);
    assert_eq!(shown.name, "Test deck");
    worker.observe(assigned(*Uuid::now_v7().as_bytes()));
    assert!(worker.frozen.is_none() && worker.needs_deck);
    assert!(worker.registered_deck().is_none());
}

#[test]
fn a_late_read_from_a_departed_home_does_not_join() {
    let mut w = Worker::default();
    finish(&mut w, 11, Reply::Frozen(10, Ok(frozen())));
    assert_eq!(w.error, Some(Error::Conflict));
    assert!(w.intent.is_none() && w.frozen.is_none());
}

#[test]
fn ending_the_account_detaches_an_in_flight_ranked_status_answer() {
    let (handle, _jobs) = central::Handle::queued_for_test();
    let mut worker = Worker::default();
    worker.session(Some(handle));
    let old: Inbox = Arc::default();
    worker.inbox = Some(old.clone());
    worker.session(None);
    *old.lock().unwrap() = Some(Reply::Queue(
        Request::Status,
        Ok(assigned(*Uuid::now_v7().as_bytes())),
    ));
    assert!(worker.inbox.is_none() && worker.session.is_none());
    assert_eq!(worker.queue, QueueState::Idle);
    assert!(worker.played.is_none());
}

#[test]
fn an_unchanged_queue_does_not_rebuild_and_a_live_game_needs_no_local_deck() {
    let mut w = Worker::default();
    let pending = assigned(*Uuid::now_v7().as_bytes());
    w.observe(pending.clone());
    assert!(w.needs_deck);
    let revision = w.revision;
    w.observe(pending.clone());
    assert_eq!(w.revision, revision);
    let QueueState::Assigned {
        key,
        mut assignment,
    } = pending
    else {
        unreachable!()
    };
    assignment.game = Some(*Uuid::now_v7().as_bytes());
    w.observe(QueueState::Assigned { key, assignment });
    assert!(!w.needs_deck);
}

#[test]
fn only_the_assigned_game_receives_the_one_seat_capability() {
    let QueueState::Assigned { mut assignment, .. } = assigned(*Uuid::now_v7().as_bytes()) else {
        unreachable!()
    };
    let game = Uuid::now_v7();
    assignment.game = Some(*game.as_bytes());
    let play = RankedPlay {
        fence: baylee_account::ranked::replica::Fence {
            match_id: assignment.match_id,
            generation: 1,
        },
        relay_origin: "https://central.invalid".into(),
        assignment,
        renew_at: Instant::now(),
        seat: RankedSeat {
            game_id: game,
            seat: 1,
            seat_token: zeroize::Zeroizing::new("one seat".into()),
        },
    };
    let game_only = ticket(play);
    assert_eq!(game_only.gateway, "https://central.invalid");
    assert_eq!(game_only.game_id, game.to_string());
    assert_eq!(game_only.seat.get(), 1);
    assert_eq!(game_only.seat_token, "one seat");
    assert!(!game_only.watch);
}

#[test]
fn declining_an_assigned_hosts_terms_only_cancels_that_reserved_match() {
    use crate::lobby::{LobbyEvent, Scrolled, front::terms::Subject};
    use baylee_client_core::{i18n::Lang, terms::Ask};
    let mut state = LobbyState::default();
    let home = "https://home.invalid";
    state.gateway = home.into();
    let _ = state.lobby.apply(LobbyEvent::LoggedIn {
        token: "test-home-lobby".into(),
        username: Some("local-home".into()),
    });
    central::enable(&mut state);
    let (handle, _jobs) = central::Handle::queued_for_test();
    state.central.as_mut().unwrap().handle = Some(handle.clone());
    state.ranked_net.session(Some(handle));
    let key = *Uuid::now_v7().as_bytes();
    state.ranked_net.observe(assigned(key));
    state.terms_subject = Subject::Ranked;
    state.terms.ask(Lang::En);
    consent::perform(Ask::SignOut, &mut state, &mut Scrolled::default());
    assert_eq!(state.ranked_net.intent, Some(Request::Cancel { key }));
    assert!(state.central_ready());
    assert_eq!(state.gateway, home);
    assert_eq!(state.lobby.token(), Some("test-home-lobby"));
    assert_eq!(state.terms_subject, Subject::Gateway);
    assert!(!state.terms.up());
}

#[test]
fn rejected_registration_cannot_mint_a_queue_ticket() {
    let mut state = LobbyState::new();
    let worker = &mut state.ranked_net;
    worker.busy = true;
    finish(
        worker,
        7,
        Reply::Frozen(
            7,
            Err(deck::FreezeError::InvalidDeck(Rejection::MissingVerdicts(
                1,
            ))),
        ),
    );
    assert!(worker.intent.is_none());
    assert!(worker.registered_deck().is_none());
    assert!(!worker.busy);
    assert_eq!(worker.deck_rejection, Some(Rejection::MissingVerdicts(1)));
}

/// Real Bevy presses through the inline card and native queue worker. Hold the
/// account job in flight so the test can observe the selected input and linearize
/// its two authenticated replies without needing a window or live credentials.
#[test]
#[allow(clippy::too_many_lines)] // one flow of presses, end to end
fn inline_play_presses_freeze_the_chosen_deck_once_and_cancel_the_joined_ticket() {
    use crate::lobby::{
        LobbyEvent, Press,
        ranked::Action,
        tests::{headless, press, settle, stocked},
    };
    use baylee_client_core::lobby::DeckSummary;

    let mut app = headless();
    stocked(&mut app);
    let wanted = Uuid::now_v7();
    let (handle, _jobs) = central::Handle::queued_for_test();
    let epoch = {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        central::enable(&mut state);
        state.gateway_selected = true;
        state.central.as_mut().unwrap().handle = Some(handle.clone());
        let decks = [Uuid::now_v7(), wanted]
            .into_iter()
            .map(|id| {
                handle.set_listed_revision_for_test(id, 3);
                DeckSummary {
                    id: id.to_string(),
                    name: id.to_string(),
                    format: Format::Highlander.as_str().into(),
                    ..Default::default()
                }
            })
            .collect();
        state.lobby.apply(LobbyEvent::Decks(decks));
        state.ranked_net.session(Some(handle));
        state.ranked_net.inbox = Some(Arc::default());
        state.gateway_epoch
    };
    settle(&mut app);
    let tap = |app: &mut App, action| {
        press(app, Press::Ranked(action));
        settle(app);
    };
    tap(&mut app, Action::Open);
    tap(&mut app, Action::Format(Format::Highlander));
    {
        let state = app.world().resource::<LobbyState>();
        assert!(
            state.ranked_net.preview_busy,
            "the owner sees a rating without a reveal click"
        );
    }
    tap(&mut app, Action::ToggleDecks);
    {
        let world = app.world_mut();
        let mut query =
            world.query_filtered::<Entity, With<crate::shellkit::surfaces::ModalScrim>>();
        assert_eq!(query.iter(world).count(), 1);
        let state = world.resource::<LobbyState>();
        assert!(state.ranked.show_decks && state.deck_picker.only_legal);
    }
    tap(&mut app, Action::Deck(wanted));
    assert!(!app.world().resource::<LobbyState>().ranked.show_decks);
    // Direct two-choice toggle on the desk — no modal dialog opens on Join.
    tap(&mut app, Action::Opponents(Opponents::Any));
    tap(&mut app, Action::Join);
    assert!(
        app.world().resource::<LobbyState>().confirmation.is_none(),
        "ranked search must start directly with no extra opponent modal"
    );
    let ticket = {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        let worker = &mut state.ranked_net;
        let (from, format, selected) = worker.selecting.take().expect("real freeze request");
        assert_eq!(
            (from, format, selected.id()),
            (epoch, Format::Highlander, wanted)
        );
        assert!(worker.intent.is_none());
        let mut answer = frozen();
        answer.deck.format = format;
        answer.version = (wanted, 3);
        answer.summary.id = wanted.to_string();
        answer.summary.format = format.as_str().into();
        // This is the authenticated freeze completion the account job delivers.
        finish(worker, epoch, Reply::Frozen(epoch, Ok(answer)));
        worker.intent.clone().unwrap()
    };
    let Request::Join {
        key,
        format: Format::Highlander,
        deck,
    } = ticket
    else {
        panic!("expected the Highlander queue request for the frozen deck");
    };
    assert_eq!(deck, [1; 32]);
    assert_eq!(
        app.world().resource::<LobbyState>().ranked_net.ticket_ai,
        Some((key, AiOpponents::Any)),
        "the join carries the selected choice, retry after retry"
    );
    tap(&mut app, Action::Back);
    tap(&mut app, Action::Open);
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        let worker = &mut state.ranked_net;
        assert_eq!(worker.intent.as_ref(), Some(&ticket));
        assert!(
            worker.selecting.is_none(),
            "returning to the card must not refreeze"
        );
        finish(
            worker,
            epoch,
            Reply::Queue(
                ticket,
                Ok(QueueState::Waiting {
                    key,
                    format: Format::Highlander,
                    queued_at: 3,
                    ai_fill_in_at: None,
                }),
            ),
        );
    }
    settle(&mut app);
    {
        let state = app.world().resource::<LobbyState>();
        let (registered, summary) = super::super::queue::selected(state).unwrap();
        assert_eq!(registered, wanted);
        assert_eq!(
            summary.name, "Test deck",
            "the search shows the frozen name, not a shelf row"
        );
    }
    tap(&mut app, Action::Cancel);
    tap(&mut app, Action::Back);
    tap(&mut app, Action::Open);
    let worker = &app.world().resource::<LobbyState>().ranked_net;
    assert_eq!(worker.intent, Some(Request::Cancel { key }));
    assert!(worker.selecting.is_none());
}

fn waiting(key: Id, queued_at: i64, ai_fill_in_at: Option<i64>) -> QueueState {
    QueueState::Waiting {
        key,
        format: Format::Standard,
        queued_at,
        ai_fill_in_at,
    }
}

/// "Nur Menschen" while a search waits: Central keeps a ticket's choice
/// for its key, so the ticket is cancelled and the deck joins again under a
/// new key, while the desk keeps showing the search and its clock.
#[test]
fn a_search_moves_to_another_choice_without_passing_through_idle() {
    let mut state = LobbyState::new();
    let w = &mut state.ranked_net;
    w.ai = AiOpponents::Local;
    finish(w, 7, Reply::Frozen(7, Ok(frozen())));
    let Some(request @ Request::Join { key, .. }) = w.intent.clone() else {
        panic!("join expected")
    };
    let now = w.central_now();
    finish(
        w,
        7,
        Reply::Queue(request, Ok(waiting(key, now, Some(now + 60)))),
    );
    assert_eq!(w.ticket_choice(), Some(AiOpponents::Local));
    assert_eq!(w.searching_since(), Some(now));
    assert!(switch(&mut state, AiOpponents::None, "deck"));
    let w = &mut state.ranked_net;
    assert_eq!(w.intent, Some(Request::Cancel { key }));
    assert!(w.switching());
    assert_eq!(w.fill_in_at(), None, "the countdown goes at once");
    finish(
        w,
        7,
        Reply::Queue(Request::Cancel { key }, Ok(QueueState::Idle)),
    );
    assert!(
        matches!(w.shown_queue(), QueueState::Waiting { .. }),
        "the desk never shows the Idle between the two searches"
    );
    assert_eq!(w.searching_since(), Some(now));
    finish(w, 7, Reply::Frozen(7, Ok(frozen())));
    let Some(request @ Request::Join { key: second, .. }) = w.intent.clone() else {
        panic!("the second join expected")
    };
    assert_ne!(second, key, "a new key, since the old one keeps its choice");
    assert_eq!(w.ticket_ai, Some((second, AiOpponents::None)));
    finish(
        w,
        7,
        Reply::Queue(request, Ok(waiting(second, now + 2, None))),
    );
    assert!(!w.switching());
    assert_eq!(
        w.searching_since(),
        Some(now),
        "the search's clock does not start again"
    );
}

/// A refused cancel ends the move, and the desk shows where the queue
/// really stands; leaving the queue mid-move drops the join that follows.
#[test]
fn a_refused_or_abandoned_move_shows_the_real_queue() {
    let mut state = LobbyState::new();
    let key = *Uuid::now_v7().as_bytes();
    state.ranked_net.queue = waiting(key, 5, Some(65));
    state.ranked_net.ticket_ai = Some((key, AiOpponents::Any));
    assert!(switch(&mut state, AiOpponents::Local, "deck"));
    finish(
        &mut state.ranked_net,
        7,
        Reply::Queue(Request::Cancel { key }, Err(Error::Rejected)),
    );
    assert!(!state.ranked_net.switching());
    assert_eq!(state.ranked_net.error, Some(Error::Rejected));
    state.ranked_net.error = None;
    assert!(switch(&mut state, AiOpponents::Local, "deck"));
    cancel(&mut state);
    assert!(!state.ranked_net.switching());
    assert_eq!(state.ranked_net.intent, Some(Request::Cancel { key }));
}

/// The countdown counts on Central's clock: the join that minted the ticket
/// says what Central's now was, and near the time the worker asks on the
/// second, since fill-in happens inside this account's own poll.
#[test]
fn the_countdown_counts_on_centrals_clock_and_polls_near_its_time() {
    let mut w = Worker::default();
    finish(&mut w, 7, Reply::Frozen(7, Ok(frozen())));
    let Some(request @ Request::Join { key, .. }) = w.intent.clone() else {
        panic!("join expected")
    };
    let local = w.central_now();
    // Central's clock stands 40 seconds behind this one.
    let central = local - 40;
    finish(
        &mut w,
        7,
        Reply::Queue(request, Ok(waiting(key, central, Some(central + 60)))),
    );
    assert!(
        (w.central_now() - central).abs() <= 1,
        "{}",
        w.central_now()
    );
    assert_eq!(
        baylee_client_core::aiplayers::FillIn::at(w.central_now(), w.fill_in_at()),
        baylee_client_core::aiplayers::FillIn::Later
    );
    let soon = w.central_now() + 2;
    finish(
        &mut w,
        7,
        Reply::Queue(Request::Status, Ok(waiting(key, central, Some(soon)))),
    );
    let due = w.next.expect("polls again");
    assert!(due <= Instant::now() + Duration::from_secs(2));
}

/// A search found at launch says nothing of whom it accepts: no kind is
/// shown for it.
#[test]
fn a_ticket_this_client_did_not_send_names_no_kind() {
    let mut w = Worker::default();
    w.observe(waiting(*Uuid::now_v7().as_bytes(), 5, Some(65)));
    assert_eq!(w.ticket_choice(), None);
    assert_eq!(w.fill_in_at(), Some(65), "the countdown still shows");
}

fn assigned_against(
    key: Id,
    opponent_ai: Option<baylee_account::ranked::ai::AiBadge>,
) -> QueueState {
    let QueueState::Assigned { mut assignment, .. } = assigned(key) else {
        unreachable!("assigned() builds an assignment")
    };
    assignment.opponent_ai = opponent_ai;
    QueueState::Assigned { key, assignment }
}

/// A match can come in the poll already under way when the person moves
/// the search, most likely at the countdown's end. An AI they have just
/// turned away is cancelled and the search joins again; a person is played,
/// and the cancel that was to follow is dropped.
#[test]
fn a_match_that_comes_first_is_played_only_if_the_new_choice_takes_it() {
    let house = baylee_account::ranked::ai::AiBadge {
        kind: baylee_account::ranked::ai::AiKind::House,
        label: "Haus-KI · Expert".into(),
    };
    for (opponent, played) in [(Some(house), false), (None, true)] {
        let mut state = LobbyState::new();
        let key = *Uuid::now_v7().as_bytes();
        state.ranked_net.queue = waiting(key, 5, Some(65));
        state.ranked_net.ticket_ai = Some((key, AiOpponents::Local));
        assert!(switch(&mut state, AiOpponents::None, "deck"));
        let w = &mut state.ranked_net;
        finish(
            w,
            7,
            Reply::Queue(Request::Status, Ok(assigned_against(key, opponent))),
        );
        if played {
            assert!(!w.switching());
            assert_eq!(w.intent, None, "the match against a person is played");
        } else {
            assert!(w.switching(), "the search still shows as moving");
            assert_eq!(w.intent, Some(Request::Cancel { key }));
            assert!(matches!(w.shown_queue(), QueueState::Waiting { .. }));
        }
    }
}

#[test]
#[allow(clippy::too_many_lines)]
fn desk_follows_the_pages_format_once_a_search_ends_or_is_left() {
    use crate::lobby::{
        LobbyEvent, Press,
        ranked::Action,
        tests::{headless, press, settle, stocked},
    };
    use baylee_account::ranked::{DeckResult, League, Outcome, Rank};
    use baylee_client_core::lobby::DeckSummary;

    let mut app = headless();
    stocked(&mut app);
    let standard = Uuid::now_v7();
    let commander = Uuid::now_v7();
    let highlander = Uuid::now_v7();
    let (handle, _jobs) = central::Handle::queued_for_test();
    let key = *Uuid::now_v7().as_bytes();
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        central::enable(&mut state);
        state.gateway_selected = true;
        state.central.as_mut().unwrap().handle = Some(handle.clone());
        let decks = [
            (standard, "Morgenrot", Format::Standard),
            (commander, "Solstice", Format::Commander),
            (highlander, "Sternenmeer", Format::Highlander),
        ]
        .into_iter()
        .map(|(id, name, format)| DeckSummary {
            id: id.to_string(),
            name: name.into(),
            format: format.as_str().into(),
            ..Default::default()
        })
        .collect();
        state.lobby.apply(LobbyEvent::Decks(decks));
        state.ranked_net.session(Some(handle));
        state.ranked_net.inbox = Some(Arc::default());
        state.ranked_net.observe(waiting(key, 10, None));
    }
    settle(&mut app);
    press(&mut app, Press::Ranked(Action::Open));
    settle(&mut app);
    press(&mut app, Press::Ranked(Action::Format(Format::Commander)));
    settle(&mut app);
    {
        let state = app.world().resource::<LobbyState>();
        assert_eq!(
            super::super::queue::effective_format(state),
            Format::Standard,
            "the active search keeps its own format while waiting"
        );
    }
    // Leaving the queue unlocks the desk so it follows the page's Commander format.
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        let inbox: Inbox = Arc::default();
        *inbox.lock().unwrap() = Some(Reply::Queue(Request::Cancel { key }, Ok(QueueState::Idle)));
        state.ranked_net.inbox = Some(inbox);
    }
    settle(&mut app);
    {
        let state = app.world().resource::<LobbyState>();
        assert_eq!(
            super::super::queue::effective_format(state),
            Format::Commander
        );
        assert_eq!(
            super::super::queue::selected(state).map(|(id, _)| id),
            Some(commander)
        );
    }
    // Same when a search finishes in Commander after the page moved to Highlander.
    let key2 = *Uuid::now_v7().as_bytes();
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        state.ranked_net.observe(QueueState::Waiting {
            key: key2,
            format: Format::Commander,
            queued_at: 20,
            ai_fill_in_at: None,
        });
    }
    settle(&mut app);
    press(&mut app, Press::Ranked(Action::Format(Format::Highlander)));
    settle(&mut app);
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        let rank = Rank {
            league: League::Gold,
            division: Some(2),
            champion_place: None,
        };
        let inbox: Inbox = Arc::default();
        *inbox.lock().unwrap() = Some(Reply::Queue(
            Request::Status,
            Ok(QueueState::Finished {
                key: key2,
                match_id: *Uuid::now_v7().as_bytes(),
                format: Format::Commander,
                outcome: Outcome::FirstWins,
                seat: 0,
                elo: 1800,
                delta: 12,
                before: rank,
                after: rank,
                deck: DeckResult {
                    before: rank,
                    after: rank,
                    elo: 1800,
                    delta: 10,
                    placement_games: 10,
                },
                opponent_ai: None,
            }),
        ));
        state.ranked_net.inbox = Some(inbox);
    }
    settle(&mut app);
    let state = app.world().resource::<LobbyState>();
    assert_eq!(
        super::super::queue::effective_format(state),
        Format::Highlander
    );
    assert_eq!(
        super::super::queue::selected(state).map(|(id, _)| id),
        Some(highlander)
    );
}

fn sample_season() -> baylee_account::ranked::Season {
    baylee_account::ranked::Season {
        id: [9; 16],
        name: "Spring".into(),
        starts: 1,
        ends: None,
    }
}

fn sample_row(
    account: [u8; 16],
    league: baylee_account::ranked::League,
    deck: Option<[u8; 32]>,
) -> baylee_account::ranked::Row {
    baylee_account::ranked::Row {
        account,
        name: Some("Player".into()),
        tag: Some(1),
        standing: baylee_account::ranked::Standing {
            format: Format::Standard,
            track: baylee_account::ranked::Track::Player,
            deck,
            elo: 1500,
            games: 10,
            wins: 6,
            losses: 4,
            draws: 0,
            placement_games: 10,
            career: baylee_account::ranked::Record::default(),
            rank: baylee_account::ranked::Rank {
                league,
                division: Some(2),
                champion_place: None,
            },
        },
        ai: None,
    }
}

#[test]
fn resolve_highest_populated_scans_from_champion_down_to_first_nonempty_league() {
    use baylee_account::ranked::{League, Track, ai::BoardPlayers};
    let mut probed = Vec::new();
    let cancel = std::sync::atomic::AtomicBool::new(false);
    let outcome = block_on(public::resolve_highest_populated(
        None,
        Format::Standard,
        Track::Player,
        BoardPlayers::Everyone,
        &cancel,
        async |req| {
            let Request::Board { league, .. } = req else {
                panic!("unexpected request");
            };
            probed.push(league);
            let entries = if league == League::Silver {
                vec![sample_row([1; 16], League::Silver, None)]
            } else {
                Vec::new()
            };
            Ok(Response::Board {
                season: sample_season(),
                entries,
                next: None,
            })
        },
    ))
    .expect("resolve_highest_populated succeeds");

    assert_eq!(
        probed,
        vec![
            League::Champion,
            League::Grandmaster,
            League::Master,
            League::Diamond,
            League::Platinum,
            League::Gold,
            League::Silver,
        ]
    );
    let resolved = outcome.resolved.expect("resolved metadata");
    assert_eq!(resolved.league, League::Silver);
    assert_eq!(resolved.division, None);
    assert!(!resolved.found_self);
}

#[test]
fn resolve_highest_populated_falls_back_to_champion_when_empty_and_respects_cancel() {
    use baylee_account::ranked::{League, Track, ai::BoardPlayers};
    let cancel = std::sync::atomic::AtomicBool::new(false);
    let empty_outcome = block_on(public::resolve_highest_populated(
        None,
        Format::Standard,
        Track::Player,
        BoardPlayers::Everyone,
        &cancel,
        async |_| {
            Ok(Response::Board {
                season: sample_season(),
                entries: Vec::new(),
                next: None,
            })
        },
    ))
    .expect("empty ladder resolves to Champion");
    assert_eq!(
        empty_outcome.resolved.expect("resolved").league,
        League::Champion
    );

    cancel.store(true, std::sync::atomic::Ordering::Release);
    let err = block_on(public::resolve_highest_populated(
        None,
        Format::Standard,
        Track::Player,
        BoardPlayers::Everyone,
        &cancel,
        async |_| panic!("cancelled job must not fetch"),
    ))
    .unwrap_err();
    assert_eq!(err, Error::Busy);
}

#[test]
fn resolve_find_self_walks_pages_and_builds_cursor_trail() {
    use baylee_account::ranked::{Cursor, League, Track, ai::BoardPlayers};
    let cancel = std::sync::atomic::AtomicBool::new(false);
    let cursor_page2 = Cursor {
        elo: 1500,
        account: [2; 16],
        deck: None,
    };
    let self_id = [42; 16];
    let outcome = block_on(public::resolve_find_self(
        None,
        Format::Standard,
        Track::Player,
        League::Gold,
        Some(2),
        BoardPlayers::Everyone,
        self_id,
        None,
        &cancel,
        async |req| {
            let Request::Board { after, .. } = req else {
                panic!("unexpected request");
            };
            if after.is_none() {
                Ok(Response::Board {
                    season: sample_season(),
                    entries: vec![
                        sample_row([1; 16], League::Gold, None),
                        sample_row([2; 16], League::Gold, None),
                    ],
                    next: Some(cursor_page2),
                })
            } else {
                Ok(Response::Board {
                    season: sample_season(),
                    entries: vec![sample_row(self_id, League::Gold, None)],
                    next: None,
                })
            }
        },
    ))
    .expect("resolve_find_self succeeds");
    let resolved = outcome.resolved.expect("resolved metadata");
    assert!(resolved.found_self);
    assert_eq!(resolved.league, League::Gold);
    assert_eq!(resolved.division, Some(2));
    assert_eq!(resolved.pages, vec![(cursor_page2, 2)]);
}

#[test]
fn resolve_find_self_matches_deck_digest_and_falls_back_on_miss() {
    use baylee_account::ranked::{Cursor, League, Track, ai::BoardPlayers};
    let cancel = std::sync::atomic::AtomicBool::new(false);
    let cursor_page2 = Cursor {
        elo: 1500,
        account: [2; 16],
        deck: None,
    };
    let self_id = [42; 16];
    let target_deck = [88; 32];
    let deck_outcome = block_on(public::resolve_find_self(
        None,
        Format::Standard,
        Track::Deck,
        League::Platinum,
        Some(1),
        BoardPlayers::Everyone,
        self_id,
        Some(target_deck),
        &cancel,
        async |req| {
            let Request::Board { after, .. } = req else {
                panic!("unexpected request");
            };
            if after.is_none() {
                Ok(Response::Board {
                    season: sample_season(),
                    entries: vec![sample_row(self_id, League::Platinum, Some([11; 32]))],
                    next: Some(cursor_page2),
                })
            } else {
                Ok(Response::Board {
                    season: sample_season(),
                    entries: vec![sample_row(self_id, League::Platinum, Some(target_deck))],
                    next: None,
                })
            }
        },
    ))
    .expect("deck match resolves");
    let deck_resolved = deck_outcome.resolved.expect("resolved");
    assert!(deck_resolved.found_self);
    assert_eq!(deck_resolved.pages, vec![(cursor_page2, 1)]);

    let miss_outcome = block_on(public::resolve_find_self(
        None,
        Format::Standard,
        Track::Player,
        League::Gold,
        Some(2),
        BoardPlayers::Everyone,
        self_id,
        None,
        &cancel,
        async |_| {
            Ok(Response::Board {
                season: sample_season(),
                entries: vec![sample_row([5; 16], League::Gold, None)],
                next: None,
            })
        },
    ))
    .expect("miss falls back to page 1");
    let miss_resolved = miss_outcome.resolved.expect("resolved");
    assert!(!miss_resolved.found_self);
    assert!(miss_resolved.pages.is_empty());
}

#[test]
fn resolve_jump_to_last_continues_from_known_cursors_to_final_page() {
    use baylee_account::ranked::{Cursor, League, Track, ai::BoardPlayers};
    let cancel = std::sync::atomic::AtomicBool::new(false);
    let c2 = Cursor {
        elo: 1600,
        account: [2; 16],
        deck: None,
    };
    let c3 = Cursor {
        elo: 1500,
        account: [3; 16],
        deck: None,
    };
    let mut seen_after = Vec::new();
    let outcome = block_on(public::resolve_jump_to_last(
        None,
        Format::Standard,
        Track::Player,
        League::Gold,
        Some(2),
        BoardPlayers::Everyone,
        vec![(c2, 2)],
        &cancel,
        async |req| {
            let Request::Board { after, .. } = req else {
                panic!("unexpected request");
            };
            seen_after.push(after);
            if after == Some(c2) {
                Ok(Response::Board {
                    season: sample_season(),
                    entries: vec![
                        sample_row([3; 16], League::Gold, None),
                        sample_row([4; 16], League::Gold, None),
                    ],
                    next: Some(c3),
                })
            } else {
                Ok(Response::Board {
                    season: sample_season(),
                    entries: vec![sample_row([5; 16], League::Gold, None)],
                    next: None,
                })
            }
        },
    ))
    .expect("resolve_jump_to_last succeeds");
    assert_eq!(seen_after, vec![Some(c2), Some(c3)]);
    let resolved = outcome.resolved.expect("resolved metadata");
    assert!(resolved.explicit_jump);
    assert!(!resolved.found_self);
    assert_eq!(resolved.pages, vec![(c2, 2), (c3, 4)]);
}

/// The host is the one that decides. Its "no" is said, the match is given
/// back at once and never asked for again, and the reason outlives it.
#[test]
fn a_deck_the_host_refuses_gives_the_match_back_and_says_why() {
    let mut worker = Worker::default();
    let queue = assigned(*Uuid::now_v7().as_bytes());
    let QueueState::Assigned { key, assignment } = &queue else {
        unreachable!()
    };
    let (key, match_id) = (*key, assignment.match_id);
    worker.observe(queue.clone());
    let why = Rejection::AtHost(Some(Box::new(Rejection::MissingVerdicts(1))));
    let refused = SeatReply {
        host: None,
        play: Err(Error::Rejected),
        refused: Some(why.clone()),
    };
    finish(&mut worker, 0, Reply::Seat(Box::new(refused)));
    assert_eq!(worker.intent, Some(Request::Cancel { key }));
    assert_eq!(worker.refused_match, Some(match_id));

    // Central gives the match back, or keeps it a while: the word stays.
    for next in [queue, QueueState::Idle, QueueState::Idle] {
        let request = Request::Cancel { key };
        finish(&mut worker, 0, Reply::Queue(request, Ok(next)));
        assert_eq!(worker.deck_rejection, Some(why.clone()));
        assert!(worker.error.is_some());
    }
    assert!(worker.intent.is_none() && !worker.busy);

    // Another search starts with a clean desk.
    worker.observe(QueueState::Waiting {
        key: [9; 16],
        format: Format::Standard,
        queued_at: 1,
        ai_fill_in_at: None,
    });
    assert_eq!(worker.deck_rejection, None);
    assert_eq!(worker.refused_match, None);
}

/// Central refuses the search of a player an administrator keeps out: until when and
/// why stands on the desk until the next search.
#[test]
fn a_search_an_administrator_keeps_out_says_until_when_and_why() {
    let mut worker = Worker::default();
    let joins = || Request::Join {
        key: [9; 16],
        format: Format::Standard,
        deck: [3; 32],
    };
    worker.intent = Some(joins());
    let bar = Bar {
        since: 1,
        until: 2,
        reason: "Left on purpose.".to_owned(),
    };
    finish(&mut worker, 0, Reply::Barred(joins(), bar.clone()));
    assert_eq!(worker.error, Some(Error::Rejected));
    // Central is asked on how the queue stands, and nothing asks for the seat again.
    for _ in 0..2 {
        finish(
            &mut worker,
            0,
            Reply::Queue(Request::Status, Ok(QueueState::Idle)),
        );
        assert_eq!(worker.barred, Some(bar.clone()));
        assert_eq!(worker.error, Some(Error::Rejected));
        assert!(worker.intent.is_none() && !worker.busy);
    }
    // One that is refused without it is no longer said to be kept out.
    finish(&mut worker, 0, Reply::Queue(joins(), Err(Error::Rejected)));
    assert_eq!(worker.barred, None);
}

/// A game that exists is never given up for a word about a deck.
#[test]
fn a_running_game_is_not_given_back() {
    for bound in [true, false] {
        let mut worker = Worker::default();
        let mut queue = assigned(*Uuid::now_v7().as_bytes());
        let QueueState::Assigned { assignment, .. } = &mut queue else {
            unreachable!()
        };
        // Known to Central, or only to this client's own socket.
        if bound {
            assignment.game = Some(*Uuid::now_v7().as_bytes());
        } else {
            worker.played = Some(assignment.match_id);
        }
        worker.observe(queue);
        let refused = SeatReply {
            host: None,
            play: Err(Error::Rejected),
            refused: Some(Rejection::AtHost(None)),
        };
        finish(&mut worker, 0, Reply::Seat(Box::new(refused)));
        assert_eq!(worker.intent, None);
        assert_eq!(worker.refused_match, None);
        assert_eq!(worker.deck_rejection, None);
    }
}

/// A running ranked game whose socket is gone: the host refuses the seat once
/// (it restarts, say), Central's status stays the same, and the seat is asked
/// for again while its clock runs. At the desk the refusal waits for the
/// player.
#[test]
fn a_seat_refused_in_a_running_game_is_asked_for_again() {
    use baylee_account::ranked::replica::{ConsentState, Fence, Head, Phase, SeatStatus};
    let queue = assigned(*Uuid::now_v7().as_bytes());
    let QueueState::Assigned { assignment, .. } = &queue else {
        unreachable!()
    };
    let status = SeatStatus {
        fence: Fence {
            match_id: assignment.match_id,
            generation: 1,
        },
        host_id: assignment.host_id,
        origin: assignment.origin.clone(),
        game: assignment.game,
        phase: Phase::Playing,
        head: Head {
            position: 266,
            chain: [1; 32],
        },
        consent: ConsentState::Ready,
        clock: None,
    };
    let mut worker = Worker {
        played: Some(assignment.match_id),
        ..Worker::default()
    };
    worker.observe(queue);
    worker.needs_deck = false;
    worker.table.observe(status.clone());
    assert!(
        worker.seat_to_take(false, true).is_some(),
        "the socket is gone"
    );

    let refused = SeatReply {
        host: None,
        play: Err(Error::Rejected),
        refused: None,
    };
    finish(&mut worker, 0, Reply::Seat(Box::new(refused)));
    assert!(
        worker.seat_to_take(false, true).is_none(),
        "Central is asked first"
    );
    // The next status says what the last one said.
    worker.table.observe(status);
    worker.recheck = false;
    assert!(worker.seat_to_take(false, true).is_some());
    worker.played = None;
    assert!(worker.seat_to_take(true, false).is_none(), "the desk waits");
}

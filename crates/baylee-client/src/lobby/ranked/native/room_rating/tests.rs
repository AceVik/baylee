use super::*;
use crate::lobby::http::submitted::worn::bind_for_test;
use baylee_account::ranked::{League, Rank};
use baylee_client_core::lobby::{
    DeckSummary, GameListing, GameMode, GameSeat, GameSummary, LobbyEvent, SeatHandover,
};
use uuid::Uuid;

fn rating(source: PreviewSource) -> DeckPreview {
    DeckPreview {
        format: Format::Standard,
        source,
        elo: 1600,
        edit_loss: 0,
        rank: Rank {
            league: League::Silver,
            division: Some(2),
            champion_place: None,
        },
        placement_games: 10,
        changed_copies: 0,
        compared_copies: 60,
    }
}

fn room() -> (LobbyState, mpsc::Receiver<central::Job>, Source) {
    let mut state = LobbyState::default();
    central::restored_for_test(&mut state, Vec::new());
    let (account, jobs) = central::Handle::queued_for_test();
    let id = Uuid::now_v7();
    account.set_listed_revision_for_test(id, 4);
    state.central.as_mut().unwrap().handle = Some(account.clone());
    state.ranked_net.session(Some(account));
    state.gateway = "https://home.invalid".into();
    let _ = state.lobby.apply(LobbyEvent::LoggedIn {
        token: "1".repeat(64),
        username: None,
    });
    let _ = state.lobby.apply(LobbyEvent::Decks(vec![DeckSummary {
        id: id.to_string(),
        name: "Lantern".into(),
        format: "standard".into(),
        ..default()
    }]));
    let game_id = Uuid::now_v7().to_string();
    let _ = state.lobby.host(GameMode::Open);
    let _ = state.lobby.apply(LobbyEvent::Seated(SeatHandover {
        game_id: game_id.clone(),
        seat: 0,
        seat_token: "b".repeat(64),
        local: false,
    }));
    let _ = state
        .lobby
        .apply(LobbyEvent::Games(GameListing::of(vec![GameSummary {
            id: game_id,
            state: "waiting".into(),
            seats: vec![GameSeat {
                you: true,
                taken: true,
                seat: 0,
                deck: "Lantern".into(),
                format: "standard".into(),
                ..default()
            }],
            ..default()
        }])));
    bind_for_test(&mut state, id, 4);
    state.room_deck_seat = Some(0);
    (state, jobs, Source::at_revision(id, 4))
}

fn advance(state: &mut LobbyState, now: Instant) {
    let mut cache = std::mem::take(&mut state.ranked_net.room_ratings);
    cache.advance(selection(state).as_ref(), now, in_room(state));
    state.ranked_net.room_ratings = cache;
}

#[test]
fn shelf_and_picker_only_reuse_recorded_ratings_without_requesting_a_deck() {
    let (mut state, jobs, source) = room();
    let deck = state.lobby.decks()[0].clone();
    let now = Instant::now();
    for kind in [PreviewSource::New, PreviewSource::Inherited] {
        state
            .ranked_net
            .room_ratings
            .remember(source, rating(kind), now);
        assert!(recorded_deck(&state, &deck).is_none());
    }
    let value = rating(PreviewSource::Recorded);
    state.ranked_net.room_ratings.remember(source, value, now);
    assert_eq!(recorded_deck(&state, &deck), Some(value));
    let twin = DeckSummary {
        id: Uuid::now_v7().to_string(),
        ..deck.clone()
    };
    let account = state.central_handle().unwrap();
    account.set_listed_revision_for_test(Uuid::parse_str(&twin.id).unwrap(), 4);
    assert!(recorded_deck(&state, &twin).is_none());
    let other_format = DeckSummary {
        format: "commander".into(),
        ..deck.clone()
    };
    assert!(recorded_deck(&state, &other_format).is_none());
    account.set_listed_revision_for_test(source.id(), 5);
    assert!(recorded_deck(&state, &deck).is_none());
    assert!(jobs.try_recv().is_err());
}

#[test]
fn a_rating_stays_readable_while_the_account_worker_is_on_the_network() {
    let (mut state, _jobs, source) = room();
    let deck = state.lobby.decks()[0].clone();
    let value = rating(PreviewSource::Recorded);
    state
        .ranked_net
        .room_ratings
        .remember(source, value, Instant::now());
    let account = state.central_handle().unwrap();
    // Every visit to the library starts a list read, which keeps the
    // library locked until Central has answered.
    let request = account.busy_library_for_test();
    assert_eq!(recorded_deck(&state, &deck), Some(value));
    assert!(selection(&state).is_some());
    assert!(Source::selected(&state, &deck.id, Format::Standard).is_ok());
    // The read still sees an edit saved while a later request is running.
    account.set_listed_revision_for_test(source.id(), 5);
    assert!(recorded_deck(&state, &deck).is_none());
    assert!(selection(&state).is_none());
    drop(request);
}

#[test]
fn account_switch_and_expiry_revoke_even_an_identical_library_row() {
    let (mut state, jobs, source) = room();
    let deck = state.lobby.decks()[0].clone();
    let value = rating(PreviewSource::Recorded);
    let now = Instant::now();
    let owner = state.central_handle().unwrap();
    state.ranked_net.room_ratings.remember(source, value, now);
    let (other, other_jobs) = central::Handle::queued_for_test();
    other.set_listed_revision_for_test(source.id(), 4);
    state.central.as_mut().unwrap().handle = Some(other);
    assert!(recorded_deck(&state, &deck).is_none());
    state.central.as_mut().unwrap().handle = Some(owner.clone());
    assert_eq!(recorded_deck(&state, &deck), Some(value));
    assert!(
        state
            .ranked_net
            .room_ratings
            .prune(Some(&owner), now + LIFETIME)
    );
    assert!(recorded_deck(&state, &deck).is_none());
    assert!(jobs.try_recv().is_err() && other_jobs.try_recv().is_err());
}

#[test]
fn browsing_is_silent_and_only_the_explicit_own_action_can_enqueue_once() {
    let (mut state, jobs, source) = room();
    let now = Instant::now();
    let desk = (
        Format::Standard,
        source.id(),
        rating(PreviewSource::Inherited),
    );
    state.ranked_net.preview = Some(desk);
    assert_eq!(room_rating_status(&state), Some(Phrase::RankedPreview));
    state.room_deck_seat = Some(1);
    request_room_rating(&mut state);
    advance(&mut state, now + DEBOUNCE);
    assert!(jobs.try_recv().is_err());
    state.room_deck_seat = Some(0);
    request_room_rating(&mut state);
    request_room_rating(&mut state);
    advance(&mut state, now);
    assert!(jobs.try_recv().is_err());
    assert_eq!(room_rating_status(&state), Some(Phrase::RankedBoardLoading));
    advance(&mut state, now + Duration::from_secs(1));
    let job = jobs.try_recv().expect("single explicit request");
    request_room_rating(&mut state);
    drop(job);
    advance(&mut state, now + Duration::from_secs(2));
    assert_eq!(
        room_rating_status(&state),
        Some(Phrase::RankedPreviewFailed)
    );
    advance(&mut state, now + LIFETIME);
    assert!(jobs.try_recv().is_err());
    assert_eq!(state.ranked_net.preview, Some(desk));
}

#[test]
fn only_recorded_results_survive_a_seat_change_and_only_for_exact_revisions() {
    let (mut state, jobs, source) = room();
    let now = Instant::now();
    let value = rating(PreviewSource::Recorded);
    let mut cache = Session::default();
    let seat = selection(&state).unwrap();
    cache.remember(source, rating(PreviewSource::New), now);
    assert!(cache.sample(&seat, now).is_none());
    cache.remember(Source::at_revision(source.id(), 3), value, now);
    assert!(cache.sample(&seat, now).is_none());
    cache.remember(source, value, now);
    assert_eq!(cache.sample(&seat, now).unwrap().value, value);
    assert!(cache.sample(&seat, now + LIFETIME).is_none());
    state.ranked_net.room_ratings = cache;
    let game = state.lobby.table().unwrap().game_id.clone();
    let mut app = App::new();
    app.insert_resource(state)
        .init_resource::<RoomRating>()
        .add_systems(Update, refresh);
    app.update();
    let shown = app.world().resource::<RoomRating>();
    assert_eq!(shown.for_seat(&game, 0, "Lantern", "standard"), Some(value));
    assert!(shown.for_seat(&game, 0, "Lantern", "commander").is_none());
    assert!(shown.for_seat(&game, 0, "Other", "standard").is_none());
    assert!(shown.for_game(&game, 1).is_none());
    assert!(shown.for_game("elsewhere", 0).is_none());
    let state = app.world().resource::<LobbyState>();
    state
        .central_handle()
        .unwrap()
        .set_listed_revision_for_test(source.id(), 5);
    app.update();
    assert!(
        app.world()
            .resource::<RoomRating>()
            .for_game(&game, 0)
            .is_none()
    );
    assert!(jobs.try_recv().is_err());
}

fn queued_reply(state: &mut LobbyState, value: DeckPreview) {
    request_room_rating(state);
    let request = state.ranked_net.room_ratings.request.as_mut().unwrap();
    let (send, receive) = mpsc::sync_channel(1);
    request.step = Step::Reading {
        receive: Mutex::new(receive),
        _lifetime: Arc::new(()),
        until: Instant::now() + TIMEOUT,
    };
    send.try_send(Some(value)).unwrap();
}

#[test]
fn pending_reply_is_dropped_on_a_new_binding_even_if_the_same_deck_is_chosen() {
    let (mut state, _jobs, source) = room();
    queued_reply(&mut state, rating(PreviewSource::Recorded));
    bind_for_test(&mut state, source.id(), 4);
    advance(&mut state, Instant::now());
    assert!(state.ranked_net.room_ratings.request.is_none());
    assert!(state.ranked_net.room_ratings.saved.is_empty());
}

#[test]
fn rejected_format_offers_manual_retry_and_estimates_never_follow_the_deck() {
    let (mut state, jobs, source) = room();
    queued_reply(
        &mut state,
        DeckPreview {
            format: Format::Commander,
            ..rating(PreviewSource::Recorded)
        },
    );
    advance(&mut state, Instant::now());
    assert_eq!(
        room_rating_status(&state),
        Some(Phrase::RankedPreviewFailed)
    );
    for kind in [
        PreviewSource::New,
        PreviewSource::Inherited,
        PreviewSource::Recorded,
    ] {
        let value = rating(kind);
        queued_reply(&mut state, value);
        advance(&mut state, Instant::now());
        assert_eq!(
            room_rating_status(&state),
            Some(Phrase::RankedPreviewRefresh)
        );
        let current = selection(&state).unwrap();
        let cache = &state.ranked_net.room_ratings;
        assert_eq!(cache.sample(&current, Instant::now()).unwrap().value, value);
        bind_for_test(&mut state, source.id(), 4);
        advance(&mut state, Instant::now());
        let expected = if kind == PreviewSource::Recorded {
            Phrase::RankedPreviewRefresh
        } else {
            Phrase::RankedPreview
        };
        assert_eq!(room_rating_status(&state), Some(expected));
    }
    assert!(jobs.try_recv().is_err());
}

#[test]
fn bounded_history_dies_with_the_account_worker() {
    let (mut state, _jobs, _) = room();
    let preview = rating(PreviewSource::Recorded);
    for _ in 0..=CAPACITY {
        state.ranked_net.room_ratings.remember(
            Source::at_revision(Uuid::now_v7(), 1),
            preview,
            Instant::now(),
        );
    }
    assert_eq!(state.ranked_net.room_ratings.saved.len(), CAPACITY);
    state.ranked_net.session(None);
    assert!(state.ranked_net.room_ratings.saved.is_empty());
}

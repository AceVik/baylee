use super::{Format, QueueState, Worker, assigned, central, frozen, preview};
use baylee_account::ranked::{DeckResult, League, Outcome, PoolEntry, PreviewSource, Rank};
use baylee_client_core::lobby::DeckSummary;
use uuid::Uuid;

fn playing() -> (Worker, QueueState) {
    let (mut handle, _jobs) = central::Handle::queued_for_test();
    let mut list = frozen();
    list.rating_pool = [PoolEntry {
        card: [5; 32],
        copies: 60,
    }]
    .into();
    let (id, revision) = list.version;
    handle.set_listed_revision_for_test(id, revision);
    let mut worker = Worker::default();
    let key = Uuid::now_v7().into_bytes();
    let queue = assigned(key);
    let QueueState::Assigned { assignment, .. } = &queue else {
        unreachable!();
    };
    handle.public_id = Some(assignment.account);
    worker.session(Some(handle));
    worker.frozen = Some((key, list.into()));
    worker.played = Some(assignment.match_id);
    let rank = Rank {
        league: League::Silver,
        division: Some(3),
        champion_place: None,
    };
    let receipt = QueueState::Finished {
        key,
        match_id: assignment.match_id,
        format: assignment.format,
        seat: assignment.seat,
        outcome: Outcome::SecondWins,
        elo: 1580,
        delta: 9,
        before: rank,
        after: rank,
        deck: DeckResult {
            before: Rank {
                league: League::Unranked,
                division: None,
                champion_place: None,
            },
            after: rank,
            elo: 1566,
            delta: 17,
            placement_games: 10,
        },
        opponent_ai: None,
    };
    worker.observe(queue);
    (worker, receipt)
}

#[test]
fn an_early_receipt_allows_the_matching_engine_frame_but_cannot_stall_exit() {
    use super::{FinalFrame, Instant, POLL, Reply, Request};
    let (worker, receipt) = playing();
    let reply = Reply::Queue(Request::Status, Ok(receipt));
    let mut wait = FinalFrame::default();
    let now = Instant::now();
    assert!(wait.pending(worker.played, &reply, now));
    assert!(!wait.pending(None, &reply, now));
    assert!(!wait.pending(Some([0; 16]), &reply, now));
    assert!(!wait.pending(worker.played, &reply, now + POLL));
    assert!(!wait.pending(
        worker.played,
        &Reply::Queue(Request::Status, Ok(QueueState::Idle)),
        now
    ));
}

#[test]
fn receipt_updates_the_played_revision_even_when_the_preview_was_still_loading() {
    let (mut worker, receipt) = playing();
    let (_, list) = worker.frozen.clone().unwrap();
    worker.preview_busy = true;
    worker.observe(receipt.clone());
    assert!(worker.frozen.is_none());
    assert!(!worker.preview_busy);
    let actual = preview::for_frozen(&worker, &list).unwrap();
    assert_eq!(actual.elo, 1566);
    assert_eq!(actual.rank.league, League::Silver);
    assert_eq!(actual.source, PreviewSource::Recorded);
    assert_eq!(actual.placement_games, 10);
    assert_eq!(actual.compared_copies, 60);
    let revision = worker.revision;
    worker.observe(receipt);
    assert_eq!(worker.revision, revision);
    assert_eq!(
        worker.preview,
        Some((Format::Standard, list.version.0, actual))
    );
    worker.session(None);
    assert!(worker.preview.is_none());
}

#[test]
fn library_keeps_the_settled_rating_after_leaving_the_ranked_desk() {
    let (mut worker, receipt) = playing();
    let deck = worker.registered().unwrap().summary.as_ref().clone();
    let rested = DeckSummary {
        id: Uuid::now_v7().to_string(),
        ..deck.clone()
    };
    let before = baylee_account::ranked::DeckPreview {
        format: Format::Standard,
        source: PreviewSource::Recorded,
        elo: 1710,
        edit_loss: 0,
        rank: Rank {
            league: League::Gold,
            division: Some(4),
            champion_place: None,
        },
        placement_games: 10,
        changed_copies: 0,
        compared_copies: 60,
    };
    let pool = std::sync::Arc::from([PoolEntry {
        card: [6; 32],
        copies: 60,
    }]);
    let (id, session) = (Uuid::parse_str(&rested.id).unwrap(), worker.session.clone());
    let handle = session.unwrap();
    handle.set_listed_revision_for_test(id, 3);
    handle.learn_deck_cards(id, 3, super::RatedCards::of(Format::Standard, &pool));
    let now = super::Instant::now();
    worker.room_ratings.remember(&pool, before, now);
    worker.observe(receipt);
    let mut state = super::LobbyState::default();
    central::restored_for_test(&mut state, Vec::new());
    state
        .central
        .as_mut()
        .unwrap()
        .handle
        .clone_from(&worker.session);
    state.ranked_net = worker;
    state
        .lobby
        .apply(baylee_client_core::lobby::LobbyEvent::Decks(vec![
            deck, rested,
        ]));
    preview::clear_preview(&mut state);
    assert!(state.ranked_net.preview.is_none());
    let recorded = super::recorded_deck(&state, &state.lobby.decks()[0]).unwrap();
    assert_eq!(recorded.elo, 1566);
    assert_eq!(recorded.rank.league, League::Silver);
    // The match said nothing about the deck that stayed on the shelf.
    let rested = super::recorded_deck(&state, &state.lobby.decks()[1]);
    assert_eq!(rested, Some(before));
}

#[test]
fn no_deck_elo_is_invented_for_a_win_rounded_to_zero() {
    let (mut worker, mut receipt) = playing();
    let QueueState::Finished { deck, .. } = &mut receipt else {
        unreachable!();
    };
    deck.delta = 0;
    worker.observe(receipt);
    assert_eq!(worker.preview.unwrap().2.elo, 1566);
}

#[test]
fn a_receipt_never_rates_a_different_revision_match_ticket_or_composition() {
    let (mut worker, receipt) = playing();
    let (id, revision) = worker.registered().unwrap().version;
    worker
        .session
        .as_ref()
        .unwrap()
        .set_listed_revision_for_test(id, revision + 1);
    worker.observe(receipt);
    assert!(worker.preview.is_none());

    let (mut worker, receipt) = playing();
    worker.session.as_mut().unwrap().public_id = Some(Uuid::now_v7().into_bytes());
    worker.observe(receipt);
    assert!(worker.preview.is_none());

    let (mut worker, receipt) = playing();
    worker.played = Some(Uuid::now_v7().into_bytes());
    worker.observe(receipt);
    assert!(worker.preview.is_none());

    let (mut worker, receipt) = playing();
    worker.frozen.as_mut().unwrap().0 = Uuid::now_v7().into_bytes();
    worker.observe(receipt);
    assert!(worker.preview.is_none());

    let (mut worker, receipt) = playing();
    let QueueState::Assigned { assignment, .. } = &mut worker.queue else {
        unreachable!();
    };
    assignment.deck = [9; 32];
    worker.observe(receipt);
    assert!(worker.preview.is_none());
}

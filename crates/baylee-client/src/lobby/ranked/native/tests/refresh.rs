//! Drive the real mailbox with a controlled clock, without starting a network thread.
use super::{sample_row, sample_season};
use crate::lobby::ranked::{
    Ui,
    native::{Worker, public},
};
use baylee_account::{
    Error,
    ranked::{Cursor, League, Response},
};
use public::{BoardJob, BoardOutcome, next_job};
use std::time::{Duration, Instant};

fn board(account: u8) -> Response {
    Response::Board {
        season: sample_season(),
        entries: vec![sample_row([account; 16], League::Gold, None)],
        next: None,
    }
}

fn deliver(worker: &mut Worker, result: Result<Response, Error>) {
    let inbox = worker.reading.get_or_insert_default();
    *inbox.lock().unwrap() = Some(result.map(|response| BoardOutcome {
        response,
        resolved: None,
    }));
}

#[test]
fn a_timer_reply_changes_the_visible_elo_without_a_tab_switch() {
    use crate::lobby::{
        Hub, LobbyState,
        tests::{headless, settle, sized},
    };
    use bevy::prelude::*;

    let mut app = headless();
    sized(&mut app, 1440.);
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        state.hub = Hub::Ranked;
        state.ranked.league = League::Gold;
        state.ranked_net.board = Some(board(1));
    }
    settle(&mut app);
    let shows = |app: &mut App, elo: &str| {
        let mut text = app.world_mut().query::<&Text>();
        text.iter(app.world()).any(|t| t.0.contains(elo))
    };
    assert!(shows(&mut app, "1500"));
    let mut updated = board(1);
    let Response::Board { entries, .. } = &mut updated else {
        unreachable!()
    };
    entries[0].standing.elo = 1559;
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        deliver(&mut state.bypass_change_detection().ranked_net, Ok(updated));
    }
    settle(&mut app);
    assert!(shows(&mut app, "1559"));
    assert!(!shows(&mut app, "1500"));
}

#[test]
fn choosing_the_highlighted_league_supersedes_a_pending_smart_lookup() {
    use crate::lobby::{
        Hub, LobbyState, Press,
        ranked::Action,
        tests::{headless, press, settle, sized},
    };
    let mut app = headless();
    sized(&mut app, 1440.);
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        state.hub = Hub::Ranked;
        state.ranked_net.board_busy = true;
        state.ranked_net.reading = Some(public::Inbox::default());
    }
    settle(&mut app);
    press(&mut app, Press::Ranked(Action::League(League::Champion)));
    let mut state = app.world_mut().resource_mut::<LobbyState>();
    let request = state.ranked.board_request();
    let worker = &mut state.ranked_net;
    deliver(worker, Ok(board(2)));
    assert_eq!(
        next_job(worker, None, Instant::now()),
        Some(BoardJob::Direct(request))
    );
    assert!(worker.board.is_none(), "late Gold rows under Champion");
}

#[test]
fn a_changed_page_boundary_invalidates_later_cursors_and_the_old_total() {
    let mut ui = Ui::default();
    let mut page = board(1);
    let cursor = Cursor {
        elo: 1500,
        account: [1; 16],
        deck: None,
    };
    let Response::Board { next, .. } = &mut page else {
        unreachable!()
    };
    *next = Some(cursor);
    ui.known_cursors = vec![(cursor, 1), (cursor, 2)];
    ui.known_total_pages = Some(3);
    ui.sync_board_cursors(Some(&page));
    assert_eq!(ui.known_total_pages, Some(3));
    let changed = Cursor {
        elo: 1512,
        ..cursor
    };
    let Response::Board { next, .. } = &mut page else {
        unreachable!()
    };
    *next = Some(changed);
    ui.sync_board_cursors(Some(&page));
    assert_eq!(ui.known_cursors, [(changed, 1)]);
    assert_eq!(ui.known_total_pages, None);
    assert!(matches!(
        ui.board_request(),
        baylee_account::ranked::Request::Board { season: None, .. }
    ));
}

#[test]
fn live_page_refreshes_quietly_from_completion_and_only_repaints_changes() {
    let mut ui = Ui {
        league: League::Gold,
        season: Some(sample_season()),
        ..Ui::default()
    };
    ui.pages.push((
        Cursor {
            account: [3; 16],
            elo: 1600,
            deck: None,
        },
        30,
    ));
    let mut worker = Worker::default();
    let now = Instant::now();
    let later = |seconds| now + Duration::from_secs(seconds);
    assert_eq!(next_job(&mut worker, Some(&ui), now), None);
    public::request(&mut worker, ui.board_request());
    let expected = Some(BoardJob::Direct(ui.board_request()));
    assert_eq!(next_job(&mut worker, Some(&ui), now), expected);
    deliver(&mut worker, Ok(board(1)));
    assert_eq!(next_job(&mut worker, Some(&ui), later(5)), None);
    let revision = worker.revision;
    assert_eq!(next_job(&mut worker, Some(&ui), later(19)), None);
    assert_eq!(next_job(&mut worker, None, later(20)), None);
    ui.browsing_seasons = true;
    assert_eq!(next_job(&mut worker, Some(&ui), later(20)), None);
    ui.browsing_seasons = false;
    ui.selected_season = Some([7; 16]);
    assert_eq!(next_job(&mut worker, Some(&ui), later(20)), None);
    ui.selected_season = None;
    assert_eq!(next_job(&mut worker, Some(&ui), later(20)), expected);
    assert!(!worker.board_busy);
    worker.reading = Some(public::Inbox::default());
    assert_eq!(next_job(&mut worker, Some(&ui), later(50)), None);
    deliver(&mut worker, Ok(board(1)));
    assert_eq!(next_job(&mut worker, Some(&ui), later(51)), None);
    assert_eq!(worker.revision, revision);
    assert_eq!(next_job(&mut worker, Some(&ui), later(66)), expected);
    deliver(&mut worker, Ok(board(2)));
    assert_eq!(next_job(&mut worker, Some(&ui), later(67)), None);
    assert_eq!(worker.revision, revision + 1);
    assert_eq!(worker.board, Some(board(2)));
}

#[test]
fn retries_after_failure_preserve_visible_rows_and_recover_an_empty_page() {
    let ui = Ui::default();
    let now = Instant::now();
    for existing in [None, Some(board(1))] {
        let mut worker = Worker {
            board: existing.clone(),
            board_busy: existing.is_none(),
            ..Worker::default()
        };
        deliver(&mut worker, Err(Error::Unavailable));
        assert_eq!(next_job(&mut worker, Some(&ui), now), None);
        assert_eq!(worker.board, existing);
        assert_eq!(worker.board_error.is_some(), existing.is_none());
        assert_eq!(worker.revision, u64::from(existing.is_none()));
        assert_eq!(
            next_job(&mut worker, Some(&ui), now + Duration::from_secs(15)),
            None
        );
        let retry = now + Duration::from_secs(30);
        assert_eq!(
            next_job(&mut worker, Some(&ui), retry),
            Some(BoardJob::Direct(ui.board_request()))
        );
        deliver(&mut worker, Ok(board(2)));
        assert_eq!(next_job(&mut worker, Some(&ui), retry), None);
        assert_eq!(worker.board, Some(board(2)));
        assert!(worker.board_error.is_none());
    }
}

#[test]
fn closing_the_page_or_selecting_a_filter_discards_a_late_timer_reply() {
    let mut ui = Ui::default();
    let now = Instant::now();
    let mut worker = Worker {
        board: Some(board(1)),
        next_board_refresh: Some(now),
        ..Worker::default()
    };
    assert!(next_job(&mut worker, Some(&ui), now).is_some());
    deliver(&mut worker, Ok(board(2)));
    assert_eq!(next_job(&mut worker, None, now), None);
    assert_eq!(worker.board, Some(board(1)));
    assert_eq!(worker.revision, 0);

    assert!(next_job(&mut worker, Some(&ui), now).is_some());
    worker.reading = Some(public::Inbox::default());
    ui.league = League::Bronze;
    public::request(&mut worker, ui.board_request());
    assert_eq!(next_job(&mut worker, Some(&ui), now), None);
    deliver(&mut worker, Ok(board(3)));
    assert_eq!(
        next_job(&mut worker, Some(&ui), now),
        Some(BoardJob::Direct(ui.board_request()))
    );
    assert!(worker.board_busy);
    assert_eq!(worker.board, Some(board(1)));
}

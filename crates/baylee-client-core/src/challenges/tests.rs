use super::*;

fn id(n: u8) -> [u8; 16] {
    let mut id = [n; 16];
    id[6] = 0x70;
    id[8] = 0x80;
    id
}

fn challenge(n: u8) -> Challenge {
    Challenge {
        id: id(n),
        description: api::Description {
            period: api::Period::containing(api::Kind::Daily, 1_794_182_401).unwrap(),
            title: Words {
                en: "A task".into(),
                de: "Eine Aufgabe".into(),
            },
            instructions: Words {
                en: "Win".into(),
                de: "Gewinne".into(),
            },
            deck: "4 Lightning Bolt".into(),
            executor: "test".into(),
            target_turn: 5,
            expected_minutes: 10,
        },
        digest: [1; 32],
        withdrawn: false,
    }
}

fn personal(n: u8) -> TaskProgress {
    TaskProgress {
        challenge: id(n),
        starts: 0,
        failures: 0,
        hint_level: 0,
        listed: false,
        first_win: None,
        completed_at: None,
        live_week: None,
        tactician: false,
        first_try: false,
        best_turn: None,
    }
}

fn selected(n: u8) -> State {
    State {
        selected: Some(id(n)),
        detail: Some(challenge(n)),
        personal: Some(personal(n)),
        ..State::default()
    }
}

fn begin(work: &Work) -> ([u8; 16], bool) {
    match work.requests.first().unwrap() {
        Request::Begin {
            request_id, listed, ..
        } => (*request_id, *listed),
        _ => panic!("expected a reservation"),
    }
}

#[test]
fn rules_are_local_and_reset_when_leaving_the_task() {
    let mut state = selected(1);
    assert!(state.act(Action::Rules, id(8)).is_none());
    assert!(state.show_rules);
    assert!(!state.busy && !state.listed);
    assert!(state.act(Action::Back, id(9)).is_none());
    assert!(!state.show_rules);
}

#[test]
fn badge_preview_never_mints_progress_or_starts_a_network_job() {
    let mut state = State {
        badges: vec![api::BadgeKind::Daily.progress(1)],
        ..State::default()
    };
    let before = state.badges.clone();
    assert!(
        state
            .act(Action::Badge(api::BadgeKind::Daily), id(1))
            .is_none()
    );
    assert_eq!(state.selected_badge, Some(api::BadgeKind::Daily));
    assert_eq!(state.badges, before);
    assert!(!state.busy);
    assert!(
        state
            .act(Action::Badge(api::BadgeKind::Daily), id(2))
            .is_none()
    );
    assert_eq!(state.selected_badge, None);
}

#[test]
fn ambiguous_start_retries_keep_the_key_even_after_visiting_another_task() {
    let mut state = selected(1);
    let first = state.act(Action::Play, id(10)).unwrap();
    assert_eq!(begin(&first), (id(10), false));
    state.receive(&first, Vec::new(), true);
    let second = state.act(Action::Play, id(11)).unwrap();
    assert_eq!(begin(&second), (id(10), false));
    state.receive(&second, Vec::new(), true);
    let visit = state.act(Action::Select(id(2)), id(12)).unwrap();
    state.receive(
        &visit,
        vec![Response::Detail {
            now: 1_794_182_402,
            challenge: challenge(2),
            standings: Vec::new(),
        }],
        false,
    );
    let other = state.act(Action::Play, id(13)).unwrap();
    assert_eq!(begin(&other).0, id(13));
    state.receive(&other, Vec::new(), true);
    let back = state.act(Action::Select(id(1)), id(14)).unwrap();
    state.receive(
        &back,
        vec![Response::Detail {
            now: 1_794_182_403,
            challenge: challenge(1),
            standings: Vec::new(),
        }],
        false,
    );
    assert_eq!(begin(&state.act(Action::Play, id(15)).unwrap()).0, id(10));
}

#[test]
fn navigation_never_starts_or_discloses_and_cancel_has_no_effect() {
    let mut state = selected(1);
    let visit = state.act(Action::Select(id(2)), id(3)).unwrap();
    assert!(!visit.play);
    assert!(visit.requests.iter().all(|request| matches!(
        request,
        Request::Detail { .. } | Request::Personal { .. } | Request::Progress
    )));
    state.receive(
        &visit,
        vec![Response::Personal {
            progress: personal(2),
        }],
        false,
    );
    assert!(state.act(Action::Hint, id(4)).is_none());
    assert_eq!(state.confirmation, Some(Confirmation::Hint(1)));
    assert!(state.hint.is_none());
    assert!(state.act(Action::Cancel, id(5)).is_none());
    assert!(state.act(Action::Confirm, id(6)).is_none());
    assert_eq!(state.personal.as_ref().unwrap().hint_level, 0);
}

#[test]
fn disclosed_hint_survives_a_later_refresh_failure() {
    let mut state = selected(1);
    state.act(Action::Hint, id(2));
    let work = state.act(Action::Confirm, id(3)).unwrap();
    assert!(matches!(work.requests[0], Request::Hint { level: 1, .. }));
    let hint = Words {
        en: "Consider combat".into(),
        de: "Denke an Kampf".into(),
    };
    state.receive(&work, vec![Response::Hint { text: hint.clone() }], true);
    assert_eq!(state.hint, Some(hint));
    assert!(state.failed);
}

#[test]
fn resume_never_reserves_again_and_abandon_needs_confirmation() {
    let mut state = selected(1);
    let first = state.act(Action::Play, id(2)).unwrap();
    let attempt = Attempt {
        id: id(3),
        challenge: id(1),
        state: api::AttemptState::Playing,
        number: 1,
        host: "https://official.example".into(),
        game: Some(id(4)),
        assisted: false,
        live: true,
        turn: None,
    };
    state.receive(
        &first,
        vec![Response::Attempt {
            attempt: attempt.clone(),
        }],
        true,
    );
    let resumed = state.act(Action::Play, id(5)).unwrap();
    assert!(resumed.requests.is_empty());
    assert_eq!(resumed.resume, Some(attempt));
    state.receive(&resumed, Vec::new(), false);
    assert!(state.act(Action::Abandon, id(6)).is_none());
    let confirmed = state.act(Action::Confirm, id(7)).unwrap();
    assert!(
        matches!(confirmed.requests.first(), Some(Request::Abandon { attempt }) if *attempt == id(3))
    );
}

#[test]
fn late_reply_cannot_overwrite_a_newer_board_and_withdrawal_disables_play() {
    let mut state = selected(1);
    let old = state.act(Action::Board(Board::Sprint), id(2)).unwrap();
    state.receive(&old, Vec::new(), false);
    let current = state.act(Action::Board(Board::BestTurns), id(3)).unwrap();
    state.receive(
        &old,
        vec![Response::Personal {
            progress: personal(2),
        }],
        true,
    );
    assert!(state.busy);
    assert!(!state.failed);
    state.receive(&current, Vec::new(), false);
    state.detail.as_mut().unwrap().withdrawn = true;
    assert!(state.act(Action::Play, id(4)).is_none());
}

#[test]
fn silent_refresh_does_not_block_loaded_navigation_or_superseding_actions() {
    let mut state = State::default();
    let initial = state.act(Action::Refresh, id(1)).unwrap();
    assert!(state.busy && state.blocking());
    assert!(state.act(Action::Back, id(2)).is_none());
    state.receive(
        &initial,
        vec![Response::Catalogue {
            now: 1_794_182_401,
            challenges: vec![challenge(1)],
            before: None,
        }],
        false,
    );
    assert!(state.loaded && !state.busy && !state.blocking());

    let visit = state.act(Action::Select(id(1)), id(3)).unwrap();
    assert!(state.blocking());
    state.receive(
        &visit,
        vec![
            Response::Detail {
                now: 1_794_182_402,
                challenge: challenge(1),
                standings: Vec::new(),
            },
            Response::Personal {
                progress: personal(1),
            },
        ],
        false,
    );

    // Background refresh of an already-loaded catalogue stays non-blocking.
    let silent = state.act(Action::Refresh, id(4)).unwrap();
    assert!(state.busy && !state.blocking());
    assert!(
        state.act(Action::Refresh, id(5)).is_none(),
        "never stack a second refresh while one is already in flight"
    );
    assert!(state.act(Action::Back, id(6)).is_none());
    assert!(state.selected.is_none());

    // A real navigation supersedes the background refresh and becomes blocking.
    let open = state.act(Action::Select(id(1)), id(7)).unwrap();
    assert!(state.busy && state.blocking());
    state.receive(&silent, Vec::new(), true);
    assert!(state.busy && state.blocking() && !state.failed);
    state.receive(&open, Vec::new(), false);
    assert!(!state.busy && !state.blocking());
}

fn standing(rank: u32) -> api::Standing {
    api::Standing {
        rank,
        name: format!("Player {rank}"),
        tag: Some(rank),
        own: false,
        failures: 0,
        turn: 5,
        milliseconds: None,
    }
}

fn answer(n: u8, standings: Vec<api::Standing>) -> Vec<Response> {
    vec![
        Response::Detail {
            now: 1_794_182_402,
            challenge: challenge(n),
            standings,
        },
        Response::Personal {
            progress: personal(n),
        },
    ]
}

/// A task's page stands at once on what the calendar already holds. Until
/// the answer it showed its masthead alone and was then drawn a second time
/// with everything else (owner, 04.12.2026: the page jumps).
#[test]
fn a_task_from_the_calendar_is_drawn_before_its_answer() {
    let mut state = State::default();
    let calendar = state.act(Action::Refresh, id(1)).unwrap();
    state.receive(
        &calendar,
        vec![Response::Catalogue {
            now: 1_794_182_401,
            challenges: vec![challenge(1), challenge(2)],
            before: None,
        }],
        false,
    );
    let visit = state.act(Action::Select(id(2)), id(3)).unwrap();
    assert_eq!(state.detail.as_ref().map(|task| task.id), Some(id(2)));
    assert!(state.awaiting_personal(), "its own progress is on its way");
    state.receive(&visit, answer(2, Vec::new()), false);
    assert!(!state.awaiting_personal());

    // A task the calendar never listed (a link from the website) has nothing
    // to stand on until Central has answered.
    assert!(state.act(Action::Back, id(4)).is_none());
    state.act(Action::Select(id(9)), id(5)).unwrap();
    assert!(state.detail.is_none());
}

/// Another board or page keeps the rows that stand, marked as the old ones,
/// until its own arrive: emptied at the press, the table went out and came
/// back at every switch. An answer that never comes leaves no other board's
/// scores under the new one's name.
#[test]
fn another_board_or_page_keeps_the_rows_as_stale_until_its_own_arrive() {
    let mut state = selected(1);
    state.standings = vec![standing(1)];
    let same = state.act(Action::Board(Board::FirstWin), id(2)).unwrap();
    assert!(!state.stale, "the board that stands is not another one");
    state.receive(&same, answer(1, vec![standing(1)]), false);

    let turns = state.act(Action::Board(Board::BestTurns), id(3)).unwrap();
    assert!(state.stale);
    assert_eq!(state.standings, vec![standing(1)]);
    state.receive(&turns, answer(1, vec![standing(1), standing(2)]), false);
    assert!(!state.stale);
    assert_eq!(state.standings.len(), 2);

    let next = state.act(Action::Page(true), id(4)).unwrap();
    assert!(state.stale);
    assert_eq!(state.standings.len(), 2);
    state.receive(&next, Vec::new(), true);
    assert!(!state.stale);
    assert!(state.standings.is_empty());
    assert!(state.failed);

    // An empty board has nothing to keep, and its skeleton says it loads.
    let empty = state.act(Action::Board(Board::Sprint), id(5)).unwrap();
    assert!(!state.stale);
    state.receive(&empty, answer(1, Vec::new()), false);
    assert!(state.act(Action::Back, id(6)).is_none());
    assert!(!state.stale);
}

/// The listing switch answers its press at once, and returns to where it
/// stood when Central never confirmed the change.
#[test]
fn the_listing_switch_answers_at_once_and_returns_when_unheard() {
    let mut state = selected(1);
    let on = state.act(Action::Visibility, id(2)).unwrap();
    assert!(matches!(
        on.requests.first(),
        Some(Request::Visibility { listed: true, .. })
    ));
    assert!(state.listed, "the switch does not wait for the answer");
    state.receive(&on, Vec::new(), true);
    assert!(!state.listed && state.failed);

    let on = state.act(Action::Visibility, id(3)).unwrap();
    state.receive(
        &on,
        vec![
            Response::Updated,
            Response::Personal {
                progress: TaskProgress {
                    listed: true,
                    ..personal(1)
                },
            },
        ],
        false,
    );
    assert!(state.listed);
    let off = state.act(Action::Visibility, id(4)).unwrap();
    assert!(matches!(
        off.requests.first(),
        Some(Request::Visibility { listed: false, .. })
    ));
    assert!(!state.listed);
    // A late answer to an older job changes nothing.
    state.receive(&on, Vec::new(), true);
    assert!(!state.listed && state.busy);
}

/// A re-read that brings what already stands shows nothing new: the edge
/// compares [`State::sight`] and leaves the page as it is drawn.
#[test]
fn a_reread_that_brings_nothing_new_leaves_the_sight_as_it_was() {
    let mut state = State::default();
    let calendar = state.act(Action::Refresh, id(1)).unwrap();
    state.receive(
        &calendar,
        vec![Response::Catalogue {
            now: 1_794_182_401,
            challenges: vec![challenge(1)],
            before: None,
        }],
        false,
    );
    let visit = state.act(Action::Select(id(1)), id(2)).unwrap();
    state.receive(&visit, answer(1, vec![standing(1)]), false);
    let before = state.sight();

    let reread = state.act(Action::Refresh, id(3)).unwrap();
    assert!(state.rereading() && !state.blocking());
    assert_eq!(state.sight(), before, "asking shows nothing");
    let mut same = answer(1, vec![standing(1)]);
    same.push(Response::Catalogue {
        now: 1_794_182_460,
        challenges: vec![challenge(1)],
        before: None,
    });
    state.receive(&reread, same, false);
    assert!(!state.rereading());
    assert_eq!(state.sight(), before, "the same scores a minute later");

    let reread = state.act(Action::Refresh, id(4)).unwrap();
    state.receive(&reread, answer(1, vec![standing(1), standing(2)]), false);
    assert_ne!(state.sight(), before, "a new row is something to draw");
}

/// How long a wait has grown is the edge's to say; every job and every
/// answer begins again.
#[test]
fn a_long_wait_is_forgotten_by_the_next_job_and_by_its_answer() {
    let mut state = selected(1);
    let first = state.act(Action::Board(Board::Sprint), id(2)).unwrap();
    state.slow = true;
    state.receive(&first, Vec::new(), false);
    assert!(!state.slow);
    state.slow = true;
    state.act(Action::Board(Board::BestTurns), id(3)).unwrap();
    assert!(!state.slow);
}

/// QA 07.12.2026: an unstarted reservation at the Daily of 04.12 held the
/// Daily of 07.12, and Play said only that the operation could not be
/// confirmed. Central's `Conflict` names nothing; the account's progress
/// does, and the page names the attempt that holds the slot and goes to it,
/// where Play resumes it and Abandon gives it up.
#[test]
fn a_refused_reservation_names_the_open_attempt_that_holds_the_slot() {
    let mut state = selected(1);
    state.catalogue = vec![challenge(1), challenge(9)];
    let play = state.act(Action::Play, id(2)).unwrap();
    state.receive(&play, Vec::new(), true);
    assert!(state.holder().is_none(), "a plain failure names nothing");
    state.begin_held();
    let elsewhere = Attempt {
        id: id(3),
        challenge: id(9),
        state: api::AttemptState::Reserved,
        number: 0,
        host: "https://official.example".into(),
        game: None,
        assisted: false,
        live: true,
        turn: None,
    };
    let refresh = state.act(Action::Refresh, id(4)).unwrap();
    assert!(
        refresh
            .requests
            .iter()
            .any(|r| matches!(r, Request::Progress)),
        "the account's progress is read again"
    );
    state.receive(
        &refresh,
        vec![Response::Progress {
            badges: Vec::new(),
            active: vec![elsewhere.clone()],
        }],
        false,
    );
    let (holder, task) = state.holder().expect("the attempt that holds the slot");
    assert_eq!(holder, &elsewhere);
    assert_eq!(task.map(|task| task.id), Some(id(9)));
    // Its page: Play resumes that attempt rather than reserving again.
    assert!(state.act(Action::Select(id(9)), id(5)).is_some());
    assert!(
        state.holder().is_none(),
        "the notice belongs to the task it was refused at"
    );
    assert_eq!(state.attempt(), Some(&elsewhere));
}

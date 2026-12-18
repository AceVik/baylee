use super::*;
use baylee_client_core::{
    assistant::{Explanation, LogMark, MarkKind, Offer, Tier, TierOffer},
    test_support::{ViewBuilder, statics},
};
use baylee_core::ids::PlayerId;
use baylee_view::{LogEntry, LogEvent, LogTail};

fn live() -> Duel {
    let view = ViewBuilder::new(2).build();
    let mut roster = statics(0);
    roster.seats[0].display_name = "Private name#1212".into();
    let mut duel = Duel {
        statics: Some(roster),
        watching: true,
        ..Duel::default()
    };
    duel.log.append(
        &LogTail {
            from: 0,
            entries: (1..=4)
                .map(|turn| LogEntry {
                    turn,
                    step: None,
                    at: 1_765_002_310_000,
                    phase: None,
                    repeat: 1,
                    event: LogEvent::TurnStarted {
                        active: PlayerId::new(0),
                    },
                })
                .collect(),
        },
        &view,
    );
    duel.view = Some(view);
    duel
}

fn offered() -> Assist {
    let mut a = Assist::default();
    a.core.offer = Some(Offer {
        provider: "Test".into(),
        tasks: vec![Task::BugReview, Task::GameLog],
        tiers: vec![TierOffer {
            tier: Tier::Low,
            within_secs: 20,
        }],
        left: 10,
        daily: 10,
    });
    a
}

fn question(duel: &Duel) -> Questions {
    let mut q = Questions {
        open: true,
        prompt: "Why?".into(),
        latest: 4,
        ..default()
    };
    q.refresh(duel, 4);
    q
}

fn reply(marks: Vec<LogMark>, more_turns: u8) -> Assist {
    let mut assist = offered();
    assist.explanation = Some(Explanation {
        explanation: "Check the turn.".into(),
        marks,
        more_turns,
        cards: vec![],
        art: vec![],
    });
    assist
}

#[test]
fn legacy_preview_uses_the_same_anonymous_lines_as_the_request() {
    let duel = live();
    let mut q = Questions {
        open: true,
        latest: 4,
        turn: Some(2),
        prompt: "Why?".into(),
        ..default()
    };
    assert!(q.needs_legacy(&duel, 4));
    q.refresh_legacy(&duel, 4);
    assert!(!q.needs_legacy(&duel, 4));
    let Ask::GameLog(ask) = q.ask(&duel).unwrap() else {
        panic!("legacy task")
    };
    assert_eq!(ask.lines, q.legacy.as_ref().unwrap().2);
    assert_eq!(ask.lines.len(), 2);
    assert!(ask.lines.iter().all(|l| !l.contains("Private name")));
    q.preview = Some(0);
    q.reset_context();
    assert!(q.preview.is_none() && q.legacy.is_none());
}

#[test]
fn citations_use_the_sent_excerpt_not_the_current_turn() {
    let duel = live();
    let mut q = question(&duel);
    q.prompt = "Why did Private name#1212 draw?".into();
    let Ask::LogExplanation(ask) = q.ask(&duel).unwrap() else {
        panic!()
    };
    assert_eq!(ask.prompt, "Why did [player] draw?");
    assert_eq!(
        ask.lines.iter().map(|l| l.turn).collect::<Vec<_>>(),
        [2, 3, 4]
    );
    assert!(
        ask.lines
            .iter()
            .all(|l| !l.phase.is_empty() && !l.text.contains("Private"))
    );
    let mut marks = LogCitations::default();
    let mark = |last| LogMark {
        first: 1,
        last,
        kind: MarkKind::Cause,
    };
    assert!(
        q.land(&mut reply(vec![mark(4)], 0), Some(&mut marks), &duel)
            .is_err()
    );
    assert!(q.evidence.is_empty());
    q.land(&mut reply(vec![mark(2)], 0), Some(&mut marks), &duel)
        .unwrap();
    q.jump(0);
    assert_eq!(q.citation, Some(CitationAction::Jump(1)));
}

#[test]
fn expanding_is_explicit_bounded_and_requires_older_events() {
    let duel = live();
    let mut q = question(&duel);
    assert!(q.land(&mut reply(vec![], 7), None, &duel).is_err());
    q.land(&mut reply(vec![], 1), None, &duel).unwrap();
    assert!(!q.requested);
    q.expand();
    assert!(q.requested);
    q.refresh(&duel, 5);
    let Ask::LogExplanation(ask) = q.ask(&duel).unwrap() else {
        panic!()
    };
    assert_eq!(
        ask.lines.iter().map(|l| l.turn).collect::<Vec<_>>(),
        [1, 2, 3, 4]
    );
    q.land(&mut reply(vec![], 1), None, &duel).unwrap();
    assert_eq!(q.more, None);
}

#[test]
fn no_names_ids_timestamps_or_future_turns() {
    let duel = live();
    let lines = context(&duel, Some(2));
    assert_eq!(lines.len(), 2);
    assert!(lines[0].starts_with("T1 "));
    assert!(lines[1].starts_with("T2 "));
    for forbidden in ["Private", "1212", "test-game", "1765002310000"] {
        assert!(!lines.join(" ").contains(forbidden));
    }
    assert_eq!(context(&duel, None).len(), 4);
}

#[test]
fn bounds_apply_to_unicode_and_to_the_whole_question() {
    let lines = window((1..=500).rev().map(|turn| (turn, "🔥\n".repeat(900))));
    assert_eq!(lines.len(), 30);
    assert!(lines[0].starts_with("T471 "));
    assert!(lines[29].starts_with("T500 "));
    assert!(
        Ask::GameLog(LogAsk {
            prompt: "Why?".into(),
            lines
        })
        .check()
        .is_ok()
    );
    assert_eq!(window((0..500).map(|i| (i, "a".into()))).len(), 100);
}

#[test]
fn a_known_token_never_reaches_the_worker_and_a_review_cannot_take_a_question() {
    let mut assist = offered();
    let mut keys = bugreport::Keyring::default();
    keys.sessions.push("synthetic-session-value".into());
    let ask = |prompt: &str| {
        Ask::GameLog(LogAsk {
            prompt: prompt.into(),
            lines: vec!["T1 · Mulligan".into()],
        })
    };
    assert!(transmit(&mut assist, ask("why synthetic-session-value?"), &keys).is_err());
    assert!(assist.core.job.is_none());
    assert!(transmit(&mut assist, ask("Why?"), &keys).is_ok());
    assert!(
        transmit(
            &mut assist,
            Ask::BugReview(LogAsk {
                prompt: "check".into(),
                lines: vec![]
            }),
            &keys
        )
        .is_err()
    );
    assert!(assist.core.running(Task::GameLog));
    assist.call_off(Task::GameLog);
    assert!(assist.core.job.is_none());
}

#[test]
fn cancelled_review_cannot_attach_to_a_later_draft() {
    let log = SeatLog {
        seat: 1,
        roster: vec![],
        lines: vec![bugreport::LogRow {
            turn: 1,
            at: 123,
            text: "You passed.".into(),
        }],
    };
    let mut review = Review {
        via: Some("Test".into()),
        ..default()
    };
    let id = review.start("First".into(), None);
    assert!(review.request.as_ref().unwrap().lines.is_empty());
    review.cancel(id);
    let next = review.start("New\nreport".into(), Some(&log));
    assert_eq!(review.result(id), Some(Err(())));
    assert_eq!(review.result(next), None);
    let request = review.request.as_ref().unwrap();
    assert_eq!(request.prompt, "New report");
    assert_eq!(request.lines, ["T1 · You passed."]);
}

#[test]
fn finishing_keeps_question_but_leaving_erases_it() {
    let mut app = App::new();
    app.insert_resource(State::new(DuelPhase::Playing))
        .insert_resource(live())
        .insert_resource(LobbyState::new())
        .init_resource::<Questions>()
        .init_resource::<Review>()
        .add_systems(Update, sync);
    app.update();
    let mut q = app.world_mut().resource_mut::<Questions>();
    q.open = true;
    q.prompt = "Why?".into();
    app.insert_resource(State::new(DuelPhase::Finished));
    app.update();
    assert!(app.world().resource::<Questions>().open);
    let unchanged = app.world().resource_ref::<Questions>().last_changed();
    app.update();
    assert_eq!(
        app.world().resource_ref::<Questions>().last_changed(),
        unchanged
    );
    app.insert_resource(State::new(DuelPhase::Closed));
    app.update();
    let q = app.world().resource::<Questions>();
    assert!(!q.open && q.prompt.is_empty());
}

//! A game's record in the gateway's store (#315), and `POST /reports`
//! passing a report on to the feedback service (#307).
//!
//! The service is a stub on a port of the test's own that keeps what it was
//! sent; the gateway, its agent and the engine are real. So what these hold
//! is the whole path: a game played over the real sockets leaves its record
//! in the database, and a report about that game from a player who sat
//! there arrives at the service with the record, a pseudonym and no name.

#![allow(clippy::missing_docs_in_private_items)]

use crate::common;

mod human;

use std::io::Read as _;
use std::sync::Arc;
use std::sync::atomic::{AtomicU8, Ordering};

use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use base64::Engine as _;
use baylee_engine::choice::{Pending, PlayerAction, timeout_answer};
use baylee_protocol::v1::{self, Envelope};
use common::central::{Desk, central_file, parts_arrive, stub_central};
use common::{Gateway, Socket, attach_agent, http, json_field, login, spawn_gateway_with};
use futures_util::SinkExt;
use parking_lot::Mutex;
use prost::Message;

/// What the stub service was sent: the `Authorization` header and the body.
pub(super) type Inbox = Arc<Mutex<Vec<(String, serde_json::Value)>>>;

/// How the stub answers: [`TAKES`], [`FAILS`] (500) or [`NO_ID`] (201
/// without a `report_id`).
pub(super) type Mood = Arc<AtomicU8>;
pub(super) const TAKES: u8 = 0;
pub(super) const FAILS: u8 = 1;
const NO_ID: u8 = 2;

/// A feedback service that takes every report, numbering them `r0`, `r1`, …
async fn stub_service() -> (String, Inbox) {
    let (url, inbox, _) = moody_service().await;
    (url, inbox)
}

/// The same, answering as its [`Mood`] says; only a report it took is kept.
pub(super) async fn moody_service() -> (String, Inbox, Mood) {
    let inbox: Inbox = Arc::default();
    let mood: Mood = Arc::default();
    let app = axum::Router::new()
        .route(
            "/intake/reports",
            axum::routing::post(
                |State((inbox, mood)): State<(Inbox, Mood)>,
                 headers: HeaderMap,
                 body: axum::body::Bytes| async move {
                    match mood.load(Ordering::SeqCst) {
                        FAILS => {
                            return (
                                StatusCode::INTERNAL_SERVER_ERROR,
                                axum::Json(serde_json::json!({})),
                            );
                        }
                        NO_ID => return (StatusCode::CREATED, axum::Json(serde_json::json!({}))),
                        _ => {}
                    }
                    let auth = headers
                        .get("authorization")
                        .and_then(|v| v.to_str().ok())
                        .unwrap_or_default()
                        .to_owned();
                    let json: serde_json::Value = serde_json::from_slice(&body).expect("json");
                    let mut inbox = inbox.lock();
                    let id = format!("r{}", inbox.len());
                    inbox.push((auth, json));
                    (
                        StatusCode::CREATED,
                        axum::Json(serde_json::json!({ "report_id": id })),
                    )
                },
            ),
        )
        .layer(axum::extract::DefaultBodyLimit::max(16 * 1024 * 1024))
        .with_state((inbox.clone(), mood.clone()));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(listener, app).await });
    (url, inbox, mood)
}

pub(super) fn with_service(label: &str, url: &str) -> Gateway {
    spawn_gateway_with(
        label,
        &[
            ("BAYLEE_FEEDBACK_URL", url.to_owned()),
            (
                "BAYLEE_FEEDBACK_TOKEN",
                "intake-secret-for-tests".to_owned(),
            ),
            ("BAYLEE_FEEDBACK_KEY", "pseudonym-key".to_owned()),
        ],
    )
}

fn deck(port: u16, token: &str) -> String {
    let body = r#"{"name":"swamps","cards":["60 Swamp"]}"#;
    let (status, body) = http(port, "POST", "/decks", Some(token), body);
    assert_eq!(status, 200, "create deck: {body}");
    json_field(&body, "deck_id").to_string()
}

/// Plays a game against the house to the end, by conceding once the table
/// is open. Returns its id.
async fn a_finished_game(port: u16, token: &str) -> String {
    let deck_id = deck(port, token);
    let create = format!("{{\"deck_id\":\"{deck_id}\",\"mode\":\"ai\"}}");
    let (status, body) = http(port, "POST", "/lobby/games", Some(token), &create);
    assert_eq!(status, 200, "create ai game: {body}");
    let game = json_field(&body, "game_id").to_string();
    let seat_token = json_field(&body, "seat_token").to_string();
    let mut ws: Socket = common::dial_seat(port, &game, &seat_token).await;
    tokio::time::timeout(common::WAIT_BUDGET, async {
        loop {
            match common::next_msg(&mut ws).await {
                Some(v1::envelope::Msg::GameStatic(_)) => {
                    common::send(
                        &mut ws,
                        &Envelope {
                            msg: Some(v1::envelope::Msg::SeatReady(v1::SeatReady {})),
                        },
                    )
                    .await;
                }
                Some(v1::envelope::Msg::Curtain(_)) => break,
                Some(_) => {}
                None => panic!("the socket closed before play was allowed"),
            }
        }
    })
    .await
    .expect("the table opened");
    let concede = Envelope {
        msg: Some(v1::envelope::Msg::PlayerAction(v1::PlayerActionMsg {
            game_id: String::new(),
            seat_token: String::new(),
            action: baylee_core::wire::encode(&PlayerAction::Concede),
        })),
    };
    ws.send(tokio_tungstenite::tungstenite::Message::Binary(
        concede.encode_to_vec().into(),
    ))
    .await
    .expect("send the concession");
    // The record is omniscient (#315): through the end of the game, until
    // the socket closes or falls quiet, not one piece of it reaches a seat.
    while let Ok(Some(msg)) =
        tokio::time::timeout(std::time::Duration::from_secs(2), common::next_msg(&mut ws)).await
    {
        assert!(
            !matches!(msg, v1::envelope::Msg::GameRecordChunk(_)),
            "a seat was sent the game's record"
        );
    }
    game
}

/// Waits until the game's record is complete in the store.
async fn stored(gw: &Gateway, game: &str) {
    for _ in 0..common::WAIT_TRIES {
        let done = gw.scalar(&format!(
            "SELECT count(*) FROM game_record WHERE game_id = '{game}' AND complete"
        ));
        if done == 1 {
            return;
        }
        tokio::time::sleep(common::WAIT_STEP).await;
    }
    panic!("the game's record was never completed");
}

fn report(port: u16, token: Option<&str>, body: &str) -> (u16, String) {
    http(port, "POST", "/reports", token, body)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[allow(clippy::too_many_lines)] // one game and what it leaves, top to bottom
async fn a_finished_game_leaves_its_record_and_a_report_about_it_carries_it() {
    let (url, inbox) = stub_service().await;
    let gw = with_service("reports-record", &url);
    let port = gw.port;
    let agent = attach_agent(&gw).await;
    let token = login(port, "rhea", "RheaReporter");
    let game = a_finished_game(port, &token).await;
    stored(&gw, &game).await;

    assert!(
        gw.scalar(&format!(
            "SELECT bytes FROM game_record WHERE game_id = '{game}'"
        )) > 0
    );
    assert_eq!(
        gw.scalar(&format!(
            "SELECT count(*) FROM game_record_seat WHERE game_id = '{game}' AND account_id IS NOT NULL"
        )),
        1,
        "the player's seat is linked, the house's is not"
    );
    assert_eq!(
        gw.scalar(&format!(
            "SELECT count(*) FROM game_record_seat WHERE game_id = '{game}'"
        )),
        2
    );

    let body = serde_json::json!({
        "kind": "bug",
        "text": "the swamp did a thing",
        "game_id": game,
        "client": { "version": "test", "os": "somewhere" },
    })
    .to_string();
    let (status, answer) = report(port, Some(&token), &body);
    assert_eq!(status, 201, "{answer}");
    assert_eq!(json_field(&answer, "report_id"), "r0");

    // A second report from the same player: the same pseudonym.
    let (status, _) = report(
        port,
        Some(&token),
        r#"{"kind":"feedback","text":"nice","game_id":null,"client":{}}"#,
    );
    assert_eq!(status, 201);

    // Someone who did not sit at the game names it: no record for them.
    let stranger = login(port, "sten", "StenStranger");
    let naming = serde_json::json!({
        "kind": "other", "text": "", "game_id": game, "client": {},
    })
    .to_string();
    assert_eq!(report(port, Some(&stranger), &naming).0, 201);

    // A record grown past what a report carries stays where it is, and the
    // report still goes.
    gw.sql(&format!(
        "UPDATE game_record SET bytes = 8388609 WHERE game_id = '{game}'"
    ));
    assert_eq!(report(port, Some(&token), &body).0, 201);

    let inbox = inbox.lock();
    assert_eq!(inbox.len(), 4);
    assert!(
        inbox[3].1["record"].is_null(),
        "a report carried a record over its bound"
    );
    assert_eq!(inbox[3].1["text"], "the swamp did a thing");
    let (auth, sent) = &inbox[0];
    assert_eq!(auth, "Bearer intake-secret-for-tests");
    // Without the record, whose base64 may spell anything; it is read
    // decoded below.
    let mut rest = sent.clone();
    rest["record"] = serde_json::Value::Null;
    let raw = rest.to_string();
    for private in ["rhea", "RheaReporter", token.as_str()] {
        assert!(!raw.contains(private), "the report carried {private:?}");
    }
    assert_eq!(sent["kind"], "bug");
    assert_eq!(sent["game_id"], game.as_str());
    assert_eq!(sent["client"]["os"], "somewhere");
    assert!(
        sent["gateway"]["version"]
            .as_str()
            .is_some_and(|v| !v.is_empty())
    );
    let reporter = sent["reporter"].as_str().expect("a pseudonym");
    assert_eq!(reporter.len(), 64);
    assert_eq!(
        inbox[1].1["reporter"], reporter,
        "one pseudonym per account"
    );
    assert_ne!(inbox[2].1["reporter"], reporter);
    assert!(inbox[1].1["record"].is_null());
    assert!(
        inbox[2].1["record"].is_null(),
        "a stranger was sent the record"
    );

    assert_eq!(sent["record"]["complete"], true);
    let gz = base64::engine::general_purpose::STANDARD
        .decode(sent["record"]["gzip_base64"].as_str().expect("the record"))
        .expect("base64");
    let mut record = String::new();
    flate2::read::MultiGzDecoder::new(&gz[..])
        .read_to_string(&mut record)
        .expect("one gzip stream");
    let lines: Vec<serde_json::Value> = record
        .lines()
        .map(|l| serde_json::from_str(l).expect("a record line"))
        .collect();
    assert_eq!(lines.first().unwrap()["kind"], "header");
    assert_eq!(lines.last().unwrap()["kind"], "end");
    assert!(
        lines
            .iter()
            .any(|l| l["kind"] == "input" && l["action"] == "Concede")
    );
    assert!(!record.contains("RheaReporter"));
    drop(inbox);
    agent.abort();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_report_is_refused_for_what_it_is() {
    let unconfigured = common::spawn_gateway("reports-off");
    let token = login(unconfigured.port, "ola", "Ola");
    let fine = r#"{"kind":"bug","text":"x","game_id":null,"client":{}}"#;
    let (status, body) = report(unconfigured.port, Some(&token), fine);
    assert_eq!(status, 503);
    assert!(body.contains("reports are not configured"), "{body}");

    let (url, inbox) = stub_service().await;
    let gw = with_service("reports-refused", &url);
    let port = gw.port;
    assert_eq!(report(port, None, fine).0, 401);
    let token = login(port, "pia", "Pia");
    for bad in [
        r#"{"kind":"rant","text":"x","game_id":null,"client":{}}"#,
        r#"{"kind":"bug","text":"x","game_id":null,"client":[]}"#,
        r#"{"kind":"bug","game_id":null,"client":{}}"#,
        &format!(
            r#"{{"kind":"bug","text":"x","game_id":"{}","client":{{}}}}"#,
            "g".repeat(129)
        ),
        "not json",
    ] {
        assert_eq!(report(port, Some(&token), bad).0, 400, "{bad}");
    }
    let long = serde_json::json!({
        "kind": "bug", "text": "é".repeat(20_001), "game_id": null, "client": {},
    })
    .to_string();
    assert_eq!(report(port, Some(&token), &long).0, 413);
    let exactly = serde_json::json!({
        "kind": "bug", "text": "é".repeat(20_000), "game_id": null, "client": {},
    })
    .to_string();
    assert_eq!(
        report(port, Some(&token), &exactly).0,
        201,
        "20000 characters fit"
    );
    let heavy = serde_json::json!({
        "kind": "crash", "text": "", "game_id": null,
        "client": { "log": "x".repeat(2 * 1024 * 1024) },
    })
    .to_string();
    assert_eq!(report(port, Some(&token), &heavy).0, 413);

    // A game id of exactly 128 characters is one; "" is none.
    let longest = format!(
        r#"{{"kind":"bug","text":"x","game_id":"{}","client":{{}}}}"#,
        "g".repeat(128)
    );
    assert_eq!(report(port, Some(&token), &longest).0, 201);
    assert_eq!(
        report(
            port,
            Some(&token),
            r#"{"kind":"bug","text":"x","game_id":"","client":{}}"#
        )
        .0,
        201
    );
    let inbox = inbox.lock();
    assert_eq!(inbox.len(), 3, "only what was taken arrived");
    assert_eq!(inbox[1].1["game_id"], "g".repeat(128));
    assert!(inbox[2].1["game_id"].is_null(), "an empty id is no id");
    drop(inbox);

    // A service that is not there takes nothing.
    let gone = with_service("reports-gone", "http://127.0.0.1:9");
    let token = login(gone.port, "ruth", "Ruth");
    assert_eq!(report(gone.port, Some(&token), fine).0, 502);
}

/// The budget (`REPORTS_PER_WINDOW`, 64 an hour): an account's 65th report
/// is refused and another account's first is not; a report the service did
/// not take, or that the gateway's database could not look up, costs
/// nothing of it, however many there are.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_budget_is_64_per_account_and_only_what_was_taken_counts() {
    let (url, inbox, mood) = moody_service().await;
    let gw = with_service("reports-budget", &url);
    let port = gw.port;
    let token = login(port, "pia", "Pia");
    let fine = r#"{"kind":"bug","text":"x","game_id":null,"client":{}}"#;

    // Seventy the service refused, seventy it answered without an id, and
    // seventy the gateway could not look the game up for.
    mood.store(FAILS, Ordering::SeqCst);
    for _ in 0..70 {
        assert_eq!(report(port, Some(&token), fine).0, 502);
    }
    mood.store(NO_ID, Ordering::SeqCst);
    for _ in 0..70 {
        assert_eq!(report(port, Some(&token), fine).0, 502);
    }
    mood.store(TAKES, Ordering::SeqCst);
    // A column, not the table: the harness's search_path ends in `public`,
    // so renaming the table away would let the lookup resolve a
    // `public.game_record` the dev database happens to have, and the
    // forced failure would depend on what public holds. The table still
    // resolves here; the column `for_seated` selects does not.
    gw.sql("ALTER TABLE game_record RENAME COLUMN complete TO complete_away");
    let about_a_game = r#"{"kind":"bug","text":"x","game_id":"g1","client":{}}"#;
    for _ in 0..70 {
        assert_eq!(report(port, Some(&token), about_a_game).0, 503);
    }
    gw.sql("ALTER TABLE game_record RENAME COLUMN complete_away TO complete");
    assert!(inbox.lock().is_empty());

    for i in 0..64 {
        assert_eq!(report(port, Some(&token), fine).0, 201, "report {i}");
    }
    assert_eq!(report(port, Some(&token), fine).0, 429, "the 65th");
    assert_eq!(
        report(port, Some(&token), about_a_game).0,
        429,
        "whatever it is about"
    );
    let other = login(port, "quin", "Quin");
    assert_eq!(
        report(port, Some(&other), fine).0,
        201,
        "another account is not held"
    );
    assert_eq!(inbox.lock().len(), 65);
}

/// An operator may give each account another budget an hour
/// (`BAYLEE_REPORTS_PER_HOUR`, a private gateway whose seats file many
/// reports): the 65th report then goes through, and the one past the
/// budget set is refused; the same for every account, whatever a report
/// says of itself (`client.source`).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_operator_s_budget_an_hour_replaces_the_64() {
    let (url, inbox, _mood) = moody_service().await;
    let gw = spawn_gateway_with(
        "reports-budget-set",
        &[
            ("BAYLEE_FEEDBACK_URL", url),
            (
                "BAYLEE_FEEDBACK_TOKEN",
                "intake-secret-for-tests".to_owned(),
            ),
            ("BAYLEE_FEEDBACK_KEY", "pseudonym-key".to_owned()),
            ("BAYLEE_REPORTS_PER_HOUR", "66".to_owned()),
        ],
    );
    let port = gw.port;
    let token = login(port, "rhea", "Rhea");
    let seat = r#"{"kind":"bug","text":"x","game_id":null,"client":{"source":"llm-seat"}}"#;
    let person = r#"{"kind":"bug","text":"x","game_id":null,"client":{}}"#;
    for i in 0..33 {
        assert_eq!(report(port, Some(&token), seat).0, 201, "report {i}");
        assert_eq!(report(port, Some(&token), person).0, 201, "report {i}");
    }
    assert_eq!(inbox.lock().len(), 66, "the 65th and the 66th went too");
    for body in [seat, person] {
        assert_eq!(report(port, Some(&token), body).0, 429, "the 67th");
    }
    let other = login(port, "sami", "Sami");
    assert_eq!(report(port, Some(&other), seat).0, 201, "per account");
}

/// A budget that is no budget stops the start, before the database, and
/// says which variable.
#[test]
fn a_budget_that_is_not_a_whole_number_stops_the_start() {
    for bad in ["0", "-3", "lots", "64.5"] {
        let out = std::process::Command::new(env!("CARGO_BIN_EXE_baylee-gateway"))
            .env_clear()
            .env("BAYLEE_COMPANIONS", "off")
            .env("PATH", std::env::var("PATH").unwrap_or_default())
            .env("DATABASE_URL", "postgres://nobody@127.0.0.1:1/nothing")
            .env("BAYLEE_REPORTS_PER_HOUR", bad)
            .output()
            .expect("the gateway runs");
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(!out.status.success(), "{bad} started");
        assert!(
            stderr.contains("reports configuration rejected: BAYLEE_REPORTS_PER_HOUR"),
            "{bad}: {stderr}"
        );
    }
}

/// The same path into the real service rather than the stub: what the
/// gateway sends is what the service takes (`docs/feedback.md`), and the
/// record it hands on is the one it stored.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_report_reaches_the_real_service_with_its_record() {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let gw = with_service("reports-service", &url);
    // The service keeps tables of its own and may share a schema with a
    // gateway without either's migrator seeing the other's.
    let db = baylee_feedback::connect(&gw.database_url(), 2)
        .await
        .expect("the service migrates");
    let config = baylee_feedback::Config::new(
        "test-gw=intake-secret-for-tests",
        Some("a-read-token-for-tests"),
        None,
    )
    .expect("config");
    let app = baylee_feedback::app(Arc::new(baylee_feedback::AppState { db, config }));
    tokio::spawn(async move { axum::serve(listener, app).await });

    let port = gw.port;
    let agent = attach_agent(&gw).await;
    let token = login(port, "tove", "Tove");
    let game = a_finished_game(port, &token).await;
    stored(&gw, &game).await;
    let body = serde_json::json!({
        "kind": "crash", "text": "it fell over", "game_id": game,
        "client": { "panic": "index out of bounds" },
    })
    .to_string();
    let (status, answer) = report(port, Some(&token), &body);
    assert_eq!(status, 201, "{answer}");
    let id = json_field(&answer, "report_id").to_string();

    assert_eq!(
        gw.scalar(&format!(
            "SELECT count(*) FROM feedback_report WHERE id = '{id}' AND gateway = 'test-gw' \
             AND kind = 'crash' AND record_complete AND client->>'panic' = 'index out of bounds'"
        )),
        1
    );
    assert_eq!(
        gw.scalar(&format!(
            "SELECT count(*) FROM feedback_report f, game_record g \
             WHERE f.id = '{id}' AND g.game_id = '{game}' AND octet_length(f.record) = g.bytes"
        )),
        1,
        "the service holds the record the gateway stored"
    );
    agent.abort();
}

/// How long the gateway waits for an engine's record before a report goes
/// without it (`report::FLUSH_WAIT`, which a test cannot import from the
/// gateway's binary).
const FLUSH_WAIT: std::time::Duration = std::time::Duration::from_secs(3);

/// A game against the house that goes on: the table is open and the seat
/// has fallen quiet on its first question, which is returned unanswered.
async fn a_game_that_goes_on(port: u16, token: &str) -> (String, Socket, Pending) {
    let deck_id = deck(port, token);
    let create = format!("{{\"deck_id\":\"{deck_id}\",\"mode\":\"ai\"}}");
    let (status, body) = http(port, "POST", "/lobby/games", Some(token), &create);
    assert_eq!(status, 200, "create ai game: {body}");
    let game = json_field(&body, "game_id").to_string();
    let seat_token = json_field(&body, "seat_token").to_string();
    let mut ws: Socket = common::dial_seat(port, &game, &seat_token).await;
    let mut asked = None;
    tokio::time::timeout(common::WAIT_BUDGET, async {
        loop {
            match common::next_msg(&mut ws).await {
                Some(v1::envelope::Msg::GameStatic(_)) => {
                    common::send(
                        &mut ws,
                        &Envelope {
                            msg: Some(v1::envelope::Msg::SeatReady(v1::SeatReady {})),
                        },
                    )
                    .await;
                }
                Some(v1::envelope::Msg::Curtain(_)) => break,
                Some(v1::envelope::Msg::ChoiceRequest(c)) => {
                    asked = baylee_core::wire::decode(&c.pending).ok();
                }
                Some(_) => {}
                None => panic!("the socket closed before play was allowed"),
            }
        }
    })
    .await
    .expect("the table opened");
    let asked = quiet(&mut ws).await.or(asked).expect("the seat is asked");
    (game, ws, asked)
}

/// Reads a seat until it falls quiet: the last question it was asked. No
/// piece of the record, and nothing about asking for one, reaches a seat.
async fn quiet(ws: &mut Socket) -> Option<Pending> {
    let mut asked = None;
    while let Ok(Some(msg)) =
        tokio::time::timeout(std::time::Duration::from_millis(700), common::next_msg(ws)).await
    {
        match msg {
            v1::envelope::Msg::GameRecordChunk(_)
            | v1::envelope::Msg::FlushRecord(_)
            | v1::envelope::Msg::RecordFlushed(_) => {
                panic!("a seat was sent something of the game's record: {msg:?}")
            }
            v1::envelope::Msg::ChoiceRequest(c) => {
                asked = baylee_core::wire::decode(&c.pending).ok();
            }
            _ => {}
        }
    }
    asked
}

/// The record a report arrived at the service with, unpacked.
fn record_sent(sent: &serde_json::Value) -> Vec<u8> {
    let gz = base64::engine::general_purpose::STANDARD
        .decode(sent["record"]["gzip_base64"].as_str().expect("a record"))
        .expect("base64");
    let mut record = Vec::new();
    flate2::read::MultiGzDecoder::new(&gz[..])
        .read_to_end(&mut record)
        .expect("one gzip stream");
    record
}

/// The hash a record replays to.
fn replays_to(record: &[u8]) -> u64 {
    let replayed = baylee_gamehost::record::replay_exact_with_detection::<
        baylee_engine::engine::NoLoopDetection,
    >(record)
    .expect("the record replays");
    assert!(!replayed.ended, "the game goes on");
    replayed.engine.snapshot_hash()
}

/// A seat's answer, as its socket sends it.
async fn say(ws: &mut Socket, action: &PlayerAction) {
    common::send(
        ws,
        &Envelope {
            msg: Some(v1::envelope::Msg::PlayerAction(v1::PlayerActionMsg {
                game_id: String::new(),
                seat_token: String::new(),
                action: baylee_core::wire::encode(action),
            })),
        },
    )
    .await;
}

/// A report naming a game that goes on, from a player who sits at it, asks
/// that game's engine for its record once and carries it to the moment of
/// the report (#323). Nobody else's report asks: not a stranger's naming
/// the game, not one naming no game or another, and not one about a game
/// that ended, whose record is whole already.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_report_at_a_game_that_goes_on_asks_its_engine_for_the_moment() {
    let (url, inbox) = stub_service().await;
    let gw = with_service("reports-flush", &url);
    let port = gw.port;
    let (agent, probe) = common::attach_agent_probed(&gw).await;
    let token = login(port, "rhea", "RheaReporter");
    let (game, mut ws, _) = a_game_that_goes_on(port, &token).await;
    let now = probe.hash.borrow().expect("the game is built");
    let naming = serde_json::json!({
        "kind": "bug", "text": "now", "game_id": game, "client": {},
    })
    .to_string();

    let stranger = login(port, "sten", "StenStranger");
    assert_eq!(report(port, Some(&stranger), &naming).0, 201);
    let none = r#"{"kind":"bug","text":"x","game_id":null,"client":{}}"#;
    assert_eq!(report(port, Some(&token), none).0, 201);
    let other = r#"{"kind":"bug","text":"x","game_id":"no-such-game","client":{}}"#;
    assert_eq!(report(port, Some(&token), other).0, 201);
    assert_eq!(probe.flushes(), 0, "none of those asks the engine");

    let started = std::time::Instant::now();
    assert_eq!(report(port, Some(&token), &naming).0, 201);
    assert!(
        started.elapsed() < FLUSH_WAIT,
        "an answered ask ends the wait: {:?}",
        started.elapsed()
    );
    assert_eq!(probe.flushes(), 1, "the reporter's own game is asked once");
    {
        let inbox = inbox.lock();
        assert!(
            inbox[0].1["record"].is_null(),
            "a stranger was sent the record"
        );
        let sent = &inbox[3].1;
        assert_eq!(sent["record"]["complete"], false, "the game goes on");
        assert_eq!(
            replays_to(&record_sent(sent)),
            now,
            "the record reaches the moment of the report"
        );
    }
    assert!(
        quiet(&mut ws).await.is_none(),
        "the seat was asked nothing new"
    );

    // The game ends; a report about it asks nothing and carries it whole.
    say(&mut ws, &PlayerAction::Concede).await;
    quiet(&mut ws).await;
    stored(&gw, &game).await;
    assert_eq!(report(port, Some(&token), &naming).0, 201);
    assert_eq!(probe.flushes(), 1, "a game that ended is not asked");
    assert_eq!(inbox.lock()[4].1["record"]["complete"], true);
    agent.abort();
}

/// An engine that does not answer (busy, stuck, or from before the ask)
/// costs a report [`FLUSH_WAIT`] and never the report: it goes with the
/// record as stored, which is where the last answered ask left it. The
/// next ask the engine answers carries the game on to its own moment.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_report_whose_engine_does_not_answer_carries_what_was_stored() {
    let (url, inbox) = stub_service().await;
    let gw = with_service("reports-mute", &url);
    let port = gw.port;
    let (agent, probe) = common::attach_agent_probed(&gw).await;
    let token = login(port, "rhea", "RheaReporter");
    let (game, mut ws, asked) = a_game_that_goes_on(port, &token).await;
    let naming = serde_json::json!({
        "kind": "bug", "text": "now", "game_id": game, "client": {},
    })
    .to_string();

    let first = probe.hash.borrow().expect("the game is built");
    assert_eq!(report(port, Some(&token), &naming).0, 201);

    // The game moves on.
    say(&mut ws, &timeout_answer(&asked).expect("a plain answer")).await;
    quiet(&mut ws).await;
    let later = probe.hash.borrow().expect("the game is built");
    assert_ne!(later, first, "the game moved");

    probe.set_mute(true);
    let started = std::time::Instant::now();
    assert_eq!(
        report(port, Some(&token), &naming).0,
        201,
        "a report is never refused for its engine"
    );
    let waited = started.elapsed();
    assert_eq!(probe.flushes(), 2, "the engine was asked");
    assert!(
        waited >= FLUSH_WAIT && waited < FLUSH_WAIT * 3,
        "waited {waited:?} for an engine that never answers"
    );

    probe.set_mute(false);
    assert_eq!(report(port, Some(&token), &naming).0, 201);
    assert_eq!(probe.flushes(), 3);
    let hashes: Vec<u64> = inbox
        .lock()
        .iter()
        .map(|(_, sent)| {
            assert_eq!(sent["record"]["complete"], false);
            replays_to(&record_sent(sent))
        })
        .collect();
    assert_eq!(
        hashes,
        [first, first, later],
        "the unanswered report carries what was stored; the next goes on"
    );
    assert!(
        quiet(&mut ws).await.is_none(),
        "the seat was asked nothing new"
    );
    agent.abort();
}

/// A report body about a local game, carrying `gzip` as its record.
fn local_report(gzip: &[u8]) -> String {
    serde_json::json!({
        "kind": "bug",
        "text": "in my game against the house",
        "game_id": null,
        "client": {},
        "local_record": {
            "complete": true,
            "gzip_base64": base64::engine::general_purpose::STANDARD.encode(gzip),
        },
    })
    .to_string()
}

/// The record of a real game, as the gateway's store passed it on: what a
/// client's local game writes too (`baylee_gamehost::record`).
async fn a_real_record(port: u16, token: &str, gw: &Gateway, inbox: &Inbox) -> Vec<u8> {
    let game = a_finished_game(port, token).await;
    stored(gw, &game).await;
    let body = serde_json::json!({
        "kind": "bug", "text": "x", "game_id": game, "client": {},
    })
    .to_string();
    assert_eq!(report(port, Some(token), &body).0, 201);
    let sent = inbox.lock().last().expect("a report").1.clone();
    base64::engine::general_purpose::STANDARD
        .decode(sent["record"]["gzip_base64"].as_str().expect("a record"))
        .expect("base64")
}

/// The most a local record may weigh, compressed (`report::MAX_LOCAL_RECORD_BYTES`,
/// which a test cannot import from the gateway's binary).
const MAX_LOCAL_RECORD: usize = 4 * 1024 * 1024;

/// A local game's record rides with its report, marked as the client's and
/// never under a game of the gateway's; held to its size, signed-in players
/// only.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_local_games_record_rides_marked_as_the_clients() {
    let (url, inbox) = stub_service().await;
    let gw = with_service("reports-local", &url);
    let port = gw.port;
    let agent = attach_agent(&gw).await;
    let token = login(port, "lou", "LouLocal");
    let real = a_real_record(port, &token, &gw, &inbox).await;
    assert_eq!(inbox.lock()[0].1["record_origin"], "gateway");

    assert_eq!(report(port, None, &local_report(&real)).0, 401);
    let (status, answer) = report(port, Some(&token), &local_report(&real));
    assert_eq!(status, 201, "{answer}");
    {
        let inbox = inbox.lock();
        let sent = &inbox.last().unwrap().1;
        assert_eq!(sent["record_origin"], "client");
        assert_eq!(sent["game_id"], serde_json::Value::Null);
        let mut unpacked = Vec::new();
        flate2::read::MultiGzDecoder::new(&real[..])
            .read_to_end(&mut unpacked)
            .unwrap();
        assert_eq!(record_sent(sent), unpacked);
    }
    let taken = inbox.lock().len();

    // Under a game id: refused, whoever's game it names.
    let mut both: serde_json::Value = serde_json::from_str(&local_report(&real)).unwrap();
    both["game_id"] = serde_json::json!("some-game");
    assert_eq!(report(port, Some(&token), &both.to_string()).0, 400);
    // Not base64, not gzip.
    let mut garbled: serde_json::Value = serde_json::from_str(&local_report(&real)).unwrap();
    garbled["local_record"]["gzip_base64"] = serde_json::json!("%%%");
    assert_eq!(report(port, Some(&token), &garbled.to_string()).0, 400);
    assert_eq!(
        report(port, Some(&token), &local_report(b"plain text")).0,
        400
    );
    // The bound from both sides: gzip's magic and then anything, at the
    // most the gateway takes and one byte more.
    let mut edge = vec![0x1f, 0x8b];
    edge.resize(MAX_LOCAL_RECORD, 7);
    assert_eq!(report(port, Some(&token), &local_report(&edge)).0, 201);
    edge.push(7);
    assert_eq!(report(port, Some(&token), &local_report(&edge)).0, 413);
    assert_eq!(
        inbox.lock().len(),
        taken + 1,
        "only the one at the edge went on"
    );
    agent.abort();
}

/// Through the real service: a local game's record is checked for its shape
/// and kept marked as the client's; one that only looks like gzip is not
/// kept, and the report is not taken.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_real_service_keeps_a_local_record_as_the_clients() {
    let (stub_url, inbox) = stub_service().await;
    let source = with_service("reports-local-source", &stub_url);
    let source_agent = attach_agent(&source).await;
    let source_token = login(source.port, "sol", "SolSource");
    let real = a_real_record(source.port, &source_token, &source, &inbox).await;
    source_agent.abort();

    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let gw = with_service("reports-local-service", &url);
    let db = baylee_feedback::connect(&gw.database_url(), 2)
        .await
        .expect("the service migrates");
    let config = baylee_feedback::Config::new("test-gw=intake-secret-for-tests", None, None)
        .expect("config");
    let app = baylee_feedback::app(Arc::new(baylee_feedback::AppState { db, config }));
    tokio::spawn(async move { axum::serve(listener, app).await });
    let token = login(gw.port, "lia", "LiaLocal");
    let (status, answer) = report(gw.port, Some(&token), &local_report(&real));
    assert_eq!(status, 201, "{answer}");
    let id = json_field(&answer, "report_id").to_string();
    assert_eq!(
        gw.scalar(&format!(
            "SELECT count(*) FROM feedback_report WHERE id = '{id}' AND channel = 'gateway' \
             AND record_origin = 'client' AND game_id IS NULL AND octet_length(record) = {}",
            real.len()
        )),
        1
    );
    let mut fake = vec![0x1f, 0x8b];
    fake.extend_from_slice(b"not a stream");
    assert_eq!(report(gw.port, Some(&token), &local_report(&fake)).0, 502);
    assert_eq!(gw.scalar("SELECT count(*) FROM feedback_report"), 1);
}

// ------------------------------------------------- reports filed with Central

/// `BAYLEE_REPORTS_TO=central`: a report goes to Central, not the service.
/// Its metadata is within Central's bounds (a stray carriage return and a
/// direction override left out, the build and the crash read from the
/// client's details), its record and the client's details follow as the
/// announced gzip, a stranger who names the game gets no record, and
/// nothing names the player.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_report_goes_to_central_where_the_operator_says_so() {
    let bridge = baylee_account::Token::generate().expect("a token");
    let (url, filed) = stub_central(bridge.bearer().to_string()).await;
    let file = central_file(&url, &bridge);
    let gw = spawn_gateway_with(
        "reports-central",
        &[
            ("BAYLEE_REPORTS_TO", "central".to_owned()),
            ("BAYLEE_FEEDBACK_KEY", "pseudonym-key".to_owned()),
            (
                "BAYLEE_CENTRAL_CONFIG_FILE",
                file.0.to_string_lossy().into_owned(),
            ),
        ],
    );
    let port = gw.port;
    let agent = attach_agent(&gw).await;
    let token = login(port, "cora", "CoraCentral");
    let game = a_finished_game(port, &token).await;
    stored(&gw, &game).await;

    let client = serde_json::json!({
        "build": {"version": "0.1.1-beta.9b", "commit": "3f9a1c7e21"},
        "crash": {"message": "boom", "location": "crates/a/src/b.rs:1:2"},
        "os": "somewhere",
    });
    let body = serde_json::json!({
        "kind": "crash",
        "text": "It broke\r\n\u{202E}here",
        "game_id": game,
        "client": client,
    })
    .to_string();
    let (status, answer) = report(port, Some(&token), &body);
    assert_eq!(status, 201, "{answer}");
    assert_eq!(json_field(&answer, "report_id"), format!("{:032x}", 1));

    let stranger = login(port, "stig", "StigStranger");
    let naming =
        serde_json::json!({"kind": "bug", "text": "me too", "game_id": game, "client": {}})
            .to_string();
    assert_eq!(report(port, Some(&stranger), &naming).0, 201);

    // the first report's two parts follow its answer; the second has none
    parts_arrive(&filed, 2, 10).await;
    let desk = filed.lock();
    assert_eq!(desk.reports.len(), 2);
    sent_within_bounds(
        &desk.reports[0],
        &game,
        &["cora", "CoraCentral", token.as_str()],
    );
    assert!(
        desk.reports[1]["record"].is_null(),
        "a stranger was sent the record"
    );
    assert!(
        desk.reports[1]["client"].is_null(),
        "an empty client sends no part"
    );
    parts_as_announced(&desk, &client, &gw, &game);
    drop(desk);
    drop(file);
    agent.abort();
}

/// The first report's metadata as Central was sent it: within its bounds,
/// read from the client's details, and naming nobody.
fn sent_within_bounds(sent: &serde_json::Value, game: &str, private: &[&str]) {
    for word in private {
        assert!(
            !sent.to_string().contains(word),
            "the report carried {word:?}"
        );
    }
    assert_eq!(sent["channel"], "gateway");
    assert_eq!(sent["kind"], "crash");
    assert_eq!(sent["text"], "It broke\nhere");
    assert_eq!(sent["game_id"], game);
    assert_eq!(
        sent["build"],
        serde_json::json!({"version": "0.1.1-beta.9b", "commit": "3f9a1c7e21"})
    );
    assert_eq!(
        sent["crash"],
        serde_json::json!({"message": "boom", "location": "crates/a/src/b.rs:1:2"})
    );
    assert_eq!(sent["reporter"].as_str().map(str::len), Some(64));
    assert!(
        sent["gateway"]["version"]
            .as_str()
            .is_some_and(|v| !v.is_empty())
    );
    assert_eq!(sent["record"]["origin"], "gateway");
    assert_eq!(sent["record"]["complete"], true);
}

/// Both parts of the first report arrived as announced: the client's details
/// as the gzip of their JSON, and the game's record as the gateway kept it.
fn parts_as_announced(desk: &Desk, client: &serde_json::Value, gw: &Gateway, game: &str) {
    let first = format!("{:032x}", 1);
    let part = |name: &str| {
        desk.parts
            .iter()
            .find(|(id, p, _)| *id == first && p == name)
            .map_or_else(|| panic!("no {name} part"), |(_, _, gzip)| gzip.clone())
    };
    let mut json = String::new();
    flate2::read::GzDecoder::new(&part("client")[..])
        .read_to_string(&mut json)
        .expect("gzip");
    assert_eq!(
        &serde_json::from_str::<serde_json::Value>(&json).unwrap(),
        client
    );
    let record = part("record");
    assert_eq!(
        i64::try_from(record.len()).unwrap(),
        gw.scalar(&format!(
            "SELECT bytes FROM game_record WHERE game_id = '{game}'"
        ))
    );
    let mut lines = String::new();
    flate2::read::MultiGzDecoder::new(&record[..])
        .read_to_string(&mut lines)
        .expect("one gzip stream");
    assert!(
        lines
            .lines()
            .next()
            .is_some_and(|l| l.contains("\"header\""))
    );
}

/// Switched to Central without a link to it, a report is not configured.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn without_a_link_to_central_reports_are_not_configured() {
    let gw = spawn_gateway_with(
        "reports-central-off",
        &[
            ("BAYLEE_REPORTS_TO", "central".to_owned()),
            ("BAYLEE_FEEDBACK_KEY", "pseudonym-key".to_owned()),
        ],
    );
    let token = login(gw.port, "nils", "NilsNowhere");
    let fine = r#"{"kind":"bug","text":"x","game_id":null,"client":{}}"#;
    let (status, body) = report(gw.port, Some(&token), fine);
    assert_eq!(status, 503, "{body}");
}

/// A direct report (`POST /client/reports`) on the official gateway: no
/// session, the device's pseudonym, filed with Central marked `direct`
/// under the bridge, its record read as a game record first; ten an hour
/// from one address, one refused for what it says counted too; nothing
/// where the gateway does not send its reports to Central.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_client_signed_in_nowhere_reports_through_the_official_gateway() {
    let bridge = baylee_account::Token::generate().expect("a token");
    let (url, filed) = stub_central(bridge.bearer().to_string()).await;
    let file = central_file(&url, &bridge);
    let config = file.0.to_string_lossy().into_owned();
    let gw = spawn_gateway_with(
        "reports-direct",
        &[
            ("BAYLEE_REPORTS_TO", "central".to_owned()),
            ("BAYLEE_FEEDBACK_KEY", "pseudonym-key".to_owned()),
            (
                "BAYLEE_DIRECT_REPORT_KEY",
                "a direct key of 16+ chars".to_owned(),
            ),
            ("BAYLEE_CENTRAL_CONFIG_FILE", config.clone()),
        ],
    );
    let device = "0123456789abcdef0123456789abcdef";
    let local = gzip_of(HEADER_LINE.as_bytes());
    let body = serde_json::json!({
        "kind": "crash", "text": "", "device": device,
        "build": {"version": "0.1.1-beta.9b", "commit": "3f9a1c7e21"},
        "client": {"crash": {"message": "boom", "location": "a.rs:1"}},
        "record": {"complete": true, "gzip_base64": base64::engine::general_purpose::STANDARD.encode(&local)},
    })
    .to_string();
    let (status, answer) = http(gw.port, "POST", "/client/reports", None, &body);
    assert_eq!(status, 201, "{answer}");
    parts_arrive(&filed, 2, 10).await;
    {
        let desk = filed.lock();
        let sent = &desk.reports[0];
        assert_eq!(sent["channel"], "direct");
        assert!(sent["game_id"].is_null());
        assert_eq!(
            sent["text"], "boom",
            "a crash without words reads its message"
        );
        assert_eq!(
            sent["build"],
            serde_json::json!({"version": "0.1.1-beta.9b", "commit": "3f9a1c7e21"})
        );
        assert_eq!(sent["record"]["origin"], "client");
        let reporter = sent["reporter"].as_str().unwrap();
        assert!(reporter.len() == 64 && !sent.to_string().contains(device));
        assert!(
            desk.parts
                .iter()
                .any(|(_, p, gzip)| p == "record" && *gzip == local)
        );
    }
    // a record that is not a game record, or unpacks past 32 MiB, is
    // refused before Central, which never unpacks one
    let with_record = |gzip: &[u8]| {
        serde_json::json!({
            "kind": "bug", "text": "x", "device": device, "build": {"version": "1"}, "client": {},
            "record": {"complete": false, "gzip_base64": base64::engine::general_purpose::STANDARD.encode(gzip)},
        })
        .to_string()
    };
    let not_a_record = with_record(&gzip_of(b"{\"kind\":\"header\"}\n"));
    let (status, answer) = http(gw.port, "POST", "/client/reports", None, &not_a_record);
    assert_eq!(status, 400, "{answer}");
    let mut bomb = HEADER_LINE.to_owned();
    bomb.push_str(&" ".repeat(33 * 1024 * 1024));
    let bomb = gzip_of(bomb.as_bytes());
    assert!(bomb.len() < 1024 * 1024);
    let (status, answer) = http(
        gw.port,
        "POST",
        "/client/reports",
        None,
        &with_record(&bomb),
    );
    assert_eq!(status, 413, "{answer}");
    assert_eq!(filed.lock().reports.len(), 1, "neither reached Central");

    // ten from one address in an hour, the refused ones counted too: the
    // first report and the two refusals, then seven more
    let fine = serde_json::json!({
        "kind": "bug", "text": "x", "device": device, "build": {"version": "1"}, "client": {},
    })
    .to_string();
    let statuses: Vec<u16> = (0..8)
        .map(|_| http(gw.port, "POST", "/client/reports", None, &fine).0)
        .collect();
    assert_eq!(statuses[..7], [201; 7]);
    assert_eq!(statuses.last(), Some(&429));
    drop(gw);

    // a gateway that keeps its reports at the service takes none straight
    let off = spawn_gateway_with(
        "reports-direct-off",
        &[
            (
                "BAYLEE_DIRECT_REPORT_KEY",
                "a direct key of 16+ chars".to_owned(),
            ),
            ("BAYLEE_CENTRAL_CONFIG_FILE", config),
        ],
    );
    assert_eq!(
        http(off.port, "POST", "/client/reports", None, &fine).0,
        503
    );
    drop(file);
}

/// A game record's header, as the shape check wants one first.
const HEADER_LINE: &str = "{\"kind\":\"header\",\"record\":1,\"build\":\"0.1.1\"}\n";

/// A game record of a header and `lines` inputs whose hashes are noise, so
/// its gzip stays about as large as its text is long over two.
fn noisy_record(lines: usize) -> Vec<u8> {
    use std::fmt::Write as _;
    let mut text = String::from(HEADER_LINE);
    let mut x: u64 = 0x9e37_79b9_7f4a_7c15;
    for n in 0..lines {
        let _ = write!(text, "{{\"kind\":\"input\",\"n\":{n},\"hash\":\"");
        for _ in 0..4 {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            let _ = write!(text, "{x:016x}");
        }
        text.push_str("\"}\n");
    }
    gzip_of(text.as_bytes())
}

/// Central's refusals of a signed-in player's report cost the player
/// nothing of the hour's 64: past its budget (`429`) the player hears `503`,
/// refused (`401`) `502`, and a local record that is no game record is
/// refused before Central; after 65 such tries the next report is filed.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn what_central_refuses_costs_the_player_nothing() {
    let bridge = baylee_account::Token::generate().expect("a token");
    let (url, filed) = stub_central(bridge.bearer().to_string()).await;
    let file = central_file(&url, &bridge);
    let gw = spawn_gateway_with(
        "reports-central-refusals",
        &[
            ("BAYLEE_REPORTS_TO", "central".to_owned()),
            ("BAYLEE_FEEDBACK_KEY", "pseudonym-key".to_owned()),
            (
                "BAYLEE_CENTRAL_CONFIG_FILE",
                file.0.to_string_lossy().into_owned(),
            ),
        ],
    );
    let token = login(gw.port, "rhea", "RheaRefused");
    let fine = r#"{"kind":"bug","text":"x","game_id":null,"client":{}}"#;
    filed.lock().refuse = Some(StatusCode::TOO_MANY_REQUESTS);
    let (status, body) = report(gw.port, Some(&token), fine);
    assert_eq!(status, 503, "{body}");
    filed.lock().refuse = Some(StatusCode::UNAUTHORIZED);
    for _ in 0..PER_ACCOUNT - 1 {
        let (status, body) = report(gw.port, Some(&token), fine);
        assert_eq!(status, 502, "{body}");
    }
    filed.lock().refuse = None;
    let local = serde_json::json!({
        "kind": "bug", "text": "x", "client": {},
        "local_record": {"complete": false, "gzip_base64": base64::engine::general_purpose::STANDARD.encode(gzip_of(b"{}\n"))},
    })
    .to_string();
    let (status, body) = report(gw.port, Some(&token), &local);
    assert_eq!(status, 400, "{body}");
    let (status, body) = report(gw.port, Some(&token), fine);
    assert_eq!(status, 201, "{body}");
    assert_eq!(filed.lock().reports.len(), 1);
    drop(file);
}

/// A signed-in account's reports an hour (`report::REPORTS_PER_WINDOW`).
const PER_ACCOUNT: usize = 64;

/// A record Central turns away before reading it (`429`, both its upload
/// slots taken), several MiB on their way, is sent again and arrives; the
/// player had their answer before.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_record_central_turns_away_unread_is_sent_again() {
    let bridge = baylee_account::Token::generate().expect("a token");
    let (url, filed) = stub_central(bridge.bearer().to_string()).await;
    let file = central_file(&url, &bridge);
    let gw = spawn_gateway_with(
        "reports-central-busy",
        &[
            ("BAYLEE_REPORTS_TO", "central".to_owned()),
            ("BAYLEE_FEEDBACK_KEY", "pseudonym-key".to_owned()),
            (
                "BAYLEE_DIRECT_REPORT_KEY",
                "a direct key of 16+ chars".to_owned(),
            ),
            (
                "BAYLEE_CENTRAL_CONFIG_FILE",
                file.0.to_string_lossy().into_owned(),
            ),
        ],
    );
    let record = noisy_record(70_000);
    assert!(
        (2 * 1024 * 1024..4 * 1024 * 1024).contains(&record.len()),
        "{} bytes",
        record.len()
    );
    filed.lock().busy_records = 1;
    let body = serde_json::json!({
        "kind": "bug", "text": "a long game", "device": "0123456789abcdef0123456789abcdef",
        "build": {"version": "0.1.1"}, "client": {"os": "x"},
        "record": {"complete": true, "gzip_base64": base64::engine::general_purpose::STANDARD.encode(&record)},
    })
    .to_string();
    let (status, answer) = http(gw.port, "POST", "/client/reports", None, &body);
    assert_eq!(status, 201, "{answer}");
    parts_arrive(&filed, 2, 30).await;
    let desk = filed.lock();
    assert_eq!(desk.turned_away, 1, "the stub turned the record away once");
    assert!(
        desk.parts
            .iter()
            .any(|(_, p, gzip)| p == "record" && *gzip == record)
    );
    drop(desk);
    drop(file);
}

fn gzip_of(bytes: &[u8]) -> Vec<u8> {
    use std::io::Write as _;
    let mut out = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
    out.write_all(bytes).unwrap();
    out.finish().unwrap()
}

/// The record of a game that goes on, as the store holds it, unpacked.
fn stored_record(gw: &Gateway, game: &str) -> Vec<u8> {
    let packed = gw.text(&format!(
        "SELECT coalesce(encode(string_agg(data, ''::bytea ORDER BY seq), 'base64'), '') \
         FROM game_record_chunk WHERE game_id = '{game}'"
    ));
    let gz = base64::engine::general_purpose::STANDARD
        .decode(packed.split_whitespace().collect::<String>())
        .expect("base64");
    let mut record = Vec::new();
    flate2::read::MultiGzDecoder::new(&gz[..])
        .read_to_end(&mut record)
        .expect("one gzip stream");
    record
}

/// A gateway told to stop (`SIGTERM`: a deploy, a reboot, a restart) asks
/// every running game's engine for its record and stops once it is stored,
/// so the record reaches the last answer although the engine's own bound
/// (two seconds) has not passed: a game resumed after the restart misses
/// nothing
/// (`docs/history/2026-12-30-proposals/games-survive-restarts.md`).
/// Before, the stop ended the gateway at once and the answer was lost.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_stopped_gateway_stores_the_running_games_records_first() {
    let mut gw = spawn_gateway_with("stop-flushes", &[]);
    let port = gw.port;
    let (agent, probe) = common::attach_agent_probed(&gw).await;
    let token = login(port, "stig", "StigStopper");
    let (game, mut ws, asked) = a_game_that_goes_on(port, &token).await;
    let before = probe.hash.borrow().expect("the game is built");
    let answer = timeout_answer(&asked).expect("the seat's question has a plain answer");
    say(&mut ws, &answer).await;
    let after = tokio::time::timeout(common::WAIT_BUDGET, async {
        loop {
            if let Some(now) = *probe.hash.borrow()
                && now != before
            {
                return now;
            }
            tokio::time::sleep(std::time::Duration::from_millis(5)).await;
        }
    })
    .await
    .expect("the engine took the answer");
    assert_ne!(after, before);

    // The seat goes on answering while the gateway stops. Whatever the
    // engine took before the stop's ask is in the record, and nothing after
    // it moves the game: the record is the game as it was left.
    let stopping = tokio::task::spawn_blocking(move || {
        let clean = gw.stop();
        (gw, clean)
    });
    while let Ok(Some(msg)) = tokio::time::timeout(
        std::time::Duration::from_millis(500),
        common::next_msg(&mut ws),
    )
    .await
    {
        if let v1::envelope::Msg::ChoiceRequest(c) = msg
            && let Ok(pending) = baylee_core::wire::decode::<Pending>(&c.pending)
            && let Some(answer) = timeout_answer(&pending)
        {
            say(&mut ws, &answer).await;
        }
    }
    let (gw, clean) = stopping.await.expect("the stop returns");
    assert!(clean, "a stopped gateway exits cleanly");
    let last = probe.hash.borrow().expect("the game is built");
    assert_eq!(
        replays_to(&stored_record(&gw, &game)),
        last,
        "the stored record is the game as the engine left it"
    );
    agent.abort();
}

/// A game sends its record in a piece every two seconds of play; once it is
/// over, the gateway keeps it as one piece, the same record, so the records
/// kept for good cost what they cost before the pieces came that often.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_finished_record_is_kept_as_one_piece() {
    let (url, _inbox) = stub_service().await;
    let gw = with_service("compact", &url);
    let port = gw.port;
    let agent = attach_agent(&gw).await;
    let token = login(port, "cora", "CoraCompact");
    let (game, mut ws, asked) = a_game_that_goes_on(port, &token).await;
    let answer = timeout_answer(&asked).expect("the seat's question has a plain answer");
    say(&mut ws, &answer).await;
    let chunks = || {
        gw.scalar(&format!(
            "SELECT count(*) FROM game_record_chunk WHERE game_id = '{game}'"
        ))
    };
    // A report at the game asks its engine for the record as it stands,
    // which goes as a piece of its own, as a bound that passed sends one.
    let naming = serde_json::json!({
        "kind": "bug", "text": "now", "game_id": game, "client": {},
    })
    .to_string();
    assert_eq!(report(port, Some(&token), &naming).0, 201);
    assert!(chunks() > 0, "a piece went before the end");
    say(&mut ws, &PlayerAction::Concede).await;
    quiet(&mut ws).await;
    stored(&gw, &game).await;
    for _ in 0..common::WAIT_TRIES {
        if chunks() == 1 {
            break;
        }
        tokio::time::sleep(common::WAIT_STEP).await;
    }
    assert_eq!(chunks(), 1, "the finished record is one piece");
    let replayed = baylee_gamehost::record::replay_exact_with_detection::<
        baylee_engine::engine::NoLoopDetection,
    >(&stored_record(&gw, &game))
    .expect("the one piece is the whole record");
    assert!(replayed.ended, "and it ends where the game ended");
    agent.abort();
}

/// A report a ranked AI seat filed: Lightning Bolt dealt 2, rule 120.3.
fn seat_report() -> baylee_seat::reports::Filed {
    use baylee_seat::reports::{Card, Checked, Filed, Kind, Moment, Report, Source};
    let report = Report {
        kind: Kind::WrongOutcome,
        severity: None,
        confidence: None,
        cards: vec![Card {
            name: "Lightning Bolt".into(),
            oracle_quote: None,
        }],
        rules: vec!["120.3".into()],
        observed: "Bolt dealt 2.".into(),
        expected: Some("It deals 3 damage.".into()),
        evidence: None,
        references: Vec::new(),
    };
    let checked = Checked::new(&report, "Priority", |_| Vec::new());
    Filed {
        source: Source::LlmSeat,
        game_id: "TEST-game".into(),
        seat: 1,
        question: 12,
        model: "house".into(),
        profile: Some("house:expert".into()),
        report,
        checked,
        moment: Moment {
            turn: 4,
            phase: None,
            step: None,
            pending: "Priority".into(),
            options: Vec::new(),
            answer: None,
            seq: 77,
            policy_chose: None,
            model_would: None,
        },
        lookups: 0,
        unix: 1_700_000_000,
        seen: Vec::new(),
        log_lines: 0,
    }
}

/// What the runner says of its AI and the match beside the seat's fields.
fn ai_about() -> serde_json::Map<String, serde_json::Value> {
    let serde_json::Value::Object(about) = serde_json::json!({
        "ai": {"account": "TEST-account", "name": "KI-Haus#0001", "kind": "house",
               "profile": "house:expert"},
        "match_id": "TEST-match",
        "format": "standard",
        "host": "https://host.example",
    }) else {
        unreachable!("an object")
    };
    about
}

/// A ranked AI seat's reports as its runner sends them (`baylee-seat
/// ranked --reports-to`, `baylee_seat::ranked::DirectReports`): the seat's
/// own body passes the official gateway's direct route as it is, Central
/// files it marked `direct` under the device's pseudonym with this build,
/// and its client details carry the seat's reports beside the AI's
/// account, profile, match and host; the outbox is empty after, and
/// nothing in what Central got holds the device id or the seat's ticket.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_ranked_ai_seat_s_reports_reach_central_by_the_direct_route() {
    use baylee_seat::ranked::DirectReports;
    use baylee_seat::ranked::reports::Pass;
    let bridge = baylee_account::Token::generate().expect("a token");
    let (url, filed) = stub_central(bridge.bearer().to_string()).await;
    let file = central_file(&url, &bridge);
    let gw = spawn_gateway_with(
        "reports-ai-direct",
        &[
            ("BAYLEE_REPORTS_TO", "central".to_owned()),
            ("BAYLEE_FEEDBACK_KEY", "pseudonym-key".to_owned()),
            (
                "BAYLEE_DIRECT_REPORT_KEY",
                "a direct key of 16+ chars".to_owned(),
            ),
            (
                "BAYLEE_CENTRAL_CONFIG_FILE",
                file.0.to_string_lossy().into_owned(),
            ),
        ],
    );
    let state = std::env::temp_dir().join(format!(
        "baylee-gw-ai-direct-{}",
        uuid::Uuid::now_v7().simple()
    ));
    std::fs::create_dir_all(&state).unwrap();
    let reports = DirectReports::open(&format!("http://127.0.0.1:{}", gw.port), &state).unwrap();
    let body = baylee_seat::reports::direct(
        &[seat_report()],
        None,
        &ai_about(),
        reports.device(),
        reports.build(),
    )
    .expect("a report to send");
    let ticket = "TEST-seat-ticket-0123456789";
    let secrets = [baylee_client_core::bugreport::Secret {
        label: "seat token",
        value: ticket,
    }];
    reports.queue(&body, &secrets).expect("queued");
    assert_eq!(reports.pass().await, Pass::Clear);
    assert!(
        reports.pending().is_empty(),
        "sent and gone from the outbox"
    );
    parts_arrive(&filed, 1, 10).await;
    let desk = filed.lock();
    let sent = &desk.reports[0];
    assert_eq!(sent["channel"], "direct");
    assert_eq!(sent["kind"], "bug");
    assert!(sent["game_id"].is_null(), "the direct route names no game");
    assert_eq!(sent["build"]["version"], reports.build().version);
    let reporter = sent["reporter"].as_str().unwrap();
    assert_eq!(reporter.len(), 64);
    let (_, part, gzip) = desk
        .parts
        .iter()
        .find(|(_, part, _)| part == "client")
        .expect("the client details");
    assert_eq!(part, "client");
    let mut text = String::new();
    flate2::read::MultiGzDecoder::new(&gzip[..])
        .read_to_string(&mut text)
        .unwrap();
    let client: serde_json::Value = serde_json::from_str(&text).unwrap();
    assert_eq!(client["source"], "llm-seat");
    assert_eq!(client["game_id"], "TEST-game");
    assert_eq!(client["ai"]["profile"], "house:expert");
    assert_eq!(client["match_id"], "TEST-match");
    assert_eq!(client["host"], "https://host.example");
    assert_eq!(client["report"]["observed"], "Bolt dealt 2.");
    for seen in [sent.to_string(), text] {
        assert!(!seen.contains(reports.device()), "the device id stays");
        assert!(!seen.contains(ticket));
    }
    drop(desk);
    drop(gw);
    let _ = std::fs::remove_dir_all(state);
}

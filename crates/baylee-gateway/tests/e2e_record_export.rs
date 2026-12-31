//! The anonymised export of game records for training and balancing
//! (`baylee-gateway records export`, `docs/privacy.md` §"Game records and
//! reports (#315, #307, #308)"): a game played over the real sockets is
//! exported with nothing in it that ties it to the account that played it
//! — no account id, username, display name, handle, game id, token or
//! time — and still replays, seats, decks and all.

#![allow(clippy::missing_docs_in_private_items)]

use crate::common;

use std::io::Read as _;

use baylee_engine::choice::PlayerAction;
use baylee_protocol::v1::{self, Envelope};
use common::{Gateway, Socket, attach_agent, http, json_field, login, spawn_gateway};
use futures_util::SinkExt;
use prost::Message;

/// Plays a game against the house to its end, by conceding once the table
/// is open. Its id and the seat's token.
async fn a_finished_game(port: u16, token: &str) -> (String, String) {
    let body = r#"{"name":"swamps","cards":["60 Swamp"]}"#;
    let (status, body) = http(port, "POST", "/decks", Some(token), body);
    assert_eq!(status, 200, "create deck: {body}");
    let deck_id = json_field(&body, "deck_id").to_string();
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
                    let ready = Envelope {
                        msg: Some(v1::envelope::Msg::SeatReady(v1::SeatReady {})),
                    };
                    common::send(&mut ws, &ready).await;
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
    (game, seat_token)
}

/// Waits until the game's record is complete in the store.
pub(crate) async fn stored(gw: &Gateway, game: &str) {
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

/// `baylee-gateway records export --out <dir>` against this gateway's
/// schema: what it printed.
fn export(gw: &Gateway, out: &std::path::Path) -> std::process::Output {
    std::process::Command::new(env!("CARGO_BIN_EXE_baylee-gateway"))
        .args(["records", "export", "--out"])
        .arg(out)
        .env("DATABASE_URL", gw.database_url())
        .output()
        .expect("the command runs")
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_exported_record_names_no_account_and_still_replays() {
    let gw = spawn_gateway("record-export");
    let port = gw.port;
    let _agent = attach_agent(&gw).await;
    let session = login(port, "exporter", "RheaExporter");
    let (game, seat_token) = a_finished_game(port, &session).await;
    stored(&gw, &game).await;
    let account_id = gw.text("SELECT id::text FROM account WHERE username = 'exporter'");

    let out = std::env::temp_dir().join(format!("baylee-export-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&out);
    let said = export(&gw, &out);
    assert!(said.status.success(), "{said:?}");
    assert_eq!(
        String::from_utf8_lossy(&said.stdout).trim(),
        "exported 1 records, refused 0"
    );
    let mut files: Vec<_> = std::fs::read_dir(&out)
        .expect("the export")
        .map(|e| e.expect("entry").file_name().to_string_lossy().into_owned())
        .collect();
    files.sort();
    assert_eq!(
        files,
        ["000001.jsonl.gz", "builds.json"],
        "named by a count alone, and the builds they were played on"
    );
    let mut text = String::new();
    flate2::read::MultiGzDecoder::new(
        std::fs::read(out.join("000001.jsonl.gz"))
            .expect("read")
            .as_slice(),
    )
    .read_to_string(&mut text)
    .expect("one gzip of text");

    // Nothing that names the account, the game or the time.
    let lower = text.to_lowercase();
    for (what, needle) in [
        ("the account's id", account_id.as_str()),
        ("the game's id", game.as_str()),
        ("the seat token", seat_token.as_str()),
        ("the session", session.as_str()),
        ("the username", "exporter"),
        ("the display name", "rheaexporter"),
    ] {
        assert!(
            !lower.contains(&needle.to_lowercase()),
            "{what} is in the export"
        );
    }
    // The handle is the display name and a tag: with the name gone, so is
    // the handle.
    let lines: Vec<serde_json::Value> = text
        .lines()
        .map(|l| serde_json::from_str(l).expect("a line"))
        .collect();
    for line in &lines {
        if let Some(at) = line.get("at") {
            assert_eq!(at, 0, "a time survived: {line}");
        }
    }
    // What training reads is all there.
    assert_eq!(lines[0]["kind"], "header");
    assert_eq!(lines.last().expect("lines")["kind"], "end");
    let seats = lines[0]["preset"]["seats"].as_array().expect("seats");
    assert_eq!(seats.len(), 2);
    assert_eq!(seats[0]["deck"].as_array().map(Vec::len), Some(60));
    let replayed = baylee_gamehost::record::replay_exact_with_detection::<
        baylee_engine::engine::NoLoopDetection,
    >(text.as_bytes());
    assert!(replayed.is_ok(), "the export no longer replays");

    // A second export into the same place is refused, not numbered over.
    let again = export(&gw, &out);
    assert!(!again.status.success(), "{again:?}");
    let _ = std::fs::remove_dir_all(&out);
}

/// A game played to its end by conceding, as [`a_finished_game`] plays it,
/// and the record lines the engine told the seat its answers became
/// (`SeatInputs`, #574) until the game was over.
pub(crate) async fn a_finished_game_told(
    port: u16,
    token: &str,
) -> (String, Vec<v1::AppliedInput>) {
    let body = r#"{"name":"swamps","cards":["60 Swamp"]}"#;
    let (status, body) = http(port, "POST", "/decks", Some(token), body);
    assert_eq!(status, 200, "create deck: {body}");
    let deck_id = json_field(&body, "deck_id").to_string();
    let create = format!("{{\"deck_id\":\"{deck_id}\",\"mode\":\"ai\"}}");
    let (status, body) = http(port, "POST", "/lobby/games", Some(token), &create);
    assert_eq!(status, 200, "create ai game: {body}");
    let game = json_field(&body, "game_id").to_string();
    let seat_token = json_field(&body, "seat_token").to_string();
    let mut ws: Socket = common::dial_seat(port, &game, &seat_token).await;
    let mut told = Vec::new();
    tokio::time::timeout(common::WAIT_BUDGET, async {
        loop {
            match common::next_msg(&mut ws).await {
                Some(v1::envelope::Msg::GameStatic(_)) => {
                    let ready = Envelope {
                        msg: Some(v1::envelope::Msg::SeatReady(v1::SeatReady {})),
                    };
                    common::send(&mut ws, &ready).await;
                }
                Some(v1::envelope::Msg::SeatInputs(inputs)) => told.extend(inputs.applied),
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
    common::send(&mut ws, &concede).await;
    // The concession's line comes just before the view that shows the game
    // over.
    tokio::time::timeout(common::WAIT_BUDGET, async {
        loop {
            match common::next_msg(&mut ws).await {
                Some(v1::envelope::Msg::SeatInputs(inputs)) => {
                    told.extend(inputs.applied);
                    break;
                }
                Some(_) => {}
                None => panic!("the socket closed before the concession's line"),
            }
        }
    })
    .await
    .expect("the concession's line was told");
    (game, told)
}

fn ungzipped(path: &std::path::Path) -> String {
    let mut text = String::new();
    flate2::read::MultiGzDecoder::new(std::fs::read(path).expect("read").as_slice())
        .read_to_string(&mut text)
        .expect("one gzip of text");
    text
}

/// A seat's mana stream (#574) is kept for the account that sat there,
/// under a head the gateway writes, and joins the record on the line the
/// engine told the seat: the export writes it beside its record, naming
/// the game by the file stem and the player by a key, nobody by name.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_mana_stream_joins_its_record_on_the_line_the_seat_was_told() {
    let key = "a training key of more than thirty-two characters".to_owned();
    let gw = common::spawn_gateway_with("mana-stream", &[("BAYLEE_TRAINING_KEY", key)]);
    let port = gw.port;
    let _agent = attach_agent(&gw).await;
    let session = login(port, "payer", "PayerOfMana");
    let other = login(port, "watcher", "NotSeated");
    let (game, told) = a_finished_game_told(port, &session).await;
    stored(&gw, &game).await;
    let seat = gw.scalar(&format!(
        "SELECT s.seat::bigint FROM game_record_seat s JOIN account a ON a.id = s.account_id \
         WHERE s.game_id = '{game}' AND a.username = 'payer'"
    ));
    let concession = told
        .iter()
        .rev()
        .find(|input| input.by() == v1::InputBy::Seat)
        .expect("the seat was told its concession's line")
        .n;

    let batch = |from: u32, seat: i64| {
        format!(
            r#"{{"contract":"mana_payment_v1","seat":{seat},"from":{from},
                "client":{{"build":"0.3.4 test","planner":"manaplan","planner_revision":1}},
                "lines":[{{"kind":"stray","t":10,"source":7,"tap":"intrinsic","color":null,"second":null,"n":{concession}}},
                         {{"kind":"stray","t":20,"source":8,"tap":{{"ability":1}},"color":"B","second":null,"n":null}}]}}"#
        )
    };
    let path = baylee_protocol::mana::path(&game);
    let (status, body) = http(port, "POST", &path, Some(&session), &batch(0, seat));
    assert_eq!(status, 200, "kept: {body}");
    let kept =
        |body: &str| serde_json::from_str::<serde_json::Value>(body).expect("json")["kept"].clone();
    assert_eq!(kept(&body), 2);
    let (status, body) = http(port, "POST", &path, Some(&session), &batch(0, seat));
    assert_eq!((status, kept(&body)), (200, 2.into()), "sent again: {body}");
    let (status, body) = http(port, "POST", &path, Some(&session), &batch(5, seat));
    assert_eq!((status, kept(&body)), (409, 2.into()), "a hole: {body}");
    let (status, body) = http(port, "POST", &path, Some(&session), &batch(2, 1 - seat));
    assert_eq!(status, 403, "a seat the account did not sit at: {body}");
    let (status, body) = http(port, "POST", &path, Some(&other), &batch(2, seat));
    assert_eq!(status, 403, "an account that sat nowhere: {body}");
    let (status, _) = http(port, "POST", &path, None, &batch(2, seat));
    assert_eq!(status, 401, "no session, no stream");
    let extra = batch(2, seat).replacen("\"from\":2", "\"from\":2,\"who\":\"payer\"", 1);
    let (status, body) = http(port, "POST", &path, Some(&session), &extra);
    assert_eq!(status, 400, "a field the contract does not name: {body}");
    assert_eq!(
        gw.scalar("SELECT count(*) FROM mana_line"),
        2,
        "nothing refused was kept"
    );

    let out = std::env::temp_dir().join(format!("baylee-mana-export-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&out);
    let said = export(&gw, &out);
    assert!(said.status.success(), "{said:?}");
    let stream = ungzipped(&out.join(format!("000001.mana.{seat}.jsonl.gz")));
    let record = ungzipped(&out.join("000001.jsonl.gz"));
    let lines: Vec<serde_json::Value> = stream
        .lines()
        .map(|l| serde_json::from_str(l).expect("a line"))
        .collect();
    assert_eq!(lines.len(), 3, "the head and two lines: {stream}");
    let head: baylee_protocol::mana::Head =
        serde_json::from_value(lines[0].clone()).expect("the head reads in its contract");
    assert_eq!(head.game, "000001", "the game by the file stem");
    assert_eq!(i64::from(head.seat), seat);
    assert_eq!(head.player.key.as_ref().map(String::len), Some(64));
    assert_eq!(head.player.games_before, 0);
    assert_eq!(head.consent.basis, "terms");
    for line in &lines[1..] {
        serde_json::from_value::<baylee_protocol::mana::Line>(line.clone())
            .expect("a line reads in its contract");
    }
    // The join: the line the seat was told is its concession in the record.
    let joined = record
        .lines()
        .map(|l| serde_json::from_str::<serde_json::Value>(l).expect("a record line"))
        .find(|line| line["n"] == concession)
        .expect("the told line is in the record");
    assert_eq!(joined["kind"], "input");
    assert_eq!(joined["seat"], seat);
    assert_eq!(joined["by"], "seat");
    assert_eq!(joined["action"], "Concede");
    let account_id = gw.text("SELECT id::text FROM account WHERE username = 'payer'");
    let lower = stream.to_lowercase();
    for needle in [account_id.as_str(), game.as_str(), "payer", "payerofmana"] {
        assert!(!lower.contains(needle), "{needle} is in the stream");
    }
    let builds = std::fs::read_to_string(out.join("builds.json")).expect("the manifest");
    assert!(builds.contains("\"builds\""), "{builds}");

    // The account's deletion unties its games: the key goes.
    let (status, body) = http(port, "DELETE", "/account", Some(&session), "{}");
    assert!(status == 200 || status == 204, "deleted: {status} {body}");
    assert_eq!(
        gw.scalar("SELECT count(*) FROM mana_stream WHERE player_key IS NOT NULL"),
        0
    );
    let _ = std::fs::remove_dir_all(&out);
}

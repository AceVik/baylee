//! A person's own ranked games among their replays: Central says whose they
//! were, and nobody but their players hears of them.
use crate::e2e_replays::{ask_tape, list, tape_of};
use crate::{common, stub_central};
use serde_json::Value;
use std::time::{Duration, Instant};
use stub_central::ranked::{Names, handle_of};
use uuid::Uuid;

fn games(list: &Value) -> Vec<String> {
    list["games"]
        .as_array()
        .expect("games")
        .iter()
        .map(|game| game["game"].as_str().expect("an id").to_owned())
        .collect()
}

/// What each route of a game answers `token`, status and words.
fn refusals(port: u16, token: &str, game: &str) -> [(u16, String); 3] {
    let put = |what: &str, body: &str| {
        common::http(
            port,
            "PUT",
            &format!("/replays/{game}/{what}"),
            Some(token),
            body,
        )
    };
    let (status, _, body) = ask_tape(port, token, game, r#"{"perspective":"seat"}"#);
    [
        (status, String::from_utf8(body).expect("an error")),
        put("share", r#"{"shared":false}"#),
        put("archived", r#"{"archived":true}"#),
    ]
}

/// Two people play a ranked game and find it in their own lists, each at
/// their own seat, once it is over; its routes answer them alone.
#[tokio::test(flavor = "multi_thread")]
async fn a_finished_ranked_game_is_its_two_players_replay_alone() {
    let stub = stub_central::Stub::serve(Duration::ZERO);
    let (gw, _settings) = stub_central::gateway(&stub, "ranked_replays");
    let home = [1, 2, 3].map(|key| stub_central::linked(&gw, &stub, key));
    let _agent = common::ranked::provision(&gw).await;
    tokio::time::timeout(Duration::from_secs(40), async {
        while stub.ranked_capacity() == 0 {
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
    })
    .await
    .expect("compatible engine capacity advertised to Central");
    let reg =
        baylee_cards::ranked::registration("standard", &["60 Forest".into()], &[], &[]).unwrap();
    let id = stub.reserve_ranked([1, 2], [reg.digest; 2]);
    let chairs = [1, 2].map(|key| stub.game_bearer(gw.port, key, id));
    let path = format!("/ranked/{id}/play");
    let body = serde_json::json!({"format":"standard","cards":["60 Forest"],"sideboard":[],"commanders":[]}).to_string();
    let claim = |seat: usize| common::http(gw.port, "POST", &path, Some(&chairs[seat]), &body);
    assert_eq!(claim(0).0, 202);
    let (out, b) = claim(1);
    assert_eq!(out, 200, "{b}");
    let (out, a) = claim(0);
    assert_eq!(out, 200, "{a}");
    let game = common::json_field(&a, "game_id").to_owned();
    let mut first = common::dial_seat(gw.port, &game, common::json_field(&a, "seat_token")).await;
    let mut second = common::dial_seat(gw.port, &game, common::json_field(&b, "seat_token")).await;
    // While it is played it is nobody's replay, its players' neither.
    let unknown = refusals(gw.port, &home[2], &Uuid::now_v7().to_string());
    assert!(
        unknown.iter().all(|(status, _)| *status == 404),
        "{unknown:?}"
    );
    for person in &home {
        assert_eq!(list(gw.port, person, "")["total"], 0);
        assert_eq!(refusals(gw.port, person, &game), unknown);
    }
    crate::e2e_ranked::depart_lobby_and_concede(gw.port, &home[1], &mut first, &mut second).await;
    let recorded =
        format!("SELECT count(*) FROM game_record WHERE game_id = '{game}' AND complete");
    tokio::time::timeout(Duration::from_secs(40), async {
        while stub.ranked_result().is_none()
            || gw.scalar("SELECT count(*) FROM ranked_run") != 0
            || gw.scalar(&recorded) != 1
        {
            tokio::time::sleep(Duration::from_millis(150)).await;
        }
    })
    .await
    .expect("the game is scored and its record whole");

    for (seat, result) in [(0, "lost"), (1, "won")] {
        let list = list(gw.port, &home[seat], "");
        assert_eq!(
            (list["total"].as_u64(), games(&list)),
            (Some(1), vec![game.clone()])
        );
        let (listed, other) = (&list["games"][0], 1 - seat);
        assert_eq!(
            (listed["seat"].as_u64(), &listed["result"]),
            (Some(seat as u64), &result.into())
        );
        assert_eq!(listed["seats"][seat]["who"], "you");
        assert_eq!(listed["seats"][seat]["mine"], true);
        assert_eq!(listed["seats"][other]["who"], "player");
        assert_eq!(listed["seats"][other]["mine"], false);
        let opponent = handle_of(u8::try_from(other + 1).unwrap());
        assert_eq!(listed["seats"][other]["name"], opponent, "{list}");
    }
    // Somebody else is told of it as of a game that never was.
    assert_eq!(list(gw.port, &home[2], "")["total"], 0);
    assert_eq!(refusals(gw.port, &home[2], &game), unknown);
    hands_are_shown_by_the_same_rule(gw.port, &home, &game);
    an_archived_one_leaves_that_player_s_list(gw.port, &home, &game);
    assert_eq!(
        gw.scalar("SELECT count(*) FROM game_record_seat WHERE account_id IS NOT NULL"),
        0,
        "the record still says nothing of who played"
    );
}

/// A tape is drawn from the asker's own seat; the opponent's hand is in it
/// while they share it, and share is asked of one's own seat alone.
fn hands_are_shown_by_the_same_rule(port: u16, home: &[String; 3], game: &str) {
    let hands = |seat: usize| {
        let tape = tape_of(port, &home[seat], game, r#"{"perspective":"all_hands"}"#);
        assert_eq!(
            (usize::from(tape.header.seat), tape.header.own),
            (seat, true)
        );
        tape.header.hands
    };
    assert_eq!((hands(0), hands(1)), (vec![1], vec![0]));
    let share = format!("/replays/{game}/share");
    let (status, body) = common::http(port, "PUT", &share, Some(&home[0]), r#"{"shared":false}"#);
    assert_eq!(
        (status, body.as_str()),
        (200, r#"{"seat":0,"shared":false}"#)
    );
    assert_eq!(
        list(port, &home[1], "")["games"][0]["seats"][0]["shared"],
        false
    );
    assert_eq!((hands(0), hands(1)), (vec![1], vec![]));
}

fn an_archived_one_leaves_that_player_s_list(port: u16, home: &[String; 3], game: &str) {
    let path = format!("/replays/{game}/archived");
    let (status, body) = common::http(port, "PUT", &path, Some(&home[0]), r#"{"archived":true}"#);
    assert_eq!(status, 200, "{body}");
    let totals = |person: usize| {
        ["", "?archived=true"].map(|which| list(port, &home[person], which)["total"].clone())
    };
    assert_eq!(totals(0), [0, 1]);
    assert_eq!(totals(1), [1, 0]);
}

/// Records written by hand: `count` games, each a minute newer than the one
/// before, `account` linked to seat 0 of every one that is not ranked.
fn seed(gw: &common::Gateway, account: &str, ranked: &[bool]) -> Vec<Uuid> {
    let seated = |linked: bool| {
        if linked {
            format!("'{account}'")
        } else {
            "NULL".to_owned()
        }
    };
    ranked
        .iter()
        .enumerate()
        .map(|(n, ranked)| {
            let game = Uuid::now_v7();
            gw.sql(&format!(
                "INSERT INTO game_record (game_id, started_at, complete) \
                 VALUES ('{game}', '2026-12-01T10:{n:02}:00Z', true)"
            ));
            gw.sql(&format!(
                "INSERT INTO game_record_seat (game_id, seat, account_id, seated) VALUES \
                 ('{game}', 0, {}, 'person'), ('{game}', 1, NULL, 'person')",
                seated(!ranked)
            ));
            game
        })
        .collect()
}

/// Every spelling a session's id at Central could leave this process in: the
/// text and the bytes the gateway holds it as, printed or stored.
fn spellings_of_the_session() -> [String; 4] {
    let sid = stub_central::sid_of(1);
    let bytes: Vec<u8> = (0..sid.len())
        .step_by(2)
        .map(|at| u8::from_str_radix(&sid[at..at + 2], 16).unwrap())
        .collect();
    let printed = |bytes: &[u8]| format!("{bytes:?}").trim_matches(['[', ']']).to_owned();
    let hex = |byte: u8| {
        [byte >> 4, byte & 15].map(|half| char::from(b"0123456789abcdef"[usize::from(half)]))
    };
    let stored = sid.bytes().flat_map(hex).collect();
    [printed(&bytes), printed(sid.as_bytes()), stored, sid]
}

/// How many rows of any table hold the session's id.
fn rows_naming_the_session(gw: &common::Gateway) -> i64 {
    let any = spellings_of_the_session()
        .map(|spelling| format!("strpos(t::text, ''{spelling}'') > 0"))
        .join(" OR ");
    gw.scalar(&format!(
        "SELECT sum((xpath('/row/n/text()', query_to_xml(format( \
             'SELECT count(*) AS n FROM %I.%I t WHERE {any}', \
             schemaname, tablename), false, true, '')))[1]::text::bigint)::bigint \
         FROM pg_tables WHERE schemaname = current_schema()"
    ))
}

/// The gateway shows Central the session and nobody else: not its log, not
/// an answer, not a row: its own sessions are found by a hash.
fn the_session_went_nowhere_else(gw: &common::Gateway, me: &str) {
    let (_, listed) = common::http(gw.port, "GET", "/replays", Some(me), "");
    let refused = refusals(gw.port, me, &Uuid::now_v7().to_string());
    let logs = gw.logs();
    for spelling in spellings_of_the_session() {
        assert!(!logs.contains(&spelling), "in the log");
        assert!(!listed.contains(&spelling), "in the list");
        assert!(refused.iter().all(|(_, body)| !body.contains(&spelling)));
    }
    assert_eq!(rows_naming_the_session(gw), 0, "in the store");
    // And a row that did name it would have been found, however it is put.
    let planted = spellings_of_the_session().map(|spelling| format!("('({spelling})')"));
    gw.sql(&format!(
        "CREATE TABLE planted AS SELECT * FROM (VALUES {}) AS said(text)",
        planted.join(", ")
    ));
    assert_eq!(rows_naming_the_session(gw), 4);
}

/// Pages and totals count both kinds of game as one list, and Central
/// refusing or saying nothing leaves the list as it was before ranked games.
#[tokio::test(flavor = "multi_thread")]
async fn ranked_games_are_paged_with_the_others_and_missed_without_an_error() {
    let kinds = [true, false, true, true, false, true, false, true];
    for names in [Names::Matches, Names::Refused, Names::Late, Names::Other] {
        let stub = stub_central::Stub::serve(Duration::ZERO);
        let loud = ("RUST_LOG", "info,baylee_gateway=trace".to_owned());
        let (gw, _settings) = stub_central::gateway_with(&stub, "ranked_replays_paged", &[loud]);
        let me = stub_central::linked(&gw, &stub, 1);
        let account = gw.text("SELECT id::text FROM account");
        stub_central::linked(&gw, &stub, 3);
        let somebody = gw.text(&format!(
            "SELECT id::text FROM account WHERE id <> '{account}'"
        ));
        let seeded = seed(&gw, &account, &kinds);
        for (game, ranked) in seeded.iter().zip(kinds) {
            if ranked {
                stub.name_finished(*game, [2, 1]);
            }
        }
        // One whose record this gateway does not have is not counted, and one
        // whose record says who sat there is what the record says: named with
        // the other seat, my casual game stays mine at my own, and somebody
        // else's is not mine.
        stub.name_finished(Uuid::now_v7(), [1, 2]);
        stub.name_finished(seeded[1], [2, 1]);
        let others = seed(&gw, &somebody, &[false])[0];
        stub.name_finished(others, [1, 2]);
        stub.played_is(names);
        let named = matches!(names, Names::Matches);
        let want: Vec<String> = seeded
            .iter()
            .zip(kinds)
            .filter(|(_, ranked)| named || !ranked)
            .map(|(game, _)| game.to_string())
            .rev()
            .collect();
        let ranked = |listed: &Value| {
            let mut all = seeded.iter().zip(kinds);
            all.any(|(game, ranked)| ranked && listed["game"] == game.to_string())
        };
        let mut found = Vec::new();
        let asked = Instant::now();
        for offset in [0, 3, 6, 9] {
            let page = list(gw.port, &me, &format!("?offset={offset}&limit=3"));
            assert_eq!(page["total"].as_u64(), Some(want.len() as u64), "{page}");
            found.extend(games(&page));
            for listed in page["games"].as_array().unwrap() {
                assert_eq!(listed["seat"], u8::from(ranked(listed)), "{listed}");
            }
        }
        assert_eq!(found, want);
        let refused = refusals(gw.port, &me, &others.to_string());
        assert!(
            refused.iter().all(|(status, _)| *status == 403),
            "{refused:?}"
        );
        assert!(
            asked.elapsed() < Duration::from_secs(5),
            "nobody waits for Central"
        );
        // Eight games in pages of two, or one question without an answer, for
        // all four pages of the list.
        assert_eq!(stub.played_asked(), if named { 4 } else { 1 });
        // The log is one that is written to, and says why nothing came.
        let said = gw.logs().contains("Central named no ranked games");
        assert_eq!(said, matches!(names, Names::Refused));
        the_session_went_nowhere_else(&gw, &me);
    }
}

/// A question that got no answer is the asker's alone: their list falls back
/// to the one without ranked games, and at that moment the other player's
/// list and its routes have the game.
#[tokio::test(flavor = "multi_thread")]
async fn one_person_s_missed_answer_is_nobody_else_s() {
    let stub = stub_central::Stub::serve(Duration::ZERO);
    let (gw, _settings) = stub_central::gateway(&stub, "ranked_replays_missed");
    for (names, keys) in [
        (Names::Refused, [1, 2]),
        (Names::Other, [3, 4]),
        (Names::Late, [5, 6]),
    ] {
        let [missed, other] = keys.map(|key| stub_central::linked(&gw, &stub, key));
        let game = seed(&gw, "", &[true])[0];
        stub.name_finished(game, keys);
        stub.played_is(names);
        assert_eq!(list(gw.port, &missed, "")["total"], 0);
        stub.played_is(Names::Matches);
        let asked = stub.played_asked();
        assert_eq!(
            games(&list(gw.port, &other, "")),
            [game.to_string()],
            "the other player's"
        );
        let share = format!("/replays/{game}/share");
        let put =
            |who: &str| common::http(gw.port, "PUT", &share, Some(who), r#"{"shared":true}"#).0;
        assert_eq!(put(&other), 200);
        // Theirs is remembered for a while, so nobody asks over and over.
        assert_eq!(list(gw.port, &missed, "")["total"], 0);
        assert_eq!(put(&missed), 404);
        assert_eq!(stub.played_asked(), asked + 1);
    }
}

//! Real authenticated gateway, migrated PostgreSQL and two socket seats at one
//! actual engine. Only the external Central service is replaced by a wire peer.
use crate::{common, stub_central};
use baylee_protocol::v1::{self, Envelope, envelope::Msg};
use central_api::ranked::Outcome;
use std::time::Duration;

#[test]
fn relay_seats_have_separate_reconnect_allowances_behind_one_address() {
    let stub = stub_central::Stub::serve(Duration::ZERO);
    let (gw, _settings) = stub_central::gateway(&stub, "ranked_budget");
    stub.knows(1);
    stub.knows(2);
    let id = stub.reserve_ranked([1, 2], [[0; 32]; 2]);
    let first = stub.game_login(gw.port, 1, id);
    let second = stub.game_login(gw.port, 2, id);
    let admit =
        |credential: &str| common::http(gw.port, "POST", "/auth/ranked/login", None, credential).0;
    let mut forged: serde_json::Value = serde_json::from_str(&first).unwrap();
    let mut token = forged["token"].as_str().unwrap().to_owned();
    let signature = token.rfind('.').unwrap() + 1;
    let replacement = if token.as_bytes()[signature] == b'A' {
        "B"
    } else {
        "A"
    };
    token.replace_range(signature..=signature, replacement);
    forged["token"] = token.into();
    assert_eq!(admit(&forged.to_string()), 401);
    for _ in 0..12 {
        assert_eq!(admit(&first), 200);
    }
    assert_eq!(admit(&first), 429);
    assert_eq!(admit(&second), 200);
    assert_eq!(stub.sign_in(gw.port, 1).0, 200);
}

/// The host rejects malformed registrations before asking Central to compare
/// commitments, even if a client skipped its own queue checks.
fn assert_refused_decks(claim: impl Fn(&str) -> (u16, String)) {
    let deck = |format: &str, cards: &[&str], side: &[&str]| {
        let deck = serde_json::json!({
            "format": format, "cards": cards, "sideboard": side, "commanders": []
        });
        claim(&deck.to_string())
    };
    for (format, cards) in [
        ("standard", "59 Forest"),
        ("highlander", "99 Forest"),
        ("commander", "100 Forest"),
    ] {
        assert_eq!(deck(format, &[cards], &[]).0, 400, "{format}");
    }
    // Highlander is the European council's: no sideboard, and Sol Ring is
    // banned though Vintage only restricts it. The deck's player reads why.
    for (cards, side, why) in [
        (
            &["99 Forest", "1 Sol Ring"][..],
            &[][..],
            "Sol Ring is banned",
        ),
        (&["100 Forest"], &["1 Forest"], "the sideboard holds 1 card"),
    ] {
        let (out, answer) = deck("highlander", cards, side);
        assert_eq!(out, 400, "{answer}");
        assert!(answer.contains(why), "{answer}");
    }
    // 100 is the least and not the size: this one is refused for not being
    // the deck in the queue, and for nothing else.
    assert_eq!(deck("highlander", &["101 Forest"], &[]).0, 409);
}

#[tokio::test(flavor = "multi_thread")]
async fn ranked_duel_claims_both_seats_and_delivers_after_retry() {
    let stub = stub_central::Stub::serve(Duration::ZERO);
    let (gw, _settings) = stub_central::gateway(&stub, "ranked_duel");
    let home = [1, 2, 3].map(|key| stub_central::linked(&gw, &stub, key));
    let _agent = common::ranked::provision(&gw).await;
    tokio::time::timeout(Duration::from_secs(40), async {
        while stub.ranked_capacity() == 0 {
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
    })
    .await
    .expect("catalog and compatible engine capacity advertised to Central");
    let reg =
        baylee_cards::ranked::registration("standard", &["60 Forest".into()], &[], &[]).unwrap();
    let id = stub.reserve_ranked([1, 2], [reg.digest; 2]);
    let local_accounts = gw.scalar("SELECT count(*) FROM account");
    let accounts = [1, 2, 3].map(|key| stub.game_bearer(gw.port, key, id));
    assert_eq!(
        gw.scalar("SELECT count(*) FROM account"),
        local_accounts,
        "match aliases must never become ordinary local accounts"
    );
    assert_scoped_access(gw.port, &accounts[0], &home[0]);
    let path = format!("/ranked/{id}/play");
    let body=serde_json::json!({"format":"standard","cards":["60 Forest"],"sideboard":[],"commanders":[]}).to_string();
    let claim =
        |seat: usize, deck: &str| common::http(gw.port, "POST", &path, Some(&accounts[seat]), deck);
    let (out, _) = claim(2, &body);
    assert_eq!(out, 409, "Central refuses the third account");
    assert_refused_decks(|deck| claim(0, deck));
    let changed = body.replace("60 Forest", "61 Forest");
    assert_eq!(claim(0, &changed).0, 409, "cannot change the queued deck");
    let (out, message) = claim(0, &body);
    assert_eq!(out, 202, "{message}");
    let (out, b) = claim(1, &body);
    assert_eq!(out, 200, "{b}");
    let (out, a) = claim(0, &body);
    assert_eq!(out, 200, "{a}");
    let game = common::json_field(&a, "game_id");
    assert_eq!(game, common::json_field(&b, "game_id"));
    let (status, chairs) = common::http(gw.port, "GET", "/lobby/seats", Some(&home[0]), "");
    assert_eq!(status, 200);
    assert!(
        !chairs.contains(game),
        "ranked recovery belongs to Central status"
    );
    assert_eq!(
        gw.scalar("SELECT count(*) FROM ranked_run WHERE launched"),
        1
    );
    assert_eq!(
        common::http(
            gw.port,
            "POST",
            &format!("/lobby/games/{game}/seat"),
            Some(&home[2]),
            "{}"
        )
        .0,
        403
    );
    let (out, reissued) = claim(0, &serde_json::json!({"game":game}).to_string());
    assert_eq!(
        out, 200,
        "the same dedicated host session can reclaim its own game"
    );
    let mut first =
        common::dial_seat(gw.port, game, common::json_field(&reissued, "seat_token")).await;
    let mut second = common::dial_seat(gw.port, game, common::json_field(&b, "seat_token")).await;
    // This Central refuses the question which seats are AIs: both play on
    // the ranked clock, five minutes a question.
    assert_eq!(told_limit(&mut first).await, Some(300));
    assert_eq!(told_limit(&mut second).await, Some(300));
    depart_lobby_and_concede(gw.port, &home[1], &mut first, &mut second).await;
    tokio::time::timeout(Duration::from_secs(40), async {
        while stub.ranked_result().is_none() || gw.scalar("SELECT count(*) FROM ranked_run") != 0 {
            tokio::time::sleep(Duration::from_millis(150)).await;
        }
    })
    .await
    .expect("the outbox retries after a refused delivery");
    assert_eq!(stub.ranked_result(), Some((Outcome::SecondWins, 2)));
    stub.revoke(65);
    stub.push(gw.port);
    assert_eq!(claim(0, &body).0, 401);
    assert_eq!(
        common::http(gw.port, "GET", "/me", Some(&home[0]), "").0,
        200
    );
}

/// A person facing an AI is shown no clock and the AI its five minutes
/// (owner, 02.12.2026): the host asks Central which seats are AIs, and
/// here seat 1 is.
#[tokio::test(flavor = "multi_thread")]
async fn a_person_facing_an_ai_is_shown_no_clock() {
    let stub = stub_central::Stub::serve(Duration::ZERO);
    let (gw, _settings) = stub_central::gateway(&stub, "ranked_ai_clock");
    let home = [1, 2].map(|key| stub_central::linked(&gw, &stub, key));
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
    let id = stub.reserve_ranked_naming([1, 2], [reg.digest; 2], Some(2));
    let accounts = [1, 2].map(|key| stub.game_bearer(gw.port, key, id));
    let path = format!("/ranked/{id}/play");
    let body = serde_json::json!({"format":"standard","cards":["60 Forest"],"sideboard":[],"commanders":[]}).to_string();
    let claim = |seat: usize| common::http(gw.port, "POST", &path, Some(&accounts[seat]), &body);
    assert_eq!(claim(0).0, 202);
    let (out, b) = claim(1);
    assert_eq!(out, 200, "{b}");
    let (out, a) = claim(0);
    assert_eq!(out, 200, "{a}");
    let game = common::json_field(&a, "game_id");
    let mut first = common::dial_seat(gw.port, game, common::json_field(&a, "seat_token")).await;
    let mut second = common::dial_seat(gw.port, game, common::json_field(&b, "seat_token")).await;
    assert_eq!(
        told_limit(&mut first).await,
        None,
        "the person is shown no clock"
    );
    assert_eq!(
        told_limit(&mut second).await,
        Some(300),
        "the AI keeps its clock"
    );
    depart_lobby_and_concede(gw.port, &home[1], &mut first, &mut second).await;
    tokio::time::timeout(Duration::from_secs(40), async {
        while stub.ranked_result().is_none() {
            tokio::time::sleep(Duration::from_millis(150)).await;
        }
    })
    .await
    .expect("the game is scored");
    // The record says which seat was an AI's, and links neither chair to an
    // account: both sat under a pseudonym of this match alone.
    let recorded = format!(
        "SELECT count(*) FROM game_record_seat WHERE game_id = '{game}' AND account_id IS NULL \
         AND (seat, seated) IN ((0, 'person'), (1, 'model'))"
    );
    tokio::time::timeout(common::WAIT_BUDGET, async {
        while gw.scalar(&recorded) != 2 {
            tokio::time::sleep(Duration::from_millis(150)).await;
        }
    })
    .await
    .expect("the record keeps who was an AI");
    // Central says whose it was: the person's list has the match, the
    // opponent as the AI account it was, by its name.
    let list = crate::e2e_replays::list(gw.port, &home[0], "");
    assert_eq!(list["total"], 1, "{list}");
    let opponent = &list["games"][0]["seats"][1];
    assert_eq!(opponent["who"], "model", "{list}");
    assert_eq!(opponent["name"], stub_central::ranked::handle_of(2));
    assert_eq!(opponent["shared"], true, "an AI's hand is nobody's secret");
}

/// The deck both players of [`a_ranked_match`] registered, as each submits it.
const FORESTS: &str =
    r#"{"format":"standard","cards":["60 Forest"],"sideboard":[],"commanders":[]}"#;

/// A match of this gateway alone that nobody sat down to yet: the gateway, its
/// settings file, its agent, the match, and both players' dedicated bearers.
async fn a_ranked_match(
    stub: &stub_central::Stub,
    label: &str,
) -> (
    common::Gateway,
    stub_central::Settings,
    tokio::task::JoinHandle<()>,
    uuid::Uuid,
    [String; 2],
) {
    let log = [("RUST_LOG", "baylee_gateway=info".to_owned())];
    let (gw, settings) = stub_central::gateway_with(stub, label, &log);
    for key in [1, 2] {
        stub_central::linked(&gw, stub, key);
    }
    common::ranked::seed(&gw).await;
    let (agent, _) = common::attach_agent_recording(&gw).await;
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
    let bearers = [1, 2].map(|key| stub.game_bearer(gw.port, key, id));
    (gw, settings, agent, id, bearers)
}

/// A running ranked game of this gateway alone, both players seated and the
/// first question asked: the gateway, its settings file, the match, the game,
/// and both players' dedicated bearers.
pub(super) async fn a_ranked_game(
    stub: &stub_central::Stub,
    label: &str,
) -> (
    common::Gateway,
    stub_central::Settings,
    tokio::task::JoinHandle<()>,
    uuid::Uuid,
    String,
    [String; 2],
) {
    let (gw, settings, agent, id, bearers) = a_ranked_match(stub, label).await;
    let path = format!("/ranked/{id}/play");
    let claim = |seat: usize| common::http(gw.port, "POST", &path, Some(&bearers[seat]), FORESTS);
    assert_eq!(claim(0).0, 202);
    let (out, b) = claim(1);
    assert_eq!(out, 200, "{b}");
    let (out, a) = claim(0);
    assert_eq!(out, 200, "{a}");
    let game = common::json_field(&a, "game_id").to_owned();
    let mut first = common::dial_seat(gw.port, &game, common::json_field(&a, "seat_token")).await;
    let mut second = common::dial_seat(gw.port, &game, common::json_field(&b, "seat_token")).await;
    ready_and_asked(&mut first, &mut second).await;
    crate::e2e_restart::kept_soon(&gw, &game).await;
    (gw, settings, agent, id, game, bearers)
}

/// A ranked match goes on across a stop of its gateway: the players' old
/// sessions are gone with the process, and with a fresh one from Central each
/// is given back the same chair of the same game, which is then scored once.
#[tokio::test(flavor = "multi_thread")]
async fn a_ranked_match_goes_on_across_a_restart() {
    let stub = stub_central::Stub::serve(Duration::ZERO);
    let (gw, _settings, agent, id, game, old) = a_ranked_game(&stub, "ranked_restart").await;
    let mut gw = crate::e2e_restart::stopped(gw).await;
    agent.abort();
    gw.restart();
    stub.moved_to(gw.port);
    common::central_ready(gw.port);
    let (_agent, _) = common::attach_agent_recording(&gw).await;
    let path = format!("/ranked/{id}/play");
    let back = serde_json::json!({"game": game}).to_string();
    assert_eq!(
        common::http(gw.port, "POST", &path, Some(&old[0]), &back).0,
        401,
        "a session of the old process opens nothing"
    );
    ends_scored(&gw, &stub, id, &game).await;
    assert_eq!(gw.scalar("SELECT count(*) FROM running_game"), 0);
}

/// The words by which Central knows that a match's host has no such seat. They
/// are in its repository too: an answer that says it otherwise is not heard.
const NO_SEAT: &str = r#"{"error":"no matching ranked seat"}"#;

/// What a player who comes back to `game` is answered, as Central's relay asks.
fn comes_back(port: u16, id: uuid::Uuid, game: &str, bearer: &str) -> (u16, String) {
    let path = format!("/ranked/{id}/play");
    let body = serde_json::json!({"game": game}).to_string();
    common::http(port, "POST", &path, Some(bearer), &body)
}

/// Central ends a match whose only host says `403` to a player who comes back,
/// so that is said only once the game is over: a gateway that kept it says
/// `503` until it is the ranked host again, and then gives the chair, also
/// while the game still waits for its engine.
#[tokio::test(flavor = "multi_thread")]
async fn a_returning_player_is_told_there_is_no_seat_only_once_the_game_is_over() {
    use sea_orm::ConnectionTrait as _;
    let stub = stub_central::Stub::serve(Duration::ZERO);
    let (gw, _settings, agent, id, game, _) = a_ranked_game(&stub, "ranked_comes_back").await;
    let mut gw = crate::e2e_restart::stopped(gw).await;
    agent.abort();
    // The last process's lock is not gone yet when the next one starts.
    let mut one = sea_orm::ConnectOptions::new(gw.database_url());
    one.max_connections(1);
    let lock = sea_orm::Database::connect(one).await.expect("a session");
    lock.execute_unprepared(
        "SELECT pg_advisory_lock(hashtext(current_database()), \
         hashtext(current_schema() || '/baylee/ranked/v1'))",
    )
    .await
    .expect("the lock");
    gw.restart();
    stub.moved_to(gw.port);
    common::central_ready(gw.port);
    let bearers = [1, 2].map(|key| stub.game_bearer(gw.port, key, id));
    let back = |seat: usize| comes_back(gw.port, id, &game, &bearers[seat]);

    // Right after the start.
    for seat in [0, 1] {
        let (out, said) = back(seat);
        assert_eq!(out, 503, "{said}");
    }
    lock.close().await.expect("the lock is let go");
    // While it is on its way back: no agent is here, so no engine plays it.
    for seat in [0, 1] {
        tokio::time::timeout(common::WAIT_BUDGET, async {
            loop {
                let (out, said) = back(seat);
                if out == 200 {
                    assert_eq!(common::json_field(&said, "game_id"), game);
                    return;
                }
                assert_eq!(out, 503, "{said}");
                tokio::time::sleep(Duration::from_millis(500)).await;
            }
        })
        .await
        .unwrap_or_else(|_| panic!("no chair: {}", gw.logs()));
    }
    let health: serde_json::Value =
        serde_json::from_str(&common::http(gw.port, "GET", "/health", None, "").1).expect("json");
    assert_eq!(health["agents"]["connected"], 0, "{health}");
    // Afterwards, to the end; then there is no seat any more.
    let (_agent, _) = common::attach_agent_recording(&gw).await;
    ends_scored(&gw, &stub, id, &game).await;
    for seat in [0, 1] {
        assert_eq!(back(seat), (403, NO_SEAT.to_owned()));
    }
}

/// Waits for the game Central was told of.
async fn started(stub: &stub_central::Stub) -> String {
    tokio::time::timeout(common::WAIT_BUDGET, async {
        loop {
            if let Some(game) = stub.ranked_game() {
                return game.to_string();
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    })
    .await
    .expect("the match is started")
}

/// Central knows a game before its host's lobby does. A player who comes back
/// in between waits for it.
#[tokio::test(flavor = "multi_thread")]
async fn a_player_who_comes_back_while_the_game_starts_gets_the_chair() {
    let stub = stub_central::Stub::serve(Duration::ZERO);
    let (gw, _settings, _agent, id, bearers) = a_ranked_match(&stub, "ranked_starting").await;
    stub.ranked_start_takes(Duration::from_secs(5));
    let path = format!("/ranked/{id}/play");
    let first = common::http(gw.port, "POST", &path, Some(&bearers[0]), FORESTS);
    assert_eq!(first.0, 202, "{}", first.1);
    let (port, bearer) = (gw.port, bearers[1].clone());
    let second =
        std::thread::spawn(move || common::http(port, "POST", &path, Some(&bearer), FORESTS));
    let game = started(&stub).await;
    assert_eq!(
        gw.scalar("SELECT count(*) FROM ranked_run WHERE launched"),
        0
    );
    let (out, said) = comes_back(gw.port, id, &game, &bearers[0]);
    assert_eq!(out, 200, "{said}");
    assert_eq!(common::json_field(&said, "game_id"), game);
    assert_eq!(second.join().expect("an answer").0, 200);
}

/// A gateway that died while the match was started has a game Central knows
/// and nobody ever saw. It is not gone: decks submitted again begin it, and
/// without them it is given back after 90 seconds.
#[tokio::test(flavor = "multi_thread")]
async fn a_start_that_was_cut_off_is_no_lost_seat() {
    let stub = stub_central::Stub::serve(Duration::ZERO);
    let (mut gw, _settings, agent, id, bearers) = a_ranked_match(&stub, "ranked_cut_off").await;
    stub.ranked_start_takes(Duration::from_secs(5));
    let path = format!("/ranked/{id}/play");
    let first = common::http(gw.port, "POST", &path, Some(&bearers[0]), FORESTS);
    assert_eq!(first.0, 202, "{}", first.1);
    let (port, bearer, to) = (gw.port, bearers[1].clone(), path.clone());
    let unanswered =
        std::thread::spawn(move || common::http(port, "POST", &to, Some(&bearer), FORESTS));
    let game = started(&stub).await;
    gw.crash();
    agent.abort();
    let _ = unanswered.join();
    stub.ranked_start_takes(Duration::ZERO);

    gw.restart();
    stub.moved_to(gw.port);
    common::central_ready(gw.port);
    let (_agent, _) = common::attach_agent_recording(&gw).await;
    let bearers = [1, 2].map(|key| stub.game_bearer(gw.port, key, id));
    let (out, said) = comes_back(gw.port, id, &game, &bearers[0]);
    assert_eq!(out, 503, "{said}");
    let mut last = (0, String::new());
    for _ in 0..40 {
        last = common::http(gw.port, "POST", &path, Some(&bearers[0]), FORESTS);
        if last.0 != 503 {
            break;
        }
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
    assert_eq!(last.0, 202, "{}", last.1);
    let (out, said) = common::http(gw.port, "POST", &path, Some(&bearers[1]), FORESTS);
    assert_eq!(out, 200, "{said}");
    assert_eq!(common::json_field(&said, "game_id"), game);
    assert_eq!(comes_back(gw.port, id, &game, &bearers[0]).0, 200);
}

/// A database that was only restarted ends no ranked match: the gateway is the
/// ranked host again as soon as it has its lock back, and the game never
/// stopped.
#[tokio::test(flavor = "multi_thread")]
async fn a_ranked_match_outlives_a_lost_database_connection() {
    let stub = stub_central::Stub::serve(Duration::ZERO);
    let (gw, _settings, _agent, id, game, _) = a_ranked_game(&stub, "ranked_lock").await;
    let ended = gw.scalar(
        "SELECT count(pg_terminate_backend(pid)) FROM pg_locks WHERE locktype = 'advisory' \
         AND objid::bigint = hashtext(current_schema() || '/baylee/ranked/v1')::bigint \
         & 4294967295",
    );
    assert_eq!(ended, 1, "one connection makes this the ranked host");
    ends_scored(&gw, &stub, id, &game).await;
}

/// Both players are given their chairs of `game` back, one gives up, and the
/// match is scored once.
async fn ends_scored(gw: &common::Gateway, stub: &stub_central::Stub, id: uuid::Uuid, game: &str) {
    let [mut first, mut second] = chairs_again(gw, stub, id, game).await;
    ready_and_asked(&mut first, &mut second).await;
    one_concedes(gw, stub, &mut first).await;
}

/// The same chairs of `game` for the same two players, with new sessions.
pub(super) async fn chairs_again(
    gw: &common::Gateway,
    stub: &stub_central::Stub,
    id: uuid::Uuid,
    game: &str,
) -> [common::Socket; 2] {
    let path = format!("/ranked/{id}/play");
    let back = serde_json::json!({"game": game}).to_string();
    let mut seats = Vec::new();
    for key in [1, 2] {
        let bearer = stub.game_bearer(gw.port, key, id);
        let grant = tokio::time::timeout(common::WAIT_BUDGET, async {
            loop {
                // Refused until this gateway is the ranked host again.
                let (out, grant) = common::http(gw.port, "POST", &path, Some(&bearer), &back);
                if out == 200 {
                    return grant;
                }
                assert_eq!(out, 503, "{grant}");
                tokio::time::sleep(common::WAIT_STEP).await;
            }
        })
        .await
        .unwrap_or_else(|_| panic!("no chair: {}", gw.logs()));
        assert_eq!(common::json_field(&grant, "game_id"), game);
        let token = common::json_field(&grant, "seat_token");
        seats.push(common::dial_seat(gw.port, game, token).await);
    }
    seats.try_into().unwrap_or_else(|_| panic!("two seats"))
}

/// The first player gives the match up, which is scored once.
pub(super) async fn one_concedes(
    gw: &common::Gateway,
    stub: &stub_central::Stub,
    first: &mut common::Socket,
) {
    assert_eq!(
        gw.scalar("SELECT count(*) FROM ranked_run WHERE launched"),
        1
    );
    concede(first).await;
    tokio::time::timeout(Duration::from_secs(40), async {
        while stub.ranked_result().is_none() || gw.scalar("SELECT count(*) FROM ranked_run") != 0 {
            tokio::time::sleep(Duration::from_millis(150)).await;
        }
    })
    .await
    .expect("the match is scored");
    assert_eq!(stub.ranked_result(), Some((Outcome::SecondWins, 2)));
    assert_eq!(stub.ranked_voided(), None);
}

/// A ranked match an older release's engine began goes on on exactly that
/// engine after an update, from its record.
#[tokio::test(flavor = "multi_thread")]
async fn a_ranked_match_goes_on_on_the_engine_it_began_on() {
    use crate::e2e_restart as restart;
    let stub = stub_central::Stub::serve(Duration::ZERO);
    let (gw, _settings, agent, _, game, _) = a_ranked_game(&stub, "ranked_older").await;
    let mut gw = restart::stopped(gw).await;
    agent.abort();
    let mut older = restart::older_build();
    older.variant = baylee_protocol::execution::Variant::StandardLoops;
    let preset = restart::as_if_older_played(&gw, &game, &older);
    gw.restart();
    stub.moved_to(gw.port);
    let (agent, mut orders) = restart::an_agent_keeping(&gw, &older).await;
    let start = restart::ordered(&mut orders).await;
    assert_eq!(start.game_id, game);
    assert_eq!(start.execution, older.to_metadata());
    let mut engine =
        restart::older_engine_attached(&start, &older, baylee_protocol::RESUMING_RANKED_LINK).await;
    let Some(Msg::GameSetup(setup)) = common::next_msg(&mut engine).await else {
        panic!("the older engine is set up");
    };
    assert!(
        !setup.resume_record.is_empty(),
        "it goes on from its record"
    );
    assert_eq!(String::from_utf8(setup.preset_json).unwrap(), preset);
    agent.abort();
}

/// Waits until Central is given the match back without a result, and nothing
/// is left of it here.
pub(super) async fn given_back(stub: &stub_central::Stub, gw: &common::Gateway) {
    tokio::time::timeout(Duration::from_secs(30), async {
        while stub.ranked_voided().is_none() || gw.scalar("SELECT count(*) FROM ranked_run") != 0 {
            tokio::time::sleep(Duration::from_millis(150)).await;
        }
    })
    .await
    .unwrap_or_else(|_| panic!("the match is not given back: {}", gw.logs()));
    assert_eq!(stub.ranked_voided(), Some(0), "no result was made up");
    assert_eq!(stub.ranked_result(), None);
}

/// A match whose record is gone is not begun anew after a restart. Its players
/// are free again within seconds. One whose engine is gone is in
/// `e2e_supervised`.
#[tokio::test(flavor = "multi_thread")]
async fn a_ranked_match_without_its_record_is_given_back_at_once() {
    let stub = stub_central::Stub::serve(Duration::ZERO);
    let (gw, _settings, agent, id, game, _) = a_ranked_game(&stub, "ranked_no_record").await;
    let mut gw = crate::e2e_restart::stopped(gw).await;
    agent.abort();
    gw.sql(&format!(
        "DELETE FROM game_record_chunk WHERE game_id = '{game}'"
    ));
    gw.restart();
    stub.moved_to(gw.port);
    let (_agent, _) = common::attach_agent_recording(&gw).await;
    given_back(&stub, &gw).await;
    let bearer = stub.game_bearer(gw.port, 1, id);
    let gone = comes_back(gw.port, id, &game, &bearer);
    assert_eq!(gone, (403, NO_SEAT.to_owned()));
}

/// How long a seat is told it has to answer, from its opening payload.
async fn told_limit(socket: &mut common::Socket) -> Option<u32> {
    tokio::time::timeout(common::WAIT_BUDGET, async {
        loop {
            let msg = common::next_msg(socket)
                .await
                .expect("the seat socket closed");
            if let Msg::GameStatic(msg) = msg {
                let statics: baylee_view::GameStatic =
                    baylee_core::wire::decode(&msg.statics).expect("static json");
                return statics.decision_secs;
            }
        }
    })
    .await
    .expect("a seat is told its table")
}

fn assert_scoped_access(port: u16, scoped: &str, home: &str) {
    for path in ["/me", "/decks", "/lobby/games"] {
        assert_eq!(common::http(port, "GET", path, Some(scoped), "").0, 401);
    }
    assert_eq!(
        common::http(port, "POST", "/auth/session/renew", Some(scoped), "{}").0,
        401
    );
    let other = format!("/ranked/{}/play", uuid::Uuid::now_v7());
    assert_eq!(
        common::http(
            port,
            "POST",
            &other,
            Some(scoped),
            r#"{"game":"019afcb6-1234-7001-8421-000000000000"}"#
        )
        .0,
        401
    );
    assert_eq!(common::http(port, "GET", "/me", Some(home), "").0, 200);
}

pub(crate) async fn depart_lobby_and_concede(
    port: u16,
    home: &str,
    first: &mut common::Socket,
    second: &mut common::Socket,
) {
    ready_and_asked(first, second).await;
    assert_eq!(
        common::http(port, "POST", "/lobby/depart", Some(home), "").0,
        204,
        "leaving the home lobby must preserve the second ranked seat"
    );
    concede(first).await;
}

/// Both tables are open, and the first player is asked something.
/// Both have drawn the table; what the first is asked.
pub(super) async fn ready_and_asked(
    first: &mut common::Socket,
    second: &mut common::Socket,
) -> Vec<u8> {
    for socket in [&mut *first, second] {
        common::send(
            socket,
            &Envelope {
                msg: Some(Msg::SeatReady(v1::SeatReady {})),
            },
        )
        .await;
    }
    tokio::time::timeout(common::WAIT_BUDGET, async {
        while let Some(msg) = common::next_msg(first).await {
            if let Msg::ChoiceRequest(asked) = msg {
                return asked.pending;
            }
        }
        panic!("ranked seat closed before first decision");
    })
    .await
    .unwrap()
}

pub(super) async fn concede(seat: &mut common::Socket) {
    common::send(
        seat,
        &Envelope {
            msg: Some(Msg::PlayerAction(v1::PlayerActionMsg {
                game_id: String::new(),
                seat_token: String::new(),
                action: baylee_core::wire::encode(&baylee_engine::choice::PlayerAction::Concede),
            })),
        },
    )
    .await;
}

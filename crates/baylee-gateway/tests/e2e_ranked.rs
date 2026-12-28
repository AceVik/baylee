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

/// A running ranked game of this gateway alone, both players seated and the
/// first question asked: the gateway, its settings file, the match, the game,
/// and both players' dedicated bearers.
async fn a_ranked_game(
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
    let body = serde_json::json!({"format":"standard","cards":["60 Forest"],"sideboard":[],"commanders":[]}).to_string();
    let path = format!("/ranked/{id}/play");
    let claim = |seat: usize| common::http(gw.port, "POST", &path, Some(&bearers[seat]), &body);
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
    let [first, second] = &mut seats[..] else {
        panic!("two seats");
    };
    ready_and_asked(first, second).await;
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

/// How long a seat is told it has to answer, from its opening payload.
/// Starts `gw` again after `broken` was done to it, with an agent of this
/// build alone, and waits until Central is given the match back without a
/// result: the seconds from the start, and nothing is left of the match here.
async fn given_back_after(
    stub: &stub_central::Stub,
    mut gw: common::Gateway,
    broken: impl FnOnce(&common::Gateway),
) -> u64 {
    broken(&gw);
    gw.restart();
    stub.moved_to(gw.port);
    let since = std::time::Instant::now();
    let (_agent, _) = common::attach_agent_recording(&gw).await;
    tokio::time::timeout(Duration::from_secs(70), async {
        while stub.ranked_voided().is_none() || gw.scalar("SELECT count(*) FROM ranked_run") != 0 {
            tokio::time::sleep(Duration::from_millis(150)).await;
        }
    })
    .await
    .unwrap_or_else(|_| panic!("the match is never given back: {}", gw.logs()));
    assert_eq!(stub.ranked_voided(), Some(0), "no result was made up");
    assert_eq!(stub.ranked_result(), None);
    since.elapsed().as_secs()
}

/// A match whose record is gone is not begun anew after a restart. Its players
/// are free again within seconds.
#[tokio::test(flavor = "multi_thread")]
async fn a_ranked_match_without_its_record_is_given_back_at_once() {
    let stub = stub_central::Stub::serve(Duration::ZERO);
    let (gw, _settings, agent, _, game, _) = a_ranked_game(&stub, "ranked_no_record").await;
    let gw = crate::e2e_restart::stopped(gw).await;
    agent.abort();
    let took = given_back_after(&stub, gw, |gw| {
        gw.sql(&format!(
            "DELETE FROM game_record_chunk WHERE game_id = '{game}'"
        ));
    })
    .await;
    assert!(took < 30, "after {took} seconds");
}

/// A match whose engine the update did not keep is given back as soon as it is
/// clear that no agent has it, not after the five minutes any game waits.
#[tokio::test(flavor = "multi_thread")]
async fn a_ranked_match_without_its_engine_is_given_back_soon() {
    use crate::e2e_restart as restart;
    let stub = stub_central::Stub::serve(Duration::ZERO);
    let (gw, _settings, agent, _, game, _) = a_ranked_game(&stub, "ranked_no_engine").await;
    let gw = restart::stopped(gw).await;
    agent.abort();
    let mut older = restart::older_build();
    older.variant = baylee_protocol::execution::Variant::StandardLoops;
    let took = given_back_after(&stub, gw, |gw| {
        restart::as_if_older_played(gw, &game, &older);
    })
    .await;
    assert!(
        took >= 35,
        "another agent may have it: after {took} seconds"
    );
}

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
async fn ready_and_asked(first: &mut common::Socket, second: &mut common::Socket) {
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
            if matches!(msg, Msg::ChoiceRequest(_)) {
                return;
            }
        }
        panic!("ranked seat closed before first decision");
    })
    .await
    .unwrap();
}

async fn concede(seat: &mut common::Socket) {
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

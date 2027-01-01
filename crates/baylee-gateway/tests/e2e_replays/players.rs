//! A visitor gets the same public table whether or not its players share.
use super::*;
use crate::stub_central::{self, Stub};
use baylee_client_core::replay::library::{PlayerReplays, ReplayParticipant, ReplayResult};
use std::time::Duration;
use uuid::Uuid;

pub(super) mod whole;

const PATH: &str = "/players/Rival1%231001/replays";

fn fixture(label: &str) -> (Gateway, Stub, stub_central::Settings, [String; 3]) {
    let stub = Stub::serve(Duration::ZERO);
    let (gw, settings) =
        stub_central::gateway_with(&stub, label, &[("BAYLEE_AUTH_MODE", "mixed".into())]);
    let tokens = [1, 2, 3].map(|key| {
        let token = stub_central::linked(&gw, &stub, key);
        gw.sql(&format!(
            "UPDATE account SET tag={},display_name='Rival{key}'
             WHERE id=(SELECT account_id FROM central_account_link WHERE central_id='{}')",
            4096 + u32::from(key),
            stub.account(key)
        ));
        token
    });
    stub.publish(&[1]);
    (gw, stub, settings, tokens)
}

fn page(gw: &Gateway, reader: &str, query: &str) -> PlayerReplays {
    let (status, body) = http(gw.port, "GET", &format!("{PATH}{query}"), Some(reader), "");
    assert_eq!(status, 200, "{body}");
    for private in [
        "colours",
        "commander",
        "shared",
        "account",
        "started_at",
        "ended_at",
        "deck",
    ] {
        assert!(!body.contains(private), "{body}");
    }
    serde_json::from_str(&body).unwrap()
}

fn watch(gw: &Gateway, reader: &str, game: &str) -> Tape {
    let (status, _, bytes) = http_raw(
        gw.port,
        "POST",
        &format!("{PATH}/{game}/tape"),
        Some(reader),
        "",
    );
    assert_eq!(status, 200, "{}", String::from_utf8_lossy(&bytes));
    let tape = read_tape(&bytes);
    assert_eq!(tape.header.perspective, tape::Perspective::Public);
    // The optional own flag masks a seat view. Public has no drawn
    // seat and leaves that flag at its wire default.
    assert!(tape.header.hands.is_empty());
    assert_eq!(tape.header.seat, 0);
    assert_eq!(tape.stop.stop, StopKind::End);
    assert_eq!(tape.overs, 1);
    assert!(!tape.views.is_empty());
    for v in tape.spectator_views() {
        assert!(v.hand.is_empty() && v.looking_at.is_empty());
        assert!(v.shared_hands.is_empty() && v.controlled_hands.is_empty());
        assert!(v.my_role.is_none() && v.policy_acts.is_empty());
    }
    tape
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_visitor_sees_only_public_names_and_sharing_changes_no_byte() {
    let (gw, stub, _settings, [a, b, c]) = fixture("public_tape");
    let _agent = attach_agent(&gw).await;
    let game = two_humans_to_the_end(&gw, &a, &b).await;
    let first = page(&gw, &c, "");
    let row = &first.games[0];
    assert_eq!(row.game, game);
    assert_eq!((row.seat, row.result), (0, ReplayResult::Lost));
    assert_eq!(row.game_type, "Duel");
    assert_eq!(row.elo_change, None);
    assert_eq!(row.seats[0].name.as_deref(), Some("Rival1#1001"));
    assert_eq!(row.seats[1].name, None);
    let initial = watch(&gw, &c, &game);
    let client =
        baylee_account::GatewayHttp::development(&format!("http://127.0.0.1:{}", gw.port)).unwrap();
    let who = "Rival1#1001";
    let id = Uuid::parse_str(&game).unwrap();
    assert_eq!(
        client.player_replays(&c, who, None, 20).unwrap().as_ref(),
        Some(&first)
    );
    let bytes = client.player_replay_tape(&c, who, id).unwrap().unwrap();
    assert_eq!(read_tape(&bytes).raw, initial.raw);
    assert!(!initial.raw.contains("Rival2"));
    assert!(
        initial
            .statics
            .iter()
            .all(|s| s.seats[1].display_name == "Player")
    );
    for token in [&a, &b] {
        set_shared(gw.port, token, &game, false);
        assert_eq!(watch(&gw, &c, &game).raw, initial.raw);
    }
    let path = format!("{PATH}/{game}/tape");
    for extra in [SEAT, r#"{"perspective":"all_hands"}"#, r#"{"seat":0}"#] {
        assert_eq!(http(gw.port, "POST", &path, Some(&c), extra).0, 400);
    }
    stub.publish(&[1, 2]);
    assert!(watch(&gw, &c, &game).raw.contains("Rival2#1002"));
    assert_eq!(
        page(&gw, &c, "").games[0].seats[1].name.as_deref(),
        Some("Rival2#1002")
    );
    // The first fresh check still sees the public owner. Delivery must
    // recheck after the job and discard the result.
    stub.withdraw_after_read(1);
    let hidden = http(gw.port, "POST", &path, Some(&c), "");
    assert_eq!(hidden.0, 404);
    assert_eq!(client.player_replays(&c, who, None, 20).unwrap(), None);
    assert_eq!(client.player_replay_tape(&c, who, id).unwrap(), None);
    let missing = format!("/players/Rival2%231002/replays/{}/tape", Uuid::now_v7());
    for (method, route) in [
        ("GET", PATH),
        ("GET", "/players/Missing%231234/replays"),
        ("POST", &missing),
        ("POST", &path),
    ] {
        let start = std::time::Instant::now();
        assert_eq!(http(gw.port, method, route, Some(&c), ""), hidden);
        assert!(start.elapsed() >= Duration::from_millis(240));
    }
}

#[test]
fn neither_guests_nor_anonymous_readers_can_ask() {
    let (gw, _stub, _settings, _) = fixture("public_guest");
    let (status, answer) = http(gw.port, "POST", "/auth/guest", None, "{}");
    assert_eq!(status, 200, "{answer}");
    let guest = json_field(&answer, "token");
    let tape = format!("{PATH}/{}/tape", Uuid::now_v7());
    for (method, path) in [("GET", PATH), ("POST", &tape)] {
        assert_eq!(http(gw.port, method, path, None, "").0, 401);
        assert_eq!(http(gw.port, method, path, Some(guest), "").0, 403);
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn list_and_tape_require_the_same_complete_ordinary_ending_and_cutoff() {
    let (gw, _stub, _settings, [a, b, c]) = fixture("public_filter");
    let _agent = attach_agent(&gw).await;
    let game = two_humans_to_the_end(&gw, &a, &b).await;
    let path = format!("{PATH}/{game}/tape");
    let absent = http(
        gw.port,
        "GET",
        "/players/Nobody%23abcd/replays",
        Some(&c),
        "",
    );
    assert_eq!(absent.0, 404);
    for condition in [
        "complete=false",
        "ended_at=NULL",
        "winners=NULL",
        &format!("end_reason='{}'", baylee_protocol::CLOSED_BY_ADMIN),
        "end_reason='report'",
        "allow_spectators=false",
        "kind='draft'",
        "kind='challenge'",
        "kind='ranked'",
        "started_at=(SELECT at - interval '1 second' FROM player_replay_cutoff)",
    ] {
        gw.sql(&format!(
            "UPDATE game_record SET {condition} WHERE game_id='{game}'"
        ));
        assert_eq!(
            http(gw.port, "GET", PATH, Some(&c), ""),
            absent,
            "{condition}"
        );
        assert_eq!(
            http(gw.port, "POST", &path, Some(&c), ""),
            absent,
            "{condition}"
        );
        gw.sql(&format!("UPDATE game_record SET complete=true,ended_at=now(),winners=ARRAY[1]::smallint[],
            end_reason='Conceded',allow_spectators=true,kind='room',started_at=(SELECT at FROM player_replay_cutoff)
            WHERE game_id='{game}'"));
    }
    gw.sql("UPDATE game_record SET bytes=8388609");
    assert!(!page(&gw, &c, "").games[0].watchable);
    assert_eq!(http(gw.port, "POST", &path, Some(&c), "").0, 413);
    gw.sql("DELETE FROM player_replay");
    assert_eq!(http(gw.port, "GET", PATH, Some(&c), ""), absent);
    assert_eq!(http(gw.port, "POST", &path, Some(&c), ""), absent);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn live_lobby_state_vetoes_even_a_complete_row() {
    let (gw, _stub, _settings, [a, b, c]) = fixture("public_live");
    let _agent = attach_agent(&gw).await;
    let (game, _, _) = start_two_seats(gw.port, &a, &b);
    // The engine has not sent a piece yet. Simulate a final piece
    // reaching the store before the lobby has heard the ending.
    gw.sql(&format!(
        "INSERT INTO game_record (game_id,kind,complete,ended_at,winners,end_reason,allow_spectators)
         VALUES ('{game}','room',true,now(),ARRAY[0]::smallint[],'Conceded',true)"
    ));
    gw.sql(&format!(
        "INSERT INTO game_record_seat (game_id,seat,account_id,seated)
         SELECT '{game}',tag-4097,id,'person' FROM account WHERE tag IN (4097,4098)"
    ));
    gw.sql(&format!(
        "INSERT INTO player_replay VALUES ('{game}','Duel',ARRAY[]::text[])"
    ));
    let absent = http(gw.port, "GET", PATH, Some(&c), "");
    assert_eq!(absent.0, 404);
    assert_eq!(
        http(
            gw.port,
            "POST",
            &format!("{PATH}/{game}/tape"),
            Some(&c),
            ""
        ),
        absent
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_locked_room_even_with_watchers_and_a_room_without_watchers_stay_out() {
    let (gw, _stub, _settings, [a, b, c]) = fixture("public_room");
    let _agent = attach_agent(&gw).await;
    for (lock, watchers) in [("test", true), ("", false)] {
        let room = room_with_two_seats(gw.port, &a, &b, lock, Some(watchers));
        let game = finish_two_seats(&gw, room).await;
        assert_eq!(gw.scalar("SELECT count(*) FROM player_replay"), 0);
        assert_eq!(http(gw.port, "GET", PATH, Some(&c), "").0, 404);
        assert_eq!(
            http(
                gw.port,
                "POST",
                &format!("{PATH}/{game}/tape"),
                Some(&c),
                ""
            )
            .0,
            404
        );
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn pages_break_ties_by_game_and_the_seated_and_visitor_jobs_share_one_budget() {
    let (gw, _stub, _settings, [a, b, c]) = fixture("public_page");
    let _agent = attach_agent(&gw).await;
    let older = two_humans_to_the_end(&gw, &a, &b).await;
    let newer = two_humans_to_the_end(&gw, &a, &b).await;
    // The local tag may differ from the public one. The account which
    // now holds that local tag must never inherit these games.
    gw.sql("UPDATE account SET tag=30000 WHERE tag=4097");
    gw.sql("UPDATE account SET tag=4097 WHERE tag=4098");
    assert_eq!(
        http(
            gw.port,
            "GET",
            "/players/Rival2%231001/replays",
            Some(&c),
            ""
        )
        .0,
        404
    );
    gw.sql(&format!("UPDATE game_record SET format='do not publish',winners=ARRAY[]::smallint[] WHERE game_id='{older}'"));
    gw.sql("UPDATE game_record SET ended_at=now()");
    let first = page(&gw, &c, "?limit=1");
    assert_eq!(first.games.len(), 1);
    assert_eq!(first.next.as_ref(), Some(&newer));
    let second = page(&gw, &c, &format!("?after={newer}"));
    assert_eq!(second.games.len(), 1);
    assert_eq!(second.games[0].game, older);
    assert_eq!(second.games[0].result, ReplayResult::Draw);
    assert!(second.games[0].format.is_none());
    assert_eq!(second.next, None);
    // One recording that cannot be shown ends neither its page nor the list.
    gw.sql(&format!(
        "UPDATE game_record SET bytes=-1 WHERE game_id='{newer}'"
    ));
    let first = page(&gw, &c, "?limit=1");
    assert!(first.games.is_empty());
    assert_eq!(first.next.as_ref(), Some(&newer));
    let whole = page(&gw, &c, "");
    assert_eq!(whole.games.len(), 1);
    assert_eq!(whole.games[0].game, older);
    gw.sql("UPDATE game_record SET bytes=1000");
    let unknown = format!("{PATH}?after={}", Uuid::now_v7());
    assert_eq!(http(gw.port, "GET", &unknown, Some(&c), "").0, 404);
    for _ in 0..5 {
        watch(&gw, &a, &newer);
    }
    tape_of(gw.port, &a, &older, SEAT);
    assert_eq!(
        http(
            gw.port,
            "POST",
            &format!("{PATH}/{newer}/tape"),
            Some(&a),
            ""
        )
        .0,
        429
    );
    assert_eq!(ask_tape(gw.port, &a, &newer, SEAT).0, 429);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_ranked_chair_needs_central_and_an_unlinked_ranked_record() {
    let (gw, stub, _settings, [a, b, c]) = fixture("public_ranked");
    let _agent = attach_agent(&gw).await;
    let game = two_humans_to_the_end(&gw, &a, &b).await;
    gw.sql("UPDATE game_record SET kind='ranked', allow_spectators=false");
    let get = || http(gw.port, "GET", PATH, Some(&c), "").0;
    assert_eq!(get(), 404);
    stub.name_finished(Uuid::parse_str(&game).unwrap(), [2, 1]);
    assert_eq!(get(), 404, "a linked record cannot be claimed");
    gw.sql("UPDATE game_record_seat SET account_id=NULL");
    for invalid in ["turn=NULL", "winners=ARRAY[0]::smallint[]"] {
        gw.sql(&format!("UPDATE game_record SET {invalid}"));
        assert_eq!(get(), 404, "{invalid}");
        assert_eq!(
            http(
                gw.port,
                "POST",
                &format!("{PATH}/{game}/tape"),
                Some(&c),
                ""
            )
            .0,
            404
        );
        gw.sql("UPDATE game_record SET turn=1,winners=ARRAY[1]::smallint[]");
    }
    let row = &page(&gw, &c, "").games[0];
    assert_eq!(
        (row.elo_change, row.seat, row.result),
        (Some(12), 1, ReplayResult::Won)
    );
    assert_eq!(row.format.as_deref(), Some("standard"));
    assert_eq!(row.seats[0].name, None);
    assert!(!watch(&gw, &c, &game).raw.contains("Rival2"));
    stub.ranked_ai(0);
    let ai = &page(&gw, &c, "").games[0].seats[0];
    assert_eq!(ai.who, ReplayParticipant::Model);
    assert_eq!(ai.name.as_deref(), Some("Rival2#1002"));
    stub.publish(&[]);
    assert_eq!(get(), 404);
    assert_eq!(
        http(
            gw.port,
            "POST",
            &format!("{PATH}/{game}/tape"),
            Some(&c),
            ""
        )
        .0,
        404
    );
}

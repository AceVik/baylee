//! An entire draft on the authenticated routes, then the ordinary engine
//! and both seat sockets. Neither player owns a constructed deck.

use crate::common::{self, http, login};
use baylee_cards::draft::{DraftLobby, DraftSets, DraftStandings, MatchResult, ProductKind};
use baylee_core::{generated::index::FOREST, preset::SeatController};
use baylee_protocol::v1::{self, Envelope, envelope::Msg};
use serde_json::{Value, json};

const PATH: &str = "/lobby/draft";

/// What a gateway answers while nobody drafts.
fn no_draft() -> DraftLobby {
    DraftLobby {
        doors: true,
        ..DraftLobby::default()
    }
}

fn request(port: u16, token: &str, body: &Value) -> DraftLobby {
    let (status, response) = if body.is_null() {
        http(port, "GET", PATH, Some(token), "")
    } else {
        http(port, "POST", PATH, Some(token), &body.to_string())
    };
    assert_eq!(status, 200, "{response}");
    serde_json::from_str(&response).expect("a draft projection")
}

#[tokio::test]
async fn a_private_draft_launches_the_registered_decks_for_the_two_confirmed_players() {
    let gateway = common::spawn_gateway("draft");
    let port = gateway.port;
    assert_eq!(http(port, "GET", PATH, None, "").0, 401);
    let ada = login(port, "draft-ada", "Ada");
    let bo = login(port, "draft-bo", "Bo");
    let stranger = login(port, "draft-stranger", "Observer");
    let create =
        json!({"Create":{"name":"Friday","seats":2,"source":{"Cube":{"cards":["90 Forest"]}}}});
    let id = request(port, &ada, &create).current.unwrap().room.id;
    assert_eq!(request(port, &bo, &Value::Null).rooms[0].id, id);
    request(port, &bo, &json!({"Join":{"id":id}}));
    request(port, &ada, &json!({"Start":{"id":id}}));
    assert_eq!(request(port, &stranger, &Value::Null), no_draft());
    for round in 1..=3 {
        for pick in 1..=15 {
            let action =
                json!({"Act":{"id":id,"action":{"Pick":{"round":round,"pick":pick,"index":0}}}});
            if (round, pick) == (1, 1) {
                assert_eq!(
                    http(port, "POST", PATH, Some(&stranger), &action.to_string()).0,
                    404
                );
            }
            request(port, &ada, &action);
            if (round, pick) == (1, 1) {
                let mine = request(port, &ada, &Value::Null)
                    .current
                    .unwrap()
                    .view
                    .unwrap();
                let theirs = request(port, &bo, &Value::Null)
                    .current
                    .unwrap()
                    .view
                    .unwrap();
                assert_eq!(mine.pool, [FOREST]);
                assert!(mine.pack.is_empty());
                assert!(theirs.pool.is_empty());
                assert_eq!(theirs.pack.len(), 15);
            }
            request(port, &bo, &action);
        }
    }
    let submit = json!({"Act":{"id":id,"action":{"Submit":{"main":vec![FOREST;40]}}}});
    request(port, &ada, &submit);
    request(port, &bo, &submit);
    let play = json!({"Play":{"id":id,"round":1}});
    assert!(request(port, &ada, &play).current.unwrap().waiting);
    // Capacity refusal does not consume the pairing or leave a running seat.
    assert_eq!(
        http(port, "POST", PATH, Some(&bo), &play.to_string()).0,
        503
    );
    let (_agent, mut presets) = common::attach_agent_watching(&gateway).await;
    let game = request(port, &bo, &play).current.unwrap().game_id.unwrap();
    assert_eq!(
        request(port, &ada, &Value::Null)
            .current
            .unwrap()
            .game_id
            .as_ref(),
        Some(&game)
    );
    let preset = tokio::time::timeout(common::WAIT_BUDGET, presets.recv())
        .await
        .expect("engine start")
        .expect("preset");
    assert_eq!(preset.seats.len(), 2);
    for seat in preset.seats {
        assert_eq!(seat.controller, SeatController::Open);
        assert_eq!(seat.deck.len(), 40);
        assert_eq!(seat.sideboard.len(), 5);
        assert!(
            seat.deck
                .iter()
                .chain(&seat.sideboard)
                .all(|c| c.card == FOREST)
        );
    }
    connect_players(port, &game, [&ada, &bo], &stranger).await;
}

async fn connect_players(port: u16, game: &str, players: [&str; 2], stranger: &str) {
    let claim = |account| {
        http(
            port,
            "POST",
            &format!("/lobby/games/{game}/seat"),
            Some(account),
            "",
        )
    };
    assert_eq!(claim(stranger).0, 403);
    let mut sockets = vec![];
    for account in players {
        let (status, body) = claim(account);
        assert_eq!(status, 200);
        let token = common::json_field(&body, "seat_token");
        sockets.push(common::dial_seat(port, game, token).await);
    }
    for ws in &mut sockets {
        let frame = tokio::time::timeout(common::WAIT_BUDGET, common::next_msg(ws))
            .await
            .expect("opening");
        assert!(matches!(frame, Some(Msg::GameStatic(_))));
    }
}

/// Concede the game this account was paired in, and wait until the pod knows.
async fn lose(port: u16, token: &str, id: &str, round: usize) -> DraftStandings {
    let play = json!({"Play":{"id":id,"round":round}});
    let game = request(port, token, &play)
        .current
        .unwrap()
        .game_id
        .expect("the house sits down at once");
    let (status, body) = http(
        port,
        "POST",
        &format!("/lobby/games/{game}/seat"),
        Some(token),
        "",
    );
    assert_eq!(status, 200, "{body}");
    let mut ws = common::dial_seat(port, &game, common::json_field(&body, "seat_token")).await;
    // The engine takes nobody's answer while the players are still sitting
    // down, so wait for its first question.
    tokio::time::timeout(common::WAIT_BUDGET, async {
        while !matches!(
            common::next_msg(&mut ws).await.expect("the socket stays"),
            Msg::ChoiceRequest(_)
        ) {}
    })
    .await
    .expect("the seat is asked");
    let concede = Envelope {
        msg: Some(Msg::PlayerAction(v1::PlayerActionMsg {
            game_id: String::new(),
            seat_token: String::new(),
            action: baylee_core::wire::encode(&baylee_engine::choice::PlayerAction::Concede),
        })),
    };
    common::send(&mut ws, &concede).await;
    let deadline = tokio::time::Instant::now() + common::WAIT_BUDGET;
    loop {
        let table = standings(port, token, id);
        let mine = table.rows.iter().find(|row| row.seat == 0).unwrap();
        if mine.matches[round - 1].result == MatchResult::Lost {
            return table;
        }
        assert!(tokio::time::Instant::now() < deadline, "{table:?}");
        tokio::time::sleep(std::time::Duration::from_millis(400)).await;
    }
}

fn standings(port: u16, token: &str, id: &str) -> DraftStandings {
    let path = format!("{PATH}/{id}/standings");
    let (status, body) = http(port, "GET", &path, Some(token), "");
    assert_eq!(status, 200, "{body}");
    serde_json::from_str(&body).expect("standings")
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn one_player_drafts_real_boosters_with_the_house_and_plays_every_round_to_done() {
    let gateway = common::spawn_gateway("draft_house");
    let port = gateway.port;
    let _agent = common::attach_agent(&gateway).await;
    let ada = login(port, "draft-solo", "Ada");
    let stranger = login(port, "draft-other", "Other");
    let sets = format!("{PATH}/sets");
    assert_eq!(http(port, "GET", &sets, None, "").0, 401);
    let (status, body) = http(port, "GET", &sets, Some(&ada), "");
    assert_eq!(status, 200, "{body}");
    let sets: DraftSets = serde_json::from_str(&body).expect("the sets");
    let dark = sets.sets.iter().find(|set| set.code == "DRK").unwrap();
    assert!(dark.complete());
    assert_eq!((dark.packs, dark.size), (6, 8));

    let create = json!({"Create":{"name":"Solo","seats":4,"source":{"Booster":{"set":"drk"}}}});
    let room = request(port, &ada, &create).current.unwrap().room;
    let id = room.id;
    let product = room.product.unwrap();
    assert_eq!(product.kind, ProductKind::Booster);
    assert_eq!(product.name.as_deref(), Some("The Dark"));
    let theirs = format!("{PATH}/{id}/standings");
    assert_eq!(http(port, "GET", &theirs, Some(&stranger), "").0, 404);
    let mut now = request(port, &ada, &json!({"Start":{"id":id}}));
    assert!(standings(port, &ada, &id).rows.is_empty());
    for round in 1..=6 {
        for pick in 1..=8 {
            let view = now.current.unwrap().view.unwrap();
            assert_eq!((view.round, view.pick), (round, pick));
            assert_eq!(view.pack.len(), usize::from(9 - pick));
            now = request(
                port,
                &ada,
                &json!({"Act":{"id":id,"action":{"Pick":{"round":round,"pick":pick,"index":0}}}}),
            );
            // The account may make sixty draft requests in ten seconds.
            tokio::time::sleep(std::time::Duration::from_millis(200)).await;
        }
    }
    request(port, &ada, &json!({"Act":{"id":id,"action":"AutoBuild"}}));
    for round in 1..=3 {
        let table = lose(port, &ada, &id, round).await;
        // Whoever has beaten Ada shares the first place, and the house chairs
        // still to come have not played: they stand below her.
        let places: Vec<_> = table
            .rows
            .iter()
            .map(|row| (usize::from(row.place), row.wins, row.losses))
            .collect();
        let mut expected = vec![(1, 1, 0); round];
        expected.push((round + 1, 0, u8::try_from(round).unwrap()));
        expected.resize(4, (round + 2, 0, 0));
        assert_eq!(places, expected);
        assert_eq!(table.rows[round].seat, 0);
    }
    let end = request(port, &ada, &Value::Null).current.unwrap();
    assert!(end.done, "{end:?}");
    let mine = standings(port, &ada, &id).rows.pop().unwrap();
    assert_eq!((mine.wins, mine.losses, mine.draws), (0, 3, 0));
}

#[tokio::test]
async fn a_hostile_or_impossible_source_is_refused_and_leaves_no_table() {
    let gateway = common::spawn_gateway("draft_hostile");
    let port = gateway.port;
    let eve = login(port, "draft-eve", "Eve");
    let create =
        |source: Value| json!({"Create":{"name":"x","seats":2,"source":source}}).to_string();
    for source in [
        json!({"Booster":{"set":"../../etc"}}),
        json!({"Booster":{"set":""}}),
        json!({"Booster":{"set":"\u{1F600}"}}),
        json!({"Booster":{"set":"ZZZ"}}),
        // Its playtest cards are in no build.
        json!({"Booster":{"set":"MBC"}}),
        json!({"Booster":{"set":"DRK","seed":7}}),
        json!({"Booster":{}}),
        json!({"Unheard":{"set":"DRK"}}),
        // The room names its set to everybody, so no text gets that far.
        json!({"Baylee":{"set":"<b>x</b>"}}),
        json!({"Baylee":{"set":"A".repeat(5_000)}}),
    ] {
        let (status, body) = http(port, "POST", PATH, Some(&eve), &create(source.clone()));
        assert_eq!(status, 400, "{source}: {body}");
        assert!(body.len() < 400, "{body}");
        let lobby = request(port, &eve, &Value::Null);
        assert_eq!(lobby, no_draft(), "{source}");
    }
    let long = create(json!({"Booster":{"set":"D".repeat(70_000)}}));
    assert_eq!(http(port, "POST", PATH, Some(&eve), &long).0, 413);
    let sets = format!("{PATH}/none/standings");
    assert_eq!(http(port, "GET", &sets, Some(&eve), "").0, 404);
    assert_eq!(request(port, &eve, &Value::Null), no_draft());
    // What a client from before the list of sets sends still opens a table.
    for source in [
        json!({"Edition":{"set":"FEM"}}),
        json!({"Baylee":{"set":null}}),
    ] {
        let (status, body) = http(port, "POST", PATH, Some(&eve), &create(source));
        assert_eq!(status, 200, "{body}");
        let id = common::json_field(&body, "id").to_owned();
        request(port, &eve, &json!({"Leave":{"id":id}}));
    }
}

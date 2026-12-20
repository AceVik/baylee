//! An entire draft on the authenticated routes, then the ordinary engine
//! and both seat sockets. Neither player owns a constructed deck.

use crate::common::{self, http, login};
use baylee_cards::draft::DraftLobby;
use baylee_core::{generated::index::FOREST, preset::SeatController};
use baylee_protocol::v1::envelope::Msg;
use serde_json::{Value, json};

const PATH: &str = "/lobby/draft";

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
    assert_eq!(
        request(port, &stranger, &Value::Null),
        DraftLobby::default()
    );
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

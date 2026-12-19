//! The host reserves distinct, revocable MCP chairs with private deck setup.
use super::{curtain, deck, room, row, sit};
use crate::common::{attach_agent, attach_agent_recording, http, json_field, login, spawn_gateway};
use baylee_protocol::mcp_chair_path;
use serde_json::{Value, json};

#[path = "hosted.rs"]
mod hosted;

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn mcp_accepts_a_mix_of_implemented_and_generated_cards() {
    use baylee_cards::dsl::Coverage;

    // A card can move from Generated to Implemented as its tests land.
    // Sample the current registry instead of pinning a promotion-sensitive name.
    let sample = |coverage| {
        baylee_cards::all()
            .find(|card| {
                card.coverage == coverage
                    && card
                        .name()
                        .bytes()
                        .all(|b| b.is_ascii_alphabetic() || b == b' ')
                    && baylee_cards::decks::by_name(card.name()) == Some(card.index)
            })
            .expect("playable card in this coverage tier")
            .name()
    };
    let implemented = sample(Coverage::Implemented);
    let generated = sample(Coverage::Generated);
    let gw = spawn_gateway("mcp_mixed_deck");
    let port = gw.port;
    let _agent = attach_agent(&gw).await;
    let host = login(port, "mixedhost", "Mixedhost");
    let game = room(port, &host, 2);
    let token = grant(port, &host, &game, 1);
    let chair = format!("/lobby/games/{game}/chair");
    let deck = json!({
        "name":"Mixed coverage",
        "cards":[format!("1 {implemented}"), format!("1 {generated}"), "58 Island"],
        "sideboard":[format!("1 {generated}")],
    });
    let (code, response) = http(
        port,
        "PUT",
        &format!("{chair}/mcp-deck"),
        Some(&token),
        &deck.to_string(),
    );
    assert_eq!(code, 204, "{response}");
    let (code, response) = http(port, "GET", &chair, Some(&token), "");
    assert_eq!(code, 200);
    let view: Value = serde_json::from_str(&response).unwrap();
    for field in ["name", "cards", "sideboard"] {
        assert_eq!(view["deck"][field], deck[field]);
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn player_offers_require_the_hosts_approval_of_the_exact_revision() {
    let gw = spawn_gateway("mcp_offer");
    let port = gw.port;
    let _agent = attach_agent(&gw).await;
    let host = login(port, "offerhost", "Host");
    let player = login(port, "provider", "Provider");
    let other = login(port, "observer", "Observer");
    let game = room(port, &host, 3);
    let path = mcp_chair_path(&game, 2);
    let offer = |caller: &str, body: Value| {
        http(
            port,
            "POST",
            &format!("{path}-offer"),
            Some(caller),
            &body.to_string(),
        )
        .0
    };
    let revision = || row(port, &host, &game)["seats"][2]["mcp_offer"]["id"].clone();
    let claim = |caller: &str, id: &Value| {
        http(
            port,
            "POST",
            &path,
            Some(caller),
            &json!({"offer_id":id}).to_string(),
        )
    };
    assert_eq!(offer(&player, json!({"action":"offer_api"})), 403);
    let join = json!({"deck_id":deck(port, &player),"seat":1});
    assert_eq!(
        http(
            port,
            "POST",
            &format!("/lobby/games/{game}/join"),
            Some(&player),
            &join.to_string()
        )
        .0,
        200
    );
    assert_eq!(offer(&player, json!({"action":"offer_api"})), 204);
    let stale = revision();
    assert!(stale.is_string());
    assert_eq!(
        row(port, &player, &game)["seats"][2]["mcp_offer"]["api"],
        true
    );
    assert!(row(port, &other, &game)["seats"][2]["mcp_offer"].is_null());
    assert_eq!(offer(&player, json!({"action":"approve","id":stale})), 403);
    assert_eq!(claim(&player, &stale).0, 403);
    assert_eq!(offer(&host, json!({"action":"approve","id":stale})), 204);
    assert_eq!(offer(&player, json!({"action":"dismiss","id":stale})), 204);
    assert_eq!(offer(&player, json!({"action":"offer_mcp"})), 204);
    let id = revision();
    assert_ne!(id, stale);
    assert_eq!(offer(&host, json!({"action":"approve","id":stale})), 409);
    assert_eq!(offer(&host, json!({"action":"approve","id":id})), 204);
    assert_eq!(claim(&player, &stale).0, 403);
    assert_eq!(claim(&other, &id).0, 403);
    assert_eq!(reserve(port, &player, &game, 2).0, 403);
    let (status, body) = claim(&player, &id);
    assert_eq!(status, 200);
    assert_eq!(claim(&player, &id).0, 403);
    let token = json_field(&body, "seat_token");
    let chair = format!("/lobby/games/{game}/chair");
    let (status, view) = http(port, "GET", &chair, Some(token), "");
    assert_eq!(status, 200);
    assert!(serde_json::from_str::<Value>(&view).unwrap()["deck"].is_null());
    let chosen = r#"{"name":"Provider Islands","cards":["60 Island"]}"#;
    assert_eq!(
        http(
            port,
            "PUT",
            &format!("{chair}/mcp-deck"),
            Some(token),
            chosen
        )
        .0,
        204
    );
    assert_eq!(
        row(port, &host, &game)["seats"][2]["deck"],
        "Provider Islands"
    );
    let revoke = format!("/lobby/games/{game}/seats/2");
    assert_eq!(
        http(port, "POST", &revoke, Some(&host), r#"{"kind":"human"}"#).0,
        200
    );
    assert_eq!(http(port, "GET", &chair, Some(token), "").0, 401);
    assert_eq!(offer(&player, json!({"action":"offer_api"})), 204);
    let replaced = revision();
    assert_eq!(offer(&host, json!({"action":"approve","id":replaced})), 204);
    assign(port, &host, &game, 2, &deck(port, &host));
    assert!(revision().is_null());
    assert_eq!(claim(&player, &replaced).0, 403);
    assert_eq!(offer(&player, json!({"action":"offer_api"})), 409);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn only_the_agent_upload_is_replaceable_and_host_assignment_wins() {
    let gw = spawn_gateway("mcp_deck_lock");
    let port = gw.port;
    let _agent = attach_agent(&gw).await;
    let host = login(port, "lockhost", "Host");
    let game = room(port, &host, 3);
    let selected = deck(port, &host);
    assign(port, &host, &game, 2, &selected);
    let assigned = grant(port, &host, &game, 2);
    let open = grant(port, &host, &game, 1);
    let chair = format!("/lobby/games/{game}/chair");
    let status = |token: &str| {
        let (code, body) = http(port, "GET", &chair, Some(token), "");
        assert_eq!(code, 200);
        serde_json::from_str::<Value>(&body).unwrap()
    };
    let upload = |token: &str, name: &str| {
        http(
            port,
            "PUT",
            &format!("{chair}/mcp-deck"),
            Some(token),
            &json!({"name":name, "cards":["60 Island"]}).to_string(),
        )
        .0
    };
    assert_eq!(status(&assigned)["mcp_deck_locked"], true);
    assert_eq!(upload(&assigned, "Forbidden"), 403);
    assert_eq!(status(&assigned)["deck"]["cards"], json!(["60 Forest"]));
    assert_eq!(upload(&open, "First"), 204);
    assert_eq!(upload(&open, "Second"), 204);
    assert_eq!(status(&open)["deck"]["name"], "Second");
    assert_eq!(
        http(port, "POST", &format!("{chair}/leave"), Some(&open), "{}").0,
        204
    );
    let repaired = grant(port, &host, &game, 1);
    assert_eq!(upload(&repaired, "Third"), 204);
    assign(port, &host, &game, 1, &selected);
    assert_eq!(row(port, &host, &game)["seats"][1]["mcp_deck_locked"], true);
    assert_eq!(status(&repaired)["mcp_deck_locked"], true);
    assert_eq!(upload(&repaired, "Forbidden"), 403);
    assert_eq!(status(&repaired)["deck"]["cards"], json!(["60 Forest"]));
}

fn reserve(port: u16, bearer: &str, room: &str, seat: u32) -> (u16, String) {
    http(
        port,
        "POST",
        &mcp_chair_path(room, seat),
        Some(bearer),
        "{}",
    )
}

fn assign(port: u16, host: &str, game: &str, seat: u32, chosen: &str) {
    let response = http(
        port,
        "POST",
        &format!("/lobby/games/{game}/seats/{seat}"),
        Some(host),
        &json!({"deck_id":chosen}).to_string(),
    );
    assert_eq!(response.0, 200, "{}", response.1);
}

fn grant(port: u16, host: &str, game: &str, seat: u32) -> String {
    let (status, body) = reserve(port, host, game, seat);
    assert_eq!(status, 200);
    let grant: Value = serde_json::from_str(&body).unwrap();
    assert_eq!(grant["game_id"], game);
    assert_eq!(grant["seat"], seat);
    grant["seat_token"].as_str().unwrap().to_owned()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn only_the_signed_in_host_can_reserve_an_empty_chair() {
    let gw = spawn_gateway("mcp_authorization");
    let port = gw.port;
    let _agent = attach_agent(&gw).await;
    let host = login(port, "mcphost", "Host");
    let other = login(port, "mcpother", "Other");
    let (status, visitor) = http(
        port,
        "POST",
        "/auth/guest",
        None,
        r#"{"display_name":"Visitor"}"#,
    );
    assert_eq!(status, 200);
    let guest = json_field(&visitor, "token");
    let visitors_game = room(port, guest, 2);
    assert_eq!(reserve(port, guest, &visitors_game, 1).0, 403);
    let game = room(port, &host, 3);
    assert_eq!(reserve(port, &other, &game, 1).0, 403);
    assert_eq!(reserve(port, "no-session", &game, 1).0, 401);
    assert_eq!(reserve(port, &host, &game, 0).0, 404);
    assert_eq!(reserve(port, &host, &game, 7).0, 404);
    let open = grant(port, &host, &game, 2);
    let chair = format!("/lobby/games/{game}/chair");
    assert_eq!(
        http(port, "POST", &format!("{chair}/ready"), Some(&open), "{}").0,
        409
    );
    let path = format!("{chair}/mcp-deck");
    let valid = r#"{"name":"Agent Islands","cards":["60 Island"]}"#;
    assert_eq!(http(port, "PUT", &path, Some(&other), valid).0, 401);
    assert_eq!(http(port, "PUT", &path, Some(&open), valid).0, 204);
    let profile = format!("{chair}/mcp-profile");
    assert_eq!(
        http(
            port,
            "PUT",
            &profile,
            Some(&open),
            r#"{"name":"Agent","icon":"star"}"#
        )
        .0,
        204
    );
    let (status, body) = http(port, "GET", &chair, Some(&open), "");
    assert_eq!(status, 200);
    let setup: Value = serde_json::from_str(&body).unwrap();
    assert_eq!(setup["deck"]["cards"], json!(["60 Island"]));
    assert_eq!(setup["mcp_table"]["mode"], "free_for_all");
    assert_eq!(setup["mcp_table"]["seats"][2]["controller"], "mcp");
    assert!(!setup["mcp_table"].to_string().contains("Host"));
    assert_eq!(
        row(port, &host, &game)["seats"][2]["player"],
        "LLM-MCP-P3 ★ Agent"
    );

    let chosen = deck(port, &other);
    let join = json!({"seat":1,"deck_id":chosen});
    assert_eq!(
        http(
            port,
            "POST",
            &format!("/lobby/games/{game}/join"),
            Some(&other),
            &join.to_string()
        )
        .0,
        200
    );
    let before = row(port, &host, &game);
    assert_eq!(reserve(port, &host, &game, 1).0, 409);
    let listed = row(port, &host, &game);
    assert_eq!(listed["seats"][1], before["seats"][1]);
    assert!(listed["seats"][1]["delegated_by"].is_null());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn independent_chairs_keep_their_decks_and_revoke_only_their_own_grant() {
    let gw = spawn_gateway("mcp_chairs");
    let port = gw.port;
    let (_agent, _probe) = attach_agent_recording(&gw).await;
    let host = login(port, "mcpchairs", "Chairhost");
    let game = room(port, &host, 3);
    let chosen = deck(port, &host);
    assign(port, &host, &game, 1, &chosen);
    assign(port, &host, &game, 2, &chosen);
    let first = grant(port, &host, &game, 1);
    let second = grant(port, &host, &game, 2);
    assert!(first != second, "distinct seat capabilities");
    assert_eq!(reserve(port, &host, &game, 1).0, 409);
    let listed = row(port, &host, &game);
    for (seat, name) in [(1, "LLM-MCP-P2"), (2, "LLM-MCP-P3")] {
        let chair = &listed["seats"][seat];
        assert_eq!(chair["player"], name);
        assert_eq!(chair["ready"], false);
        assert_eq!(chair["delegated_by"], listed["host"]);
    }
    let chair = format!("/lobby/games/{game}/chair");
    let ready = format!("{chair}/ready");
    let leave = format!("{chair}/leave");
    assert_eq!(http(port, "POST", &ready, Some(&first), "{}").0, 204);
    let listed = row(port, &host, &game);
    assert_eq!(listed["seats"][1]["ready"], true);
    assert_eq!(listed["seats"][2]["ready"], false);
    assert_eq!(listed["startable"], false);
    assert_eq!(http(port, "POST", &leave, Some(&first), "{}").0, 204);
    assert_eq!(http(port, "GET", &chair, Some(&first), "").0, 401);
    let listed = row(port, &host, &game);
    assert_eq!(listed["seats"][1]["taken"], false);
    assert_eq!(listed["seats"][1]["deck"], "forests");
    let restored = grant(port, &host, &game, 1);
    let (status, body) = http(port, "GET", &chair, Some(&restored), "");
    assert_eq!(status, 200);
    let snapshot: Value = serde_json::from_str(&body).unwrap();
    assert_eq!(snapshot["deck"]["cards"], json!(["60 Forest"]));
    for token in [&restored, &second] {
        assert_eq!(http(port, "POST", &ready, Some(token), "{}").0, 204);
    }
    let start = format!("/lobby/games/{game}/start");
    assert_eq!(http(port, "POST", &start, Some(&host), "{}").0, 200);
    assert_eq!(reserve(port, &host, &game, 1).0, 409);
    let (status, body) = http(
        port,
        "POST",
        &format!("/lobby/games/{game}/seat"),
        Some(&host),
        "{}",
    );
    assert_eq!(status, 200);
    let (mut host_ws, _) = sit(port, &game, json_field(&body, "seat_token")).await;
    let (_first_ws, _) = sit(port, &game, &restored).await;
    let (_second_ws, _) = sit(port, &game, &second).await;
    curtain(&mut host_ws).await;
    super::super::e2e_restart::kept_soon(&gw, &game).await;
    // Fail exactly the retirement write for this gateway's disposable schema.
    // The failed save must already fence the chair and allow the same leave to finish.
    gw.sql(
        "ALTER TABLE running_game ADD CONSTRAINT hold_mcp_token
         CHECK ((body -> 'seats' -> 1 ->> 'token_hash') IS NOT NULL)",
    );
    assert_eq!(http(port, "POST", &leave, Some(&restored), "{}").0, 503);
    assert_eq!(http(port, "GET", &chair, Some(&restored), "").0, 401);
    gw.sql("ALTER TABLE running_game DROP CONSTRAINT hold_mcp_token");
    assert_eq!(http(port, "POST", &leave, Some(&restored), "{}").0, 204);
    assert_eq!(
        gw.scalar(&format!(
            "SELECT count(*) FROM running_game WHERE game_id = '{game}'
             AND (body -> 'seats' -> 1 ->> 'token_hash') IS NULL"
        )),
        1
    );
    assert_eq!(http(port, "GET", &chair, Some(&restored), "").0, 401);
    let (status, body) = http(port, "GET", &chair, Some(&second), "");
    assert_eq!(status, 200);
    let snapshot: Value = serde_json::from_str(&body).unwrap();
    assert_eq!(snapshot["seat"], 2);
    assert_eq!(snapshot["state"], "playing");
    assert_eq!(snapshot["rules_format"], "Freeform");
    let listed = row(port, &host, &game);
    assert_eq!(listed["seats"][1]["player"], "LLM-MCP-P2");
}

//! An external client reaches its worker through the real Gateway listener.
use super::{ask, room, row};
use crate::common::{WAIT_BUDGET, attach_agent, login, spawn_gateway_with};
use serde_json::{Value, json};
use std::time::Duration;
use url::Url;

const ACCEPT: (&str, &str) = ("Accept", "application/json, text/event-stream");
const VERSION: (&str, &str) = ("MCP-Protocol-Version", "2025-11-25");

fn endpoint(invite: &Value, field: &str, port: u16) -> String {
    let url = Url::parse(invite[field].as_str().unwrap()).unwrap();
    assert_eq!(
        url.origin().ascii_serialization(),
        format!("http://127.0.0.1:{port}")
    );
    assert!(url.query().is_none());
    url.path().to_owned()
}

fn tool(port: u16, path: &str, bearer: &str, name: &str, args: Value) -> (u16, String) {
    let mut request = json!({"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":name}});
    request["params"]["arguments"] = args;
    let (status, _, body) = ask(
        port,
        "POST",
        path,
        &[ACCEPT, VERSION, ("Authorization", bearer)],
        &request.to_string(),
    );
    (status, body)
}

fn manage(port: u16, method: &str, path: &str, session: &str, body: &str) -> (u16, String) {
    let bearer = format!("Bearer {session}");
    let (status, _, body) = ask(port, method, path, &[("Authorization", &bearer)], body);
    (status, body)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "requires the hosted MCP worker binary via BAYLEE_HOSTED_MCP_BIN"]
async fn gateway_enrolls_and_revokes_a_worker_via_its_public_listener() {
    let executable = std::env::var("BAYLEE_HOSTED_MCP_BIN").unwrap();
    let gateway = spawn_gateway_with(
        "mcp_public_worker",
        &[
            ("BAYLEE_MCP_SEAT_HOST", executable),
            ("BAYLEE_PUBLIC_URL", "http://127.0.0.1:0".into()),
        ],
    );
    let port = gateway.port;
    let _agent = attach_agent(&gateway).await;
    let host = login(port, "mcpowner", "FixtureHost");
    let other = login(port, "mcpvisitor", "FixtureOther");
    let game = room(port, &host, 2);
    let setup = format!("/lobby/games/{game}/chairs/1/mcp/hosted");
    assert_eq!(ask(port, "POST", &setup, &[], "{").0, 401);
    assert_eq!(manage(port, "POST", &setup, &other, "{}").0, 403);
    let (status, body) = manage(port, "POST", &setup, &host, "{}");
    assert_eq!(status, 201, "{body}");
    let invite: Value = serde_json::from_str(&body).unwrap();
    let (seat, bearer) = enroll(port, &invite);
    tokio::time::timeout(WAIT_BUDGET, async {
        loop {
            let (status, body) = tool(port, &seat, &bearer, "seat_setup", json!({}));
            assert_eq!(status, 200);
            let value: Value = serde_json::from_str(&body).unwrap();
            let setup_view: Value =
                serde_json::from_str(value["result"]["content"][0]["text"].as_str().unwrap())
                    .unwrap();
            if setup_view["status"] == "ok" {
                assert_eq!(setup_view["seat"], "P2");
                break;
            }
            assert_eq!(setup_view["status"], "waiting");
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
    })
    .await
    .unwrap();
    let calling_seat = seat.clone();
    let call_bearer = bearer.clone();
    let parked = tokio::task::spawn_blocking(move || {
        tool(
            port,
            &calling_seat,
            &call_bearer,
            "seat_next",
            json!({"wait_ms":25000}),
        )
    });
    tokio::time::sleep(Duration::from_millis(100)).await;
    assert!(!parked.is_finished());
    assert_eq!(
        ask(
            port,
            "DELETE",
            &setup,
            &[
                ("Authorization", &format!("Bearer {host}")),
                ("Authorization", &format!("Bearer {other}"))
            ],
            ""
        )
        .0,
        401
    );
    assert_eq!(manage(port, "DELETE", &setup, &other, "").0, 403);
    assert_eq!(manage(port, "DELETE", &setup, &host, "").0, 202);
    let (status, _) = tokio::time::timeout(WAIT_BUDGET, parked)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(status, 401);
    assert_eq!(tool(port, &seat, &bearer, "seat_setup", json!({})).0, 401);
    tokio::time::timeout(WAIT_BUDGET, async {
        while row(port, &host, &game)["seats"][1]["taken"] == true {
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
    })
    .await
    .unwrap();
    assert_eq!(manage(port, "POST", &setup, &host, "{}").0, 201);
    assert_eq!(tool(port, &seat, &bearer, "seat_setup", json!({})).0, 401);
    assert_eq!(manage(port, "DELETE", &setup, &host, "").0, 202);
}

fn enroll(port: u16, invite: &Value) -> (String, String) {
    assert!(invite.get("seat_token").is_none());
    let entry = endpoint(invite, "enrollment_url", port);
    let seat = endpoint(invite, "mcp_url", port);
    let invitation = format!("Bearer {}", invite["enrollment_token"].as_str().unwrap());
    assert_eq!(ask(port, "POST", &entry, &[], "").0, 401);
    assert_eq!(
        ask(
            port,
            "POST",
            &entry,
            &[("Authorization", &invitation), ("Host", "foreign.invalid")],
            ""
        )
        .0,
        403
    );
    assert_eq!(
        tool(port, &seat, &invitation, "seat_next", json!({"wait_ms":0})).0,
        401
    );
    let headers = [("Authorization", invitation.as_str())];
    let (status, head, body) = ask(port, "POST", &entry, &headers, "");
    assert_eq!(status, 200);
    assert!(head.contains("cache-control: no-store"));
    let grant: Value = serde_json::from_str(&body).unwrap();
    let bearer = format!("Bearer {}", grant["access_token"].as_str().unwrap());
    assert_ne!(bearer, invitation);
    assert_eq!(ask(port, "POST", &entry, &headers, "").0, 401);
    (seat, bearer)
}

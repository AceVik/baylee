//! Wire tests against the real, isolated Gateway operator listener.
use super::{BEARER, Console, ask, console, json};
use serde_json::{Value, json};
use sha2::{Digest as _, Sha256};
use std::fmt::Write as _;
use std::time::Instant;

const PATH: &str = "/mcp/operator";
const LEGACY: &str = "2025-11-25";
const MODERN: &str = "2026-07-28";
const FIXTURE_TOKEN: &str = "12f0568c90ab34de12f0568c90ab34de12f0568c90ab34de12f0568c90ab34de";
const ACCEPT: (&str, &str) = ("Accept", "application/json, text/event-stream");

fn token_digest() -> String {
    let mut digest = String::new();
    for byte in Sha256::digest(FIXTURE_TOKEN.as_bytes()) {
        write!(digest, "{byte:02x}").unwrap();
    }
    digest
}

fn legacy_request(method: &str, params: Value) -> String {
    let mut request = json!({"jsonrpc":"2.0","id":1,"method":method});
    request["params"] = params;
    request.to_string()
}

fn modern_request(method: &str, name: Option<&str>, params: Value) -> String {
    let Value::Object(mut params) = params else {
        panic!("the modern request needs an object");
    };
    params.insert(
        "_meta".into(),
        json!({
            "io.modelcontextprotocol/protocolVersion": MODERN,
            "io.modelcontextprotocol/clientInfo": {"name":"baylee-e2e", "version":"1"},
            "io.modelcontextprotocol/clientCapabilities": {}
        }),
    );
    if method == "tools/call" {
        params.insert("name".into(), json!(name.unwrap()));
    }
    legacy_request(method, Value::Object(params))
}

fn modern_call(
    port: u16,
    bearer: &str,
    method: &str,
    name: Option<&str>,
    params: Value,
) -> (u16, String) {
    let mut headers = vec![
        ACCEPT,
        ("Authorization", bearer),
        ("MCP-Protocol-Version", MODERN),
        ("Mcp-Method", method),
    ];
    if let Some(name) = name {
        headers.push(("Mcp-Name", name));
    }
    let body = modern_request(method, name, params);
    let (status, _, body) = ask(port, "POST", PATH, &headers, &body);
    (status, body)
}

fn assert_credential_boundaries(gateway: &Console, bearer: &str, init: &str) {
    assert_eq!(
        ask(
            gateway.gw.port,
            "POST",
            PATH,
            &[ACCEPT, ("Authorization", bearer)],
            init
        )
        .0,
        404
    );
    assert_eq!(ask(gateway.port, "POST", PATH, &[ACCEPT], init).0, 401);
    assert_eq!(
        ask(
            gateway.port,
            "POST",
            PATH,
            &[ACCEPT, ("Authorization", BEARER)],
            init
        )
        .0,
        401
    );
    assert_eq!(
        ask(
            gateway.port,
            "GET",
            "/admin/stats",
            &[("Authorization", bearer)],
            ""
        )
        .0,
        401
    );
    for marker in [
        ("Origin", "https://example.invalid"),
        ("Cookie", "session=private-cookie-marker"),
        ("X-Forwarded-Host", "proxy.invalid"),
        ("Forwarded", "for=127.0.0.1"),
        ("Host", "example.invalid"),
    ] {
        assert_eq!(
            ask(
                gateway.port,
                "POST",
                PATH,
                &[ACCEPT, ("Authorization", bearer), marker],
                init
            )
            .0,
            403
        );
    }
}

#[test]
fn operator_mcp_contract_and_credentials_are_isolated_on_the_real_listener() {
    let gateway = console(
        "mcp_operator",
        &[("BAYLEE_MCP_OPERATOR_SHA256", token_digest())],
    );
    let bearer = format!("Bearer {FIXTURE_TOKEN}");
    let init = legacy_request(
        "initialize",
        json!({
            "protocolVersion":LEGACY,"capabilities":{},"clientInfo":{"name":"baylee-e2e","version":"1"}
        }),
    );
    assert_credential_boundaries(&gateway, &bearer, &init);
    let (status, headers, body) = ask(
        gateway.port,
        "POST",
        PATH,
        &[ACCEPT, ("Authorization", &bearer)],
        &init,
    );
    assert_eq!(status, 200);
    assert!(headers.contains("cache-control: no-store"));
    assert_eq!(json(&body)["result"]["protocolVersion"], LEGACY);
    let legacy = [
        ACCEPT,
        ("Authorization", &bearer),
        ("MCP-Protocol-Version", LEGACY),
    ];
    let initialized = r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#;
    assert_eq!(ask(gateway.port, "POST", PATH, &legacy, initialized).0, 202);
    let (status, _, legacy_list) = ask(
        gateway.port,
        "POST",
        PATH,
        &legacy,
        &legacy_request("tools/list", json!({})),
    );
    assert_eq!(status, 200);
    let (status, discover) = modern_call(gateway.port, &bearer, "server/discover", None, json!({}));
    assert_eq!(status, 200, "{discover}");
    let (status, modern_list) = modern_call(gateway.port, &bearer, "tools/list", None, json!({}));
    assert_eq!(status, 200, "{modern_list}");
    assert_eq!(
        json(&legacy_list)["result"]["tools"],
        json(&modern_list)["result"]["tools"]
    );
    assert_eq!(
        json(&modern_list)["result"]["tools"]
            .as_array()
            .unwrap()
            .len(),
        3
    );
    let (status, data) = modern_call(
        gateway.port,
        &bearer,
        "tools/call",
        Some("gateway_lobby_stats"),
        json!({"arguments":{}}),
    );
    assert_eq!(status, 200);
    assert_eq!(
        json(&data)["result"]["structuredContent"],
        json!({
            "games_running":0,"players_online":0,"tables_waiting":0
        })
    );
    let (status, unexpected) = modern_call(
        gateway.port,
        &bearer,
        "tools/call",
        Some("gateway_lobby_stats"),
        json!({"arguments":{"note":"private-argument-marker"}}),
    );
    assert!(matches!(status, 200 | 400));
    assert_eq!(json(&unexpected)["error"]["code"], -32602);
    assert!(!unexpected.contains("private-argument-marker"));
    let headers = [
        ACCEPT,
        ("Authorization", &bearer),
        ("MCP-Protocol-Version", LEGACY),
    ];
    let large = legacy_request("tools/list", json!({"extra":"x".repeat(17_000)}));
    assert_eq!(ask(gateway.port, "POST", PATH, &headers, &large).0, 413);
}

#[test]
fn operator_mcp_rejects_mismatched_metadata_without_logging_request_values() {
    let gateway = console(
        "mcp_wire_privacy",
        &[
            ("BAYLEE_MCP_OPERATOR_SHA256", token_digest()),
            ("RUST_LOG", "rmcp=trace,warn".into()),
        ],
    );
    let bearer = format!("Bearer {FIXTURE_TOKEN}");
    let bad_version = "unknown-version-private-marker";
    let initialize = legacy_request(
        "initialize",
        json!({
            "protocolVersion":bad_version,"capabilities":{},"clientInfo":{"name":"baylee-e2e","version":"1"}
        }),
    );
    let legacy = [
        ACCEPT,
        ("Authorization", bearer.as_str()),
        ("MCP-Protocol-Version", LEGACY),
    ];
    assert_eq!(ask(gateway.port, "POST", PATH, &legacy, &initialize).0, 400);
    let wrong_method = [
        ACCEPT,
        ("Authorization", bearer.as_str()),
        ("MCP-Protocol-Version", MODERN),
        ("Mcp-Method", "tools/call"),
    ];
    let list = modern_request("tools/list", None, json!({}));
    assert_eq!(ask(gateway.port, "POST", PATH, &wrong_method, &list).0, 400);
    assert!(!gateway.gw.logs().contains(bad_version));
}

#[test]
fn operator_mcp_records_a_bounded_burst_and_refuses_a_retired_token() {
    let digest = token_digest();
    let gateway = console(
        "mcp_measure",
        &[("BAYLEE_MCP_OPERATOR_SHA256", digest.clone())],
    );
    let bearer = format!("Bearer {FIXTURE_TOKEN}");
    let args = || json!({"arguments":{}});
    let name = "gateway_hosted_capacity";
    measure_capacity(MODERN, || {
        modern_call(gateway.port, &bearer, "tools/call", Some(name), args())
    });
    let headers = [
        ACCEPT,
        ("Authorization", bearer.as_str()),
        ("MCP-Protocol-Version", LEGACY),
    ];
    measure_capacity(LEGACY, || {
        let body = legacy_request("tools/call", json!({"name":name,"arguments":{}}));
        let (status, _, result) = ask(gateway.port, "POST", PATH, &headers, &body);
        (status, result)
    });
    let (status, result) = modern_call(
        gateway.port,
        &bearer,
        "tools/call",
        Some("mcp_metrics"),
        args(),
    );
    assert_eq!(status, 200);
    let metrics = &json(&result)["result"]["structuredContent"];
    assert_eq!(metrics["tools"][1]["ok"], 200);
    assert_eq!(metrics["endpoint"]["served"], 200);
    assert!(metrics["tools"][1]["p95_upper_ms"].as_u64().unwrap() <= 100);
    assert!(!result.contains(FIXTURE_TOKEN));

    let retired = console(
        "mcp_retired",
        &[
            ("BAYLEE_MCP_OPERATOR_SHA256", digest),
            ("BAYLEE_MCP_OPERATOR_EXPIRES_UNIX", "1".into()),
        ],
    );
    assert_eq!(
        modern_call(retired.port, &bearer, "server/discover", None, json!({})).0,
        401
    );
}

fn measure_capacity(edition: &str, send: impl Fn() -> (u16, String)) {
    let mut round_trips = Vec::with_capacity(100);
    let mut result_bytes = 0;
    for _ in 0..100 {
        let started = Instant::now();
        let (status, result) = send();
        round_trips.push(started.elapsed());
        result_bytes += result.len();
        assert_eq!(status, 200);
        assert_eq!(
            json(&result)["result"]["structuredContent"]["connected_hosts"],
            0
        );
    }
    round_trips.sort_unstable();
    eprintln!(
        "Gateway MCP {edition} capacity ({} calls, {} mean response bytes): p50 {:?}, p95 {:?}, p99 {:?}",
        round_trips.len(),
        result_bytes / round_trips.len(),
        round_trips[49],
        round_trips[94],
        round_trips[98],
    );
}

#[test]
fn operator_deadline_expires_while_its_body_is_pending() {
    use std::{
        io::{BufRead, BufReader, Write},
        net::TcpStream,
        time::{Duration, SystemTime, UNIX_EPOCH},
    };
    let now = || SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    // The lifetime runs from before the gateway starts, and on a busy machine
    // the start alone outlasts ten seconds: then a longer one has to do.
    let (gateway, expiry) = [10, 40, 160]
        .into_iter()
        .find_map(|lifetime| {
            let expiry = now().as_secs() + lifetime;
            let gateway = console(
                &format!("mcp_operator_inflight_expiry_{lifetime}"),
                &[
                    ("BAYLEE_MCP_OPERATOR_SHA256", token_digest()),
                    ("BAYLEE_MCP_OPERATOR_EXPIRES_UNIX", expiry.to_string()),
                ],
            );
            (now() + Duration::from_secs(3) < Duration::from_secs(expiry))
                .then_some((gateway, expiry))
        })
        .expect("a gateway starts within its operator's lifetime");
    let until = Duration::from_secs(expiry);
    std::thread::sleep(
        until
            .saturating_sub(now())
            .saturating_sub(Duration::from_secs(2)),
    );
    let bearer = format!("Bearer {FIXTURE_TOKEN}");
    assert_eq!(
        modern_call(gateway.port, &bearer, "tools/list", None, json!({})).0,
        200
    );
    let mut socket = TcpStream::connect(("127.0.0.1", gateway.port)).unwrap();
    socket
        .set_read_timeout(Some(Duration::from_secs(4)))
        .unwrap();
    write!(socket,"POST {PATH} HTTP/1.1\r\nHost: 127.0.0.1:{}\r\nAuthorization: {bearer}\r\nContent-Type: application/json\r\nAccept: application/json, text/event-stream\r\nMCP-Protocol-Version: {LEGACY}\r\nContent-Length: 40\r\nConnection: close\r\n\r\n{{",gateway.port).unwrap();
    let mut status = String::new();
    BufReader::new(socket).read_line(&mut status).unwrap();
    assert!(status.starts_with("HTTP/1.1 401 "));
}

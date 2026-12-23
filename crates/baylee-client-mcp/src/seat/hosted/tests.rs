use super::*;
use axum::{Json, http::StatusCode, response::IntoResponse as _, routing::get};
use serde_json::json;
use sha2::{Digest as _, Sha256};
use std::fmt::Write as _;
use std::sync::atomic::{AtomicU16, Ordering};

fn digest_of(token: &str) -> String {
    let mut digest = String::new();
    for byte in Sha256::digest(token.as_bytes()) {
        write!(digest, "{byte:02x}").unwrap();
    }
    digest
}

#[test]
fn bootstrap_binds_one_local_chair_and_one_expiring_credential() {
    let token = "a".repeat(64);
    let mut input = Bootstrap {
        upstream: "http://127.0.0.1:28765/".parse().unwrap(),
        bind: "127.0.0.1:0".parse().unwrap(),
        game_id: uuid::Uuid::now_v7(),
        seat: 1,
        chair_token: token.clone(),
        enrollment_sha256: digest_of(&"b".repeat(64)),
        expires_unix: 1060,
        report_directory: None,
        forward_reports: false,
        declared: None,
        operator_ready: false,
    };
    let now = Duration::from_secs(1000);
    assert_eq!(
        input.validate(now).map(|(lifetime, _)| lifetime),
        Ok(Duration::from_secs(60))
    );
    assert!(input.validate(Duration::from_secs(1060)).is_err());

    input.report_directory = Some(PathBuf::from("relative"));
    assert!(input.validate(now).is_err());
    input.report_directory = None;

    input.upstream = "http://127.0.0.1:28765/other".parse().unwrap();
    assert!(input.validate(now).is_err());
    input.upstream = "https://gateway.invalid/".parse().unwrap();
    assert!(input.validate(now).is_err());
    input.upstream = "http://127.0.0.1:28765/".parse().unwrap();
    // Chair 0 is the gateway's to give (a lab table's), chair 8 is none.
    input.seat = 0;
    assert!(input.validate(now).is_ok());
    input.seat = 8;
    assert!(input.validate(now).is_err());
    input.seat = 2;
    // A declared model the protocol would refuse is refused here too.
    input.declared = Some(baylee_seat::ranked::mcp::Declared {
        provider: "codex".into(),
        model: "https://evil".into(),
        effort: String::new(),
    });
    assert!(input.validate(now).is_err());
    input.declared = Some(baylee_seat::ranked::mcp::Declared {
        provider: "codex".into(),
        model: "gpt-6.1-terra".into(),
        effort: "low".into(),
    });
    assert!(input.validate(now).is_ok());
    // The official gateway, by HTTPS and exactly its origin, and no other.
    for (upstream, allowed) in [
        ("https://gateway.baylee.app/", true),
        ("https://gateway.baylee.app:443/", true),
        ("http://gateway.baylee.app/", false),
        ("https://gateway.baylee.app:8443/", false),
        ("https://gateway.baylee.app/lobby", false),
        ("https://gateway.baylee.app.example/", false),
        ("https://user@gateway.baylee.app/", false),
        ("https://gateway.baylee.app/?q", false),
        ("https://127.0.0.1/", false),
    ] {
        input.upstream = upstream.parse().unwrap();
        assert_eq!(input.validate(now).is_ok(), allowed, "{upstream}");
    }
    input.upstream = "http://127.0.0.1:28765/".parse().unwrap();
    input.enrollment_sha256 = digest_of(&token);
    assert!(input.validate(now).is_err());
}

#[tokio::test]
async fn one_decision_waits_at_a_time_and_cancellation_releases_the_slot() {
    let (table, binding) = Table::hosted(1, None);
    let tools = SeatTools {
        table,
        binding,
        reports: false,
        ranked: false,
        decisions: Arc::new(Semaphore::new(1)),
    };
    let next = |wait_ms| {
        let arguments = json!({"wait_ms":wait_ms}).as_object().unwrap().clone();
        tools.call(CallToolRequestParams::new("seat_next").with_arguments(arguments))
    };
    {
        let parked = next(25_000);
        tokio::pin!(parked);
        tokio::select! {
            _ = &mut parked => panic!("the seat was not waiting for a decision"),
            () = tokio::time::sleep(Duration::from_millis(10)) => {}
        }
        assert_eq!(next(0).await.unwrap().is_error, Some(true));
    }
    assert_ne!(next(0).await.unwrap().is_error, Some(true));
}

#[tokio::test]
async fn a_temporarily_unverified_chair_can_resume_but_a_gone_chair_cannot() {
    use baylee_core::{mcp, preset};
    let status = Arc::new(AtomicU16::new(401));
    let game_id = uuid::Uuid::now_v7().to_string();
    let path = format!("/lobby/games/{game_id}/chair");
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let local = listener.local_addr().unwrap();
    let router = Router::new().route(
        &path,
        get({
            let status = status.clone();
            move || async move {
                let code = status.load(Ordering::Relaxed);
                if code != 200 {
                    return StatusCode::from_u16(code).unwrap().into_response();
                }
                Json(json!({"seat":1,"state":"waiting","mcp_table":mcp::Table {
                    online:true, waiting:true, preset:preset::RoomSetup::default(),
                    format_policy:preset::TableFormat::Host, mode:mcp::Mode::Duel,
                    deck_format:None, engine_format:None, decision_secs:None,
                    reconnect_secs:None, ban_list:None, admitted_formats:vec![], deck_rules_strict:false, seats:vec![],
                }}))
                .into_response()
            }
        }),
    );
    let server = tokio::spawn(async move { axum::serve(listener, router).await });
    let (authorized, mut verified) = watch::channel(true);
    let monitor = tokio::spawn(async move {
        authority_withdrawn(
            &Lobby::new(&format!("http://{local}")),
            &Chair {
                game_id,
                seat: 1,
                seat_token: "a".repeat(64),
            },
            authorized,
        )
        .await;
    });
    let budget = AUTHORITY_CHECK * 3;
    assert!(
        tokio::time::timeout(budget, verified.wait_for(|confirmed| !confirmed))
            .await
            .unwrap()
            .is_ok()
    );
    assert!(!monitor.is_finished());
    status.store(200, Ordering::Relaxed);
    assert!(
        tokio::time::timeout(budget, verified.wait_for(|confirmed| *confirmed))
            .await
            .unwrap()
            .is_ok()
    );
    status.store(404, Ordering::Relaxed);
    tokio::time::timeout(budget, monitor)
        .await
        .unwrap()
        .unwrap();
    assert!(!*verified.borrow());
    server.abort();
    assert!(server.await.unwrap_err().is_cancelled());
}

//! Run the actual headless seat workers and close the match through MCP.
#[path = "hosted_public.rs"]
mod public;

use super::{grant, room, row, sit};
use crate::{
    common::{
        WAIT_BUDGET, attach_agent, attach_agent_seeded, http, json_field, login, next_msg, send,
        spawn_gateway,
    },
    e2e_admin::ask,
    e2e_reports::{FAILS, Inbox, Mood, TAKES, moody_service, with_service},
};
use baylee_engine::choice::{Pending, PlayerAction};
use baylee_protocol::v1::{self, Envelope, envelope::Msg};
use serde_json::{Value, json};
use sha2::{Digest as _, Sha256};
use std::fmt::Write as _;
use std::net::TcpStream;
use std::path::Path;
use std::process::Stdio;
use std::sync::atomic::Ordering;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tokio::{
    io::{AsyncBufReadExt as _, AsyncWriteExt as _, BufReader},
    process::{Child, ChildStderr, Command},
    time::{Instant, sleep, timeout},
};

struct Worker {
    child: Child,
    _logs: BufReader<ChildStderr>,
    port: u16,
    bearer: String,
    modern: bool,
}

impl Worker {
    async fn start(
        gateway_port: u16,
        game: &str,
        seat: u32,
        upstream_token: &str,
        report_directory: Option<&Path>,
        forward_reports: bool,
    ) -> Self {
        let binary = std::env::var_os("BAYLEE_HOSTED_MCP_BIN")
            .expect("build the hosted seat worker and set BAYLEE_HOSTED_MCP_BIN");
        let enrollment_token = format!("{seat:064x}");
        let mut digest = String::new();
        for byte in Sha256::digest(enrollment_token.as_bytes()) {
            write!(digest, "{byte:02x}").unwrap();
        }
        let expires = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs()
            + 180;
        let mut child = Command::new(binary)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .kill_on_drop(true)
            .spawn()
            .expect("start the owned seat worker");
        let mut stdin = child.stdin.take().unwrap();
        stdin
            .write_all(
                json!({
                    "upstream": format!("http://127.0.0.1:{gateway_port}"),
                    "bind": "127.0.0.1:0",
                    "game_id": game,
                    "seat": seat,
                    "chair_token": upstream_token,
                    "enrollment_sha256": digest,
                    "expires_unix": expires,
                    "report_directory": report_directory,
                    "forward_reports": forward_reports,
                })
                .to_string()
                .as_bytes(),
            )
            .await
            .unwrap();
        stdin.shutdown().await.unwrap();
        drop(stdin);

        let mut logs = BufReader::new(child.stderr.take().unwrap());
        let port = timeout(WAIT_BUDGET, async {
            let mut line = String::new();
            loop {
                line.clear();
                assert_ne!(
                    logs.read_line(&mut line).await.unwrap(),
                    0,
                    "worker exited before its listener opened"
                );
                if let Some(port) = line.trim_end().strip_prefix("BAYLEE_HOSTED_MCP_READY=") {
                    break port.parse().unwrap();
                }
            }
        })
        .await
        .expect("seat worker opened its listener");
        Self {
            child,
            _logs: logs,
            port,
            bearer: Self::enroll(port, &enrollment_token, upstream_token),
            modern: seat == 2,
        }
    }

    fn enroll(port: u16, enrollment_token: &str, upstream_token: &str) -> String {
        let enrollment_bearer = format!("Bearer {enrollment_token}");
        let upstream_bearer = format!("Bearer {upstream_token}");
        let (status, head, body) = tokio::task::block_in_place(|| {
            let path = "/mcp/seat/enroll";
            let headers = [("Authorization", enrollment_bearer.as_str())];
            assert_eq!(
                ask(
                    port,
                    "POST",
                    path,
                    &[("Authorization", &upstream_bearer)],
                    ""
                )
                .0,
                401
            );
            assert_eq!(
                ask(
                    port,
                    "POST",
                    path,
                    &[
                        ("Authorization", &enrollment_bearer),
                        ("Origin", "https://example.invalid")
                    ],
                    ""
                )
                .0,
                403
            );
            assert_eq!(ask(port, "POST", "/mcp/seat", &headers, "").0, 401);
            let grant = ask(port, "POST", path, &headers, "");
            assert_eq!(ask(port, "POST", path, &headers, "").0, 401);
            grant
        });
        assert_eq!(status, 200);
        assert!(head.contains("cache-control: no-store"));
        let grant: Value = serde_json::from_str(&body).unwrap();
        assert_eq!(grant["token_type"], "Bearer");
        let token = grant["access_token"].as_str().unwrap();
        assert_ne!(token, enrollment_token);
        assert_ne!(token, upstream_token);
        format!("Bearer {token}")
    }

    fn request(&self, bearer: &str, tool: &str, arguments: Value) -> (u16, String) {
        let edition = if self.modern {
            "2026-07-28"
        } else {
            "2025-11-25"
        };
        let mut headers = vec![
            ("Accept", "application/json, text/event-stream"),
            ("MCP-Protocol-Version", edition),
            ("Authorization", bearer),
        ];
        let mut request = json!({
            "jsonrpc": "2.0", "id": 1, "method": "tools/call",
            "params": {"name":tool},
        });
        request["params"]["arguments"] = arguments;
        if self.modern {
            headers.extend([("Mcp-Method", "tools/call"), ("Mcp-Name", tool)]);
            request["params"]["_meta"] = json!({
                "io.modelcontextprotocol/protocolVersion":edition,
                "io.modelcontextprotocol/clientCapabilities":{},
            });
        }
        let (status, _, body) = ask(
            self.port,
            "POST",
            "/mcp/seat",
            &headers,
            &request.to_string(),
        );
        (status, body)
    }

    fn call(&self, tool: &str, arguments: Value) -> Value {
        let (status, body) =
            tokio::task::block_in_place(|| self.request(&self.bearer, tool, arguments));
        assert_eq!(status, 200, "MCP {tool}: {body}");
        let result: Value = serde_json::from_str(&body).unwrap();
        let text = result["result"]["content"][0]["text"]
            .as_str()
            .expect("seat tool reply");
        serde_json::from_str(text).unwrap()
    }

    async fn submit(&self, offer: &Value, request: u64, answer: Value) {
        let input =
            json!({"decision_id":offer["decision_id"],"request_id":request,"answer":answer});
        let deadline = Instant::now() + WAIT_BUDGET;
        loop {
            let reply = self.call("seat_submit", input.clone());
            if reply["status"] == "accepted" {
                break;
            }
            assert_eq!(reply["status"], "receipt_pending");
            assert!(
                Instant::now() < deadline,
                "the engine did not provide a receipt"
            );
            sleep(Duration::from_millis(15)).await;
        }
    }

    async fn stop(mut self) {
        #[cfg(unix)]
        {
            assert!(
                std::process::Command::new("kill")
                    .args(["-TERM", &self.child.id().unwrap().to_string()])
                    .status()
                    .unwrap()
                    .success()
            );
        }
        #[cfg(not(unix))]
        self.child.start_kill().unwrap();
        timeout(WAIT_BUDGET, self.child.wait())
            .await
            .unwrap()
            .unwrap();
        assert!(TcpStream::connect(("127.0.0.1", self.port)).is_err());
    }
}

fn assert_scoped_reports(workers: &[Worker], offer: &Value, report_directory: &Path) {
    let mut claim = json!({
        "request_id":1,"decision_id":offer["decision_id"].as_u64().unwrap() + 1,
        "observed":"A synthetic discrepancy.","expected":"A synthetic result."
    });
    assert_eq!(
        workers[0].call("report_bug", claim.clone())["status"],
        "unknown_evidence"
    );
    claim["decision_id"] = offer["decision_id"].clone();
    let disabled = &workers[2];
    let (status, response) = tokio::task::block_in_place(|| {
        disabled.request(&disabled.bearer, "report_bug", claim.clone())
    });
    assert_eq!(status, 200);
    assert_eq!(
        serde_json::from_str::<Value>(&response).unwrap()["result"]["isError"],
        true
    );
    let receipt = workers[0].call("report_bug", claim.clone());
    assert_eq!(receipt["status"], "saved_locally");
    assert_eq!(workers[0].call("report_bug", claim), receipt);
    let mut files = report_directory.read_dir().unwrap();
    let file = files.next().unwrap().unwrap().path();
    assert!(files.next().is_none());
    let report: Value = serde_json::from_slice(&std::fs::read(file).unwrap()).unwrap();
    assert_eq!(report["seat"], "P2");
    assert_eq!(report["untrusted"], true);
    let evidence = report["seat_evidence"].as_str().unwrap();
    assert!(evidence.contains("Island"));
    assert!(!evidence.contains("Swamp") && !evidence.contains("Mountain"));
}

fn assert_forwarded_report(worker: &Worker, offer: &Value, mode: &Mood, inbox: &Inbox) {
    let claim = json!({
        "request_id":7,"decision_id":offer["decision_id"],
        "observed":"A synthetic discrepancy.","expected":"A synthetic result."
    });
    mode.store(FAILS, Ordering::SeqCst);
    assert_eq!(
        worker.call("report_bug", claim.clone())["status"],
        "report_not_forwarded"
    );
    assert!(inbox.lock().is_empty());
    mode.store(TAKES, Ordering::SeqCst);
    let receipt = worker.call("report_bug", claim.clone());
    assert_eq!(receipt, json!({"status":"forwarded","report_id":"r0"}));
    assert_eq!(worker.call("report_bug", claim), receipt);
    let captured = inbox.lock();
    assert_eq!(captured.len(), 1);
    let client = &captured[0].1["client"];
    assert_eq!(client["source"], "mcp-seat");
    assert_eq!(client["decision_id"], offer["decision_id"]);
    assert_eq!(client["untrusted"], true);
    assert!(client.get("seat_evidence").is_none());
    assert_eq!(client["seat"], 2);
}

async fn take_opening_decisions(
    workers: &[Worker],
    lands: &[&str],
    report_directory: &Path,
    mode: &Mood,
    inbox: &Inbox,
) {
    for (index, worker) in workers.iter().enumerate() {
        let started = Instant::now();
        let offer = worker.call("seat_next", json!({"wait_ms":25000,"full":true}));
        let delivery = started.elapsed();
        assert_eq!(offer["status"], "decision");
        assert_eq!(offer["player"], format!("P{}", index + 2));
        let words = offer["text"].as_str().unwrap();
        assert!(words.contains("Keep") && words.contains(lands[index]));
        for (other, land) in lands.iter().enumerate() {
            if index != other {
                assert!(!words.contains(land), "a different seat's hand leaked");
            }
        }
        if index == 0 {
            assert_scoped_reports(workers, &offer, report_directory);
        }
        if index == 1 {
            assert_forwarded_report(worker, &offer, mode, inbox);
        }
        let started = Instant::now();
        worker.submit(&offer, 1, json!({"pick":["keep"]})).await;
        eprintln!(
            "Seat P{} opening: offer after {delivery:?}, receipt after {:?}",
            index + 2,
            started.elapsed()
        );
        worker.submit(&offer, 1, json!({"pick":["keep"]})).await;
        let changed = worker.call(
            "seat_submit",
            json!({
                "decision_id":offer["decision_id"],"request_id":1,"answer":{"pick":["mulligan"]}
            }),
        );
        assert_eq!(changed["status"], "conflict");
    }
}

async fn finish_match(workers: &[Worker]) {
    let mut passed = [false; 3];
    let mut conceded = [false; 3];
    let mut requests = [2; 3];
    timeout(Duration::from_secs(90), async {
        while conceded.contains(&false) {
            let all_passed = !passed.contains(&false);
            for (index, worker) in workers.iter().enumerate() {
                if conceded[index] {
                    continue;
                }
                let offer = worker.call("seat_next", json!({"wait_ms":50}));
                if offer["kind"] != "priority" {
                    continue;
                }
                assert_eq!(offer["player"], format!("P{}", index + 2));
                let answer = if all_passed {
                    json!({"concede":"End the synthetic four-seat match."})
                } else {
                    json!({"pick":["pass"]})
                };
                worker.submit(&offer, requests[index], answer).await;
                requests[index] += 1;
                passed[index] = true;
                conceded[index] = all_passed;
            }
            sleep(Duration::from_millis(15)).await;
        }
    })
    .await
    .expect("all three worker seats passed and conceded");
    for worker in workers {
        let end = worker.call("seat_next", json!({"wait_ms":10000}));
        assert_eq!(
            end,
            json!({"status":"terminal","result":{"winner":{"Player":0},"reason":"LastPlayerStanding"}})
        );
    }
}

async fn set_up_mcp_seat(worker: &Worker, land: &str) {
    timeout(WAIT_BUDGET, async {
        while worker.call("seat_setup", json!({}))["status"] != "ok" {
            sleep(Duration::from_millis(100)).await;
        }
    })
    .await
    .expect("Gateway provided the waiting room setup");
    let imported = worker.call(
        "seat_deck_import",
        json!({"document":format!("60 {land}"),"name":"Synthetic deck"}),
    );
    assert_eq!(imported["status"], "imported");
    let selected = worker.call("seat_deck_select", json!({"deck_id":imported["deck_id"]}));
    assert_eq!(selected["status"], "updated");
    let profile = worker.call("seat_profile", json!({"name":"Fixture","icon":"star"}));
    assert_eq!(profile["status"], "updated");
    assert_eq!(worker.call("seat_ready", json!({}))["status"], "ready");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "requires the hosted MCP worker binary via BAYLEE_HOSTED_MCP_BIN"]
async fn three_hosted_http_workers_play_to_the_same_engine_result() {
    let (feedback, inbox, mode) = moody_service().await;
    let gateway = with_service("hosted_mcp_worker", &feedback);
    let _agent = attach_agent_seeded(&gateway, 565).await;
    let host = login(gateway.port, "mcpworkerhost", "FixtureHost");
    let game = room(gateway.port, &host, 4);
    let lands = ["Island", "Swamp", "Mountain"];
    let reports = tempfile::tempdir().unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        std::fs::set_permissions(reports.path(), std::fs::Permissions::from_mode(0o700)).unwrap();
    }
    let mut workers = Vec::new();
    for (index, land) in lands.iter().enumerate() {
        let seat = index as u32 + 1;
        let chair = grant(gateway.port, &host, &game, seat);
        let report_directory = (index == 0).then_some(reports.path());
        let worker = Worker::start(
            gateway.port,
            &game,
            seat,
            &chair,
            report_directory,
            index == 1,
        )
        .await;
        set_up_mcp_seat(&worker, land).await;
        workers.push(worker);
    }
    let cross_seat = tokio::task::block_in_place(|| {
        workers[0].request(&workers[1].bearer, "seat_next", json!({"wait_ms":0}))
    });
    assert_eq!(cross_seat.0, 401);

    timeout(WAIT_BUDGET, async {
        while row(gateway.port, &host, &game)["startable"] != true {
            sleep(Duration::from_millis(100)).await;
        }
    })
    .await
    .expect("Gateway confirmed the three seats");
    let response = http(
        gateway.port,
        "POST",
        &format!("/lobby/games/{game}/start"),
        Some(&host),
        "{}",
    );
    assert_eq!(response.0, 200);
    let response = http(
        gateway.port,
        "POST",
        &format!("/lobby/games/{game}/seat"),
        Some(&host),
        "{}",
    );
    assert_eq!(response.0, 200);
    let (mut host_ws, _) = sit(gateway.port, &game, json_field(&response.1, "seat_token")).await;
    let host_player = tokio::spawn(async move {
        let mut id = 0;
        while let Some(message) = next_msg(&mut host_ws).await {
            if let Msg::ChoiceRequest(choice) = message {
                let pending: Pending = baylee_core::wire::decode(&choice.pending).unwrap();
                let action = match pending {
                    Pending::Mulligan { .. } => PlayerAction::MulliganKeep,
                    Pending::Priority { .. } => PlayerAction::PassPriority,
                    Pending::GameOver(_) => break,
                    other => panic!("unexpected synthetic host decision: {other:?}"),
                };
                id += 1;
                send(
                    &mut host_ws,
                    &Envelope {
                        msg: Some(Msg::GuardedAction(v1::GuardedAction {
                            decision_id: choice.decision_id.unwrap(),
                            request_id: id,
                            action: baylee_core::wire::encode(&action),
                        })),
                    },
                )
                .await;
            }
        }
    });
    take_opening_decisions(&workers, &lands, reports.path(), &mode, &inbox).await;
    finish_match(&workers).await;
    for worker in workers {
        worker.stop().await;
    }
    host_player.abort();
    let _ = host_player.await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "requires the hosted MCP worker binary via BAYLEE_HOSTED_MCP_BIN"]
async fn withdrawing_a_reserved_chair_wakes_its_parked_http_call_only() {
    let gateway = spawn_gateway("hosted_mcp_revocation");
    let _agent = attach_agent(&gateway).await;
    let host = login(gateway.port, "mcprevoker", "FixtureHost");
    let game = room(gateway.port, &host, 3);
    let first = grant(gateway.port, &host, &game, 1);
    let second = grant(gateway.port, &host, &game, 2);
    let retiring = Worker::start(gateway.port, &game, 1, &first, None, false).await;
    let survivor = Worker::start(gateway.port, &game, 2, &second, None, false).await;
    let parked = tokio::task::spawn_blocking(move || {
        let reply = retiring.request(&retiring.bearer, "seat_next", json!({"wait_ms":25000}));
        (retiring, reply)
    });
    sleep(Duration::from_millis(150)).await;
    assert!(!parked.is_finished());
    assert_eq!(
        http(
            gateway.port,
            "POST",
            &format!("/lobby/games/{game}/chair/leave"),
            Some(&first),
            "{}"
        )
        .0,
        204
    );
    let (retiring, (status, body)) = timeout(Duration::from_secs(8), parked)
        .await
        .expect("the revoked grant woke the HTTP waiter")
        .unwrap();
    assert_eq!(status, 503);
    assert!(body.is_empty());
    let (status, _) =
        tokio::task::block_in_place(|| retiring.request(&retiring.bearer, "seat_setup", json!({})));
    assert_eq!(status, 503);
    let setup = survivor.call("seat_setup", json!({}));
    assert_eq!(setup["status"], "ok");
    assert_eq!(setup["seat"], "P3");
    retiring.stop().await;
    survivor.stop().await;
}

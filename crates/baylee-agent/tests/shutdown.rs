//! Actual SIGTERM must reap the engines started by the agent executable.
#![cfg(unix)]
#![allow(clippy::missing_docs_in_private_items)]

use baylee_protocol::v1::{self, Envelope};
use futures_util::{SinkExt as _, StreamExt as _};
use prost::Message as _;
use std::time::Duration;

mod support;

/// A private process group contains this test's agent and its fake engines.
/// Failure cleanup never signals a live service or a process it did not start.
struct OwnedGroup(Option<u32>);
impl Drop for OwnedGroup {
    fn drop(&mut self) {
        let Some(pid) = self.0.take() else { return };
        let _ = std::process::Command::new("/bin/kill")
            .args(["-KILL", "--", &format!("-{pid}")])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
    }
}

/// Whether a process is there, by `kill -0`.
fn lives(id: u32) -> bool {
    std::process::Command::new("/bin/kill")
        .args(["-0", &id.to_string()])
        .stderr(std::process::Stdio::null())
        .status()
        .unwrap()
        .success()
}

#[tokio::test]
async fn sigterm_reaps_the_actual_agents_owned_engine() {
    stops_with_its_engine(None).await;
}

/// systemd signals a whole service at once: under a gateway's supervisor
/// neither the agent nor its engine hears it, and the end of the pipe stops
/// both.
#[tokio::test]
async fn a_supervised_agent_stops_by_its_pipe_alone() {
    stops_with_its_engine(Some(Pipe::EndsWithTheWord)).await;
}

/// A supervisor that was killed says nothing. Its gateway stores its games
/// then, and needs the engines for that: they go once it is gone.
#[tokio::test]
async fn an_agent_whose_supervisor_is_gone_stays_until_its_gateway_is_done() {
    stops_with_its_engine(Some(Pipe::Ends)).await;
}

/// How a supervisor's pipe ends.
#[derive(Clone, Copy, PartialEq)]
enum Pipe {
    EndsWithTheWord,
    Ends,
}

#[allow(clippy::too_many_lines)] // one process followed from start to end
async fn stops_with_its_engine(pipe: Option<Pipe>) {
    let supervised = pipe.is_some();
    let temp = tempfile::tempdir().unwrap();
    let fake = support::executable(temp.path());
    let pidfile = temp.path().join("engine.pid");
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let mut command = tokio::process::Command::new(env!("CARGO_BIN_EXE_baylee-agent"));
    if supervised {
        command.env("BAYLEE_SUPERVISED", "1");
    }
    let mut agent = command
        .env("BAYLEE_AGENT_TOKEN", "test-placeholder")
        .env("BAYLEE_GATEWAY", format!("http://{address}"))
        .env("BAYLEE_ENGINE_BIN", &fake)
        .env_remove("BAYLEE_ENGINE_BINS")
        .env("BAYLEE_TEST_CHILD_PID", &pidfile)
        .env_remove("RUST_LOG")
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .process_group(0)
        .kill_on_drop(true)
        .spawn()
        .unwrap();
    let pid = agent.id().unwrap();
    let mut group = OwnedGroup(Some(pid));
    let result = tokio::time::timeout(Duration::from_secs(10), async {
        let (tcp, _) = listener.accept().await?;
        let mut ws = tokio_tungstenite::accept_async(tcp).await?;
        let hello = ws.next().await.ok_or("missing hello")??;
        let hello = Envelope::decode(hello.into_data())?;
        if !matches!(hello.msg, Some(v1::envelope::Msg::AgentHello(_))) {
            return Err("wrong hello".into());
        }
        ws.send(tokio_tungstenite::tungstenite::Message::Binary(
            Envelope {
                msg: Some(v1::envelope::Msg::StartEngine(v1::StartEngine {
                    execution: baylee_protocol::execution::Identity::native(
                        baylee_protocol::execution::Variant::StandardLoops,
                        "test-build",
                        "test-revision",
                        19,
                    )
                    .to_metadata(),
                    game_id: "shutdown-test".into(),
                    engine_token: "test-placeholder".into(),
                    gateway_url: format!("ws://{address}/engine/ws"),
                    kind: "ranked".into(),
                })),
            }
            .encode_to_vec()
            .into(),
        ))
        .await?;
        while !pidfile.exists() {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        let child: u32 = std::fs::read_to_string(&pidfile)?.parse()?;
        if !lives(child) {
            return Err("fake engine did not start".into());
        }
        let whom = if supervised {
            format!("-{pid}")
        } else {
            pid.to_string()
        };
        let signal = tokio::process::Command::new("/bin/kill")
            .args(["-TERM", "--", &whom])
            .status()
            .await?;
        if !signal.success() {
            return Err("SIGTERM failed".into());
        }
        if supervised {
            tokio::time::sleep(Duration::from_millis(500)).await;
            if agent.try_wait()?.is_some() || !lives(child) {
                return Err("a supervised process heard the signal".into());
            }
            let mut order = agent.stdin.take().ok_or("no pipe")?;
            if pipe == Some(Pipe::EndsWithTheWord) {
                tokio::io::AsyncWriteExt::write_all(&mut order, b"stop\n").await?;
            }
            drop(order);
        }
        if pipe == Some(Pipe::Ends) {
            tokio::time::sleep(Duration::from_millis(500)).await;
            if agent.try_wait()?.is_some() || !lives(child) {
                return Err("the gateway has no engine to ask for its games".into());
            }
            ws.close(None).await?;
        }
        let exit = agent.wait().await?;
        if !exit.success() {
            return Err("agent did not shut down successfully".into());
        }
        if lives(child) {
            return Err("engine was not reaped before agent exit".into());
        }
        // Agent success plus disappearance of its only engine proves cleanup.
        // Disarm before the reaped leader PID can ever be reused.
        group.0 = None;
        drop(ws);
        Ok::<(), Box<dyn std::error::Error>>(())
    })
    .await;
    // Only on failure/timeout: stop this test's group, then reap the agent.
    drop(group);
    let _ = agent.wait().await;
    let mut log = String::new();
    if let Some(mut out) = agent.stdout.take() {
        let read = tokio::io::AsyncReadExt::read_to_string(&mut out, &mut log);
        tokio::time::timeout(Duration::from_secs(5), read)
            .await
            .expect("nobody holds the agent's output")
            .unwrap();
    }
    assert!(
        matches!(result, Ok(Ok(()))),
        "shutdown regression: {result:?}\n{log}"
    );
    // What it says of itself where nobody chose what it is to say.
    let said: Vec<&str> = log
        .lines()
        .filter_map(|line| Some(line.split_once("baylee_agent::life")?.1))
        .collect();
    let has = |what: &str| said.iter().filter(|line| line.contains(what)).count();
    for what in [
        "agent started",
        "engine started",
        "engine ended",
        "agent ended",
    ] {
        assert_eq!(has(what), 1, "{what}: {log}");
    }
    let ended = said.iter().find(|line| line.contains("engine ended"));
    let ended = ended.unwrap();
    for what in ["shutdown-test", "ranked", "secs", "the agent let go of it"] {
        assert!(ended.contains(what), "{what}: {ended}");
    }
}

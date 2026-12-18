//! A real offline room, its owned rules worker and a separate stdio companion.
#![cfg(feature = "dev-control")]

use anyhow::Context as _;
use baylee_client_e2e::prelude::*;
use rmcp::{RoleClient, ServiceExt as _, model::CallToolRequestParams, service::RunningService};
use serde_json::{Value, json};
use std::{
    process::Stdio,
    time::{Duration, Instant},
};

#[path = "seat_desktop/api.rs"]
mod api;
#[path = "seat_desktop/dialog.rs"]
mod dialog;
#[path = "seat_desktop/hosts.rs"]
mod hosts;
#[path = "seat_desktop/live.rs"]
mod live;
#[path = "seat_desktop/multiplayer.rs"]
mod multiplayer;
#[path = "seat_desktop/online.rs"]
mod online;

/// The harness kills its client on failure. Clean up the test's own native
/// credential even if a failed assertion kept the room from revoking it.
struct Invitation(String);

impl Drop for Invitation {
    fn drop(&mut self) {
        if let Ok(entry) = baylee_keyring::Entry::new("Baylee Game Seat MCP", &self.0) {
            let _ = entry.delete_credential();
        }
    }
}

fn open_offline_duel(client: &mut Client) -> Result<()> {
    open_offline_table(client, 2)
}

fn open_offline_table(client: &mut Client, players: u8) -> Result<()> {
    client.play_offline()?;
    client.click(press("Play(CreateTable)"))?;
    client.wait_until("the table configuration", |s| {
        s.control("Play(Open)").is_some()
    })?;
    client.click(press("Play(Template(Mixed))"))?;
    client.click(press(format!("Play(Players({players}))")))?;
    client.click(press("Play(Open)"))
}

async fn call_tool(
    tools: &RunningService<RoleClient, ()>,
    name: &'static str,
    args: Value,
) -> Result<Value> {
    let request = CallToolRequestParams::new(name)
        .with_arguments(args.as_object().context("object arguments")?.clone());
    let started = Instant::now();
    let result = tools.call_tool(request).await?;
    ensure!(result.is_error != Some(true), "{name} failed");
    let text = result
        .content
        .first()
        .and_then(|item| item.as_text())
        .context("seat result")?;
    let reply: Value = serde_json::from_str(&text.text)?;
    if std::env::var_os("BAYLEE_MCP_TRACE_CALLS").is_some() {
        eprintln!(
            "{}",
            json!({
                "tool": name,
                "status": reply["status"],
                "elapsed_us": started.elapsed().as_micros(),
                "result_bytes": text.text.len(),
                "decision_text_bytes": reply["text"].as_str().map(str::len),
            })
        );
    }
    Ok(reply)
}

async fn submit_until_receipt(
    tools: &RunningService<RoleClient, ()>,
    answer: &Value,
) -> Result<()> {
    let deadline = Instant::now() + Duration::from_secs(15);
    loop {
        let receipt = call_tool(tools, "seat_submit", answer.clone()).await?;
        if receipt["status"] == "accepted" {
            return Ok(());
        }
        ensure!(
            receipt["status"] == "receipt_pending" && Instant::now() < deadline,
            "move receipt {receipt}"
        );
    }
}

async fn sample_open_mulligan(tools: &RunningService<RoleClient, ()>, decision: u64) -> Result<()> {
    if std::env::var_os("BAYLEE_MCP_TRACE_CALLS").is_some() {
        for _ in 0..20 {
            let current = call_tool(tools, "seat_next", json!({"wait_ms":0,"full":true})).await?;
            ensure!(current["status"] == "decision" && current["decision_id"] == decision);
        }
    }
    Ok(())
}

fn verify_offline_setup(setup: &Value) -> Result<()> {
    ensure!(setup["status"] == "ok" && setup["table"]["online"] == false);
    ensure!(setup["table"]["mode"] == "duel");
    ensure!(setup["table"]["seats"][1]["controller"] == "mcp");
    Ok(())
}

async fn play(client: &mut Client, id: &Invitation) -> Result<()> {
    let binary =
        std::env::var_os("BAYLEE_E2E_CLIENT").context("Select the dev-control client binary")?;
    let mut child = tokio::process::Command::new(binary)
        .args(["--mcp-seat", &id.0])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .spawn()?;
    let stdout = child.stdout.take().context("missing MCP stdout")?;
    let stdin = child.stdin.take().context("missing MCP stdin")?;
    let exercise = async {
        let tools = ().serve((stdout, stdin)).await?;
        let call = |name, args| call_tool(&tools, name, args);
        let (ready, approval) = tokio::join!(biased;
            call("seat_ready", json!({"setup_only":true})), async {
                tokio::task::block_in_place(|| dialog::approve(client, 1, Duration::from_secs(20)))
            }
        );
        approval?;
        let ready = ready?;
        ensure!(
            ready["status"] == "configuring",
            "unexpected readiness {ready}"
        );
        verify_offline_setup(&call("seat_setup", json!({})).await?)?;
        let selected = call(
            "seat_deck_set",
            json!({"document":"60 Forest", "name":"Local Canopy"}),
        )
        .await?;
        ensure!(selected["status"] == "updated", "{selected}");
        ensure!(selected["deck"] == "Local Canopy");
        ensure!(call("seat_setup", json!({})).await?["deck"] == "Local Canopy");
        let named = call("seat_profile", json!({"name":"Canopy", "icon":"star"})).await?;
        ensure!(named["status"] == "updated", "{named}");
        let ready = call("seat_ready", json!({})).await?;
        ensure!(ready["status"] == "ready" && ready["seat"] == "P2" && ready["reports"] == true);
        for _ in 0..2 {
            ensure!(call("seat_next", json!({"wait_ms": 10})).await?["status"] == "waiting");
        }
        client.wait_until("the room shows the agent is ready", |s| {
            s.shows("Canopy")
                && s.shows("\u{f005}")
                && s.shows("Local Canopy")
                && s.shows("MCP agent · seat 2 · Ready")
        })?;
        dialog::show_ready(client, id)?;
        client.screenshot("mcp-chair-deck-and-profile")?;
        let (next, start) = tokio::join!(biased;
            call("seat_next", json!({"wait_ms": 25000, "full": true})), async {
                tokio::task::block_in_place(|| client.click(press("Room(StartRoom(0))")))
            }
        );
        start?;
        let next = next?;
        ensure!(
            next["status"] == "decision"
                && next["text"]
                    .as_str()
                    .is_some_and(|s| s.contains("Keep") && s.contains("Forest")),
            "missing opening mulligan"
        );
        let decision = next["decision_id"]
            .as_u64()
            .context("opening decision id")?;
        sample_open_mulligan(&tools, decision).await?;
        ensure!(
            call("seat_profile", json!({"name":"Late edit"})).await?["status"] == "setup_closed"
        );
        let answer =
            json!({"decision_id": decision, "request_id": 1, "answer": {"pick": ["keep"]}});
        let report = json!({"decision_id": decision, "request_id": 1, "observed":"Desktop smoke observation","expected":"Desktop smoke expectation"});
        let mut report_id = None;
        for _ in 0..2 {
            submit_until_receipt(&tools, &answer).await?;
            let saved = call("report_bug", report.clone()).await?;
            ensure!(saved["status"] == "saved_locally", "report receipt {saved}");
            let id = saved["report_id"].as_str().context("report id")?.to_owned();
            if let Some(previous) = report_id.replace(id.clone()) {
                ensure!(id == previous);
            }
        }
        tools.cancel().await?;
        Ok::<(), anyhow::Error>(())
    };
    let result = tokio::time::timeout(Duration::from_secs(90), exercise).await;
    if tokio::time::timeout(Duration::from_secs(2), child.wait())
        .await
        .is_err()
    {
        child.kill().await?;
        child.wait().await?;
    }
    result.context("seat companion test timed out")?
}

#[test]
#[ignore = "opens a client window for the German room and agent setup"]
fn german_room_keeps_the_same_pairing_across_sizes() {
    e2e::run_with(
        Launch::new().lang("de").viewport(Viewport::FULL_HD),
        |client| {
            client.play_offline()?;
            client.click(press("Play(CreateTable)"))?;
            client.wait_until("the table configuration", |s| {
                s.control("Play(Open)").is_some()
            })?;
            client.click(press("Play(Players(3))"))?;
            client.hover(at(4., 4.))?;
            client.settled()?.expect_layout_ok()?;
            client.screenshot("settings")?;
            client.click(press("Play(Open)"))?;
            let pair = "Room(Mcp(Pair(1)))";
            client.wait_until("the second chair", |s| s.control(pair).is_some())?;
            client.steady_control(pair)?;
            client.settled()?.expect_layout_ok()?;
            client.screenshot("room")?;
            client.click(press(pair))?;
            let invite = dialog::read_invite(client, 1, &[])?;
            for size in [Viewport::FULL_HD, Viewport::DESKTOP_FLOOR] {
                client.resize(size)?;
                let screen = client.wait_until("the registration and the game prompt", |s| {
                    s.shows(&invite.0) && s.shows("seat_ready") && s.shows("seat_submit")
                })?;
                ensure!(screen.control("Room(Mcp(CopyPrompt(1)))").is_some());
                client.settled()?.expect_layout_ok()?;
                client.screenshot("mcp")?;
            }
            client.press("Escape")?;
            client.wait_until("the paired chair", |s| {
                s.control("Room(Mcp(Setup(1)))").is_some() && !s.shows(&invite.0)
            })?;
            client.settled()?.expect_layout_ok()?;
            client.screenshot("paired")?;
            Ok(())
        },
    );
}

#[test]
#[ignore = "opens a client window and pairs its isolated seat companion"]
fn offline_room_pairs_replaces_and_plays_a_real_mcp_chair() {
    e2e::run_with(
        Launch::new()
            .lang("en")
            .setting("reduce_motion", true.into()),
        |client| {
            open_offline_duel(client)?;
            let first = dialog::invite(client, 1, &[])?;
            client.click(press("Shared(OpenMenu(Seat(1)))"))?;
            client.wait_until("the seat release option", |s| s.shows("Revoke MCP access"))?;
            client.click(label(
                "Revoke MCP access and return this chair to the house",
            ))?;
            client.wait_until("the house recovered its chair", |s| {
                s.control("Room(Mcp(Setup(1)))").is_none()
                    && s.control("Shared(OpenMenu(Seat(1)))").is_some()
            })?;
            let second = dialog::invite(client, 1, &[&first])?;
            ensure!(
                first.0 != second.0,
                "a replacement received the retired invitation"
            );
            dialog::examples(client, &second)?;
            let runtime = tokio::runtime::Builder::new_multi_thread()
                .worker_threads(2)
                .enable_all()
                .build()?;
            runtime.block_on(play(client, &second))
        },
    );
}

//! Drive a real desktop, two stdio companions and the owned Central stack.
use super::{Invitation, Stdio, Value, json};
use anyhow::Context as _;
use baylee_client_e2e::prelude::*;
use rmcp::{RoleClient, ServiceExt as _, model::CallToolRequestParams, service::RunningService};
use std::{path::PathBuf, time::Duration};
use tokio::process::Child;

struct Companion {
    service: RunningService<RoleClient, ()>,
    process: Child,
}

impl Companion {
    async fn start(invite: &Invitation) -> Result<Self> {
        let binary = std::env::var_os("BAYLEE_E2E_CLIENT").context("dev-control client binary")?;
        let mut process = tokio::process::Command::new(binary)
            .args(["--mcp-seat", &invite.0])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .kill_on_drop(true)
            .spawn()?;
        let stdout = process.stdout.take().context("companion stdout")?;
        let stdin = process.stdin.take().context("companion stdin")?;
        Ok(Self {
            service: ().serve((stdout, stdin)).await?,
            process,
        })
    }

    async fn call(&self, tool: &'static str, args: Value) -> Result<Value> {
        let request = CallToolRequestParams::new(tool)
            .with_arguments(args.as_object().context("object arguments")?.clone());
        let result = self.service.call_tool(request).await?;
        ensure!(result.is_error != Some(true), "{tool} failed");
        let text = result
            .content
            .first()
            .and_then(|item| item.as_text())
            .context("seat result")?;
        Ok(serde_json::from_str(&text.text)?)
    }

    async fn close(mut self) -> Result<()> {
        self.service.cancel().await?;
        if tokio::time::timeout(Duration::from_secs(2), self.process.wait())
            .await
            .is_err()
        {
            self.process.kill().await?;
            self.process.wait().await?;
        }
        Ok(())
    }
}

fn sign_in(client: &Client, account: &PathBuf) -> Result<()> {
    let account: Value = serde_json::from_slice(&std::fs::read(account)?)?;
    let saved = |screen: &Screen| {
        screen.controls().iter().find_map(|control| {
            let row = control
                .press
                .strip_prefix("Front(SelectGateway(")?
                .strip_suffix("))")?;
            screen.control(&format!("Front(ForgetGateway({row}))"))?;
            Some(control.press.clone())
        })
    };
    let door = client.wait_until("the local gateway row", |s| saved(s).is_some())?;
    client.click(press(saved(&door).context("local gateway row")?))?;
    client.wait_until("Central sign-in", |s| {
        s.control("Shared(Focus(Username))").is_some()
    })?;
    client.click(press("Shared(Focus(Username))"))?;
    client.type_text(account["username"].as_str().context("fixture username")?)?;
    client.click(press("Shared(Focus(Password))"))?;
    client.type_text(account["password"].as_str().context("fixture password")?)?;
    client.click(press("Front(Submit)"))?;
    client.wait_until("the online Play navigation", |s| {
        s.shows("Play") && !s.shows("Password")
    })?;
    if client.screen()?.control("Play(CreateTable)").is_none() {
        client.click(label("Play"))?;
    }
    client.wait_until("the online Create table control", |s| {
        s.control("Play(CreateTable)").is_some()
    })?;
    Ok(())
}

fn seat_deck(client: &Client, seat: u8) -> Result<()> {
    client.click(press(format!("Room(RoomDeckPicker({seat}))")))?;
    let prefix = format!("Room(RoomDeck(0, {seat}, ");
    client.wait_until("the starter deck picker", |s| {
        s.controls()
            .iter()
            .any(|control| control.press.starts_with(&prefix))
    })?;
    client.click(press_prefix(prefix))
}

fn invite(
    client: &mut Client,
    seat: u8,
    previous: &[&Invitation],
    reports: bool,
) -> Result<Invitation> {
    let menu = format!("Shared(OpenMenu(Seat({seat})))");
    client.wait_until("the chair menu", |s| s.control(&menu).is_some())?;
    client.click(press(&menu))?;
    let option = if reports {
        "Pair an MCP agent and allow private bug reports"
    } else {
        "Pair an MCP agent"
    };
    client.wait_until("the MCP pairing menu", |s| s.shows(option))?;
    if seat == 1 {
        client.screenshot("01-seat-menu")?;
    }
    client.click(label(option))?;
    let find_id = |screen: &Screen| {
        screen
            .texts()
            .filter_map(|line| line.split_once("--mcp-seat "))
            .filter_map(|(_, tail)| tail.split_whitespace().next())
            .map(|id| id.trim_matches(|c: char| !c.is_ascii_hexdigit()))
            .find(|id| id.split('.').count() == 3 && !previous.iter().any(|invite| invite.0 == *id))
            .map(str::to_owned)
    };
    let setup = client.wait_until("the new public companion address", |s| find_id(s).is_some())?;
    Ok(Invitation(find_id(&setup).context("new invitation")?))
}

async fn approve(
    client: &mut Client,
    companion: &Companion,
    seat: &str,
    reports: bool,
) -> Result<()> {
    let (ready, click) = tokio::join!(biased; companion.call("seat_ready", json!({})), async {
        tokio::task::block_in_place(|| {
            let screen = client.wait_until("the new instance approval", |s| s.shows("Approve instance "))?;
            let button = screen.texts().find(|line| line.starts_with("Approve instance ")).context("approval button")?;
            if reports {
                client.screenshot("02-approve-instance")?;
            }
            client.click(label(button))
        })
    });
    click?;
    let ready = ready?;
    ensure!(ready["status"] == "ready" && ready["seat"] == seat && ready["reports"] == reports);
    for _ in 0..2 {
        ensure!(companion.call("seat_next", json!({"wait_ms":10})).await?["status"] == "waiting");
    }
    Ok(())
}

async fn exercise(client: &mut Client, one: &Invitation, two: &Invitation) -> Result<()> {
    let first = Companion::start(one).await?;
    let second = Companion::start(two).await?;
    approve(client, &first, "P2", true).await?;
    approve(client, &second, "P3", false).await?;
    client.wait_until("both MCP chairs ready", |s| {
        s.texts().filter(|line| *line == "Ready").count() >= 2
    })?;
    client.screenshot("03-two-seats-ready")?;
    client.click(press("Room(StartRoom(0))"))?;
    let await_mulligan = json!({"wait_ms":25000,"full":true});
    let (a, b) = tokio::try_join!(
        first.call("seat_next", await_mulligan.clone()),
        second.call("seat_next", await_mulligan),
    )?;
    for result in [&a, &b] {
        ensure!(result["status"] == "decision");
        let words = result["text"].as_str().context("opening hand text")?;
        ensure!(
            words.contains("Keep") && !words.contains("dev_admin") && !words.contains("LLM-MCP")
        );
    }
    let answer = |offer: &Value| json!({"decision_id":offer["decision_id"],"request_id":1,"answer":{"pick":["keep"]}});
    for _ in 0..2 {
        ensure!(first.call("seat_submit", answer(&a)).await?["status"] == "accepted");
    }
    ensure!(second.call("seat_submit", answer(&b)).await?["status"] == "accepted");
    client.wait_until("the host's opening hand", |s| {
        s.shows("Keep") && s.shows("Mulligan")
    })?;
    client.click(label("Keep"))?;
    let mut received_priority = false;
    for _ in 0..5 {
        let screen = client.screen()?;
        if screen.shows("Pass") {
            let _ = client.click(label("Pass"));
        }
        let (a, b) = tokio::try_join!(
            first.call("seat_next", json!({"wait_ms":1500})),
            second.call("seat_next", json!({"wait_ms":1500})),
        )?;
        if a["kind"] == "priority" || b["kind"] == "priority" {
            received_priority = true;
            break;
        }
    }
    ensure!(
        received_priority,
        "an online MCP chair did not receive priority"
    );
    let report = json!({"request_id":1,"decision_id":a["decision_id"],"observed":"Synthetic observation","expected":"Synthetic expectation"});
    let saved = first.call("report_bug", report.clone()).await?;
    ensure!(saved["status"] == "saved_locally");
    ensure!(first.call("report_bug", report).await?["report_id"] == saved["report_id"]);
    client.wait_until("both disclosed seats playing", |s| {
        s.shows("LLM-MCP-P2") && s.shows("LLM-MCP-P3")
    })?;
    client.screenshot("04-table-mcp-seats")?;
    first.close().await?;
    second.close().await?;
    Ok(())
}

#[test]
#[ignore = "opens a client window against an owned cargo dev stack up --central fixture"]
fn online_room_pairs_two_agents_and_applies_real_gateway_answers() {
    let account = PathBuf::from(
        std::env::var_os("BAYLEE_E2E_ONLINE_ACCOUNT").expect("synthetic stack account file"),
    );
    let gateway =
        std::env::var("BAYLEE_E2E_ONLINE_GATEWAY").expect("loopback gateway of the owned stack");
    assert!(
        gateway
            .strip_prefix("http://127.0.0.1:")
            .is_some_and(|port| port.parse::<u16>().is_ok())
    );
    e2e::run_with(
        Launch::new()
            .lang("en")
            .setting("reduce_motion", true.into())
            .env("BAYLEE_GATEWAY", &gateway)
            .env("BAYLEE_CENTRAL_DEV_ENDPOINT", "http://127.0.0.1:28790"),
        |client| {
            sign_in(client, &account)?;
            client.click(press("Play(CreateTable)"))?;
            client.click(press("Play(Players(3))"))?;
            client.click(press("Play(Open)"))?;
            client.wait_until("the waiting room", |s| {
                s.control("Room(RoomDeckPicker(2))").is_some()
            })?;
            for seat in 0..3 {
                seat_deck(client, seat)?;
            }
            let first = invite(client, 1, &[], true)?;
            let second = invite(client, 2, &[&first], false)?;
            tokio::runtime::Builder::new_multi_thread()
                .worker_threads(2)
                .enable_all()
                .build()?
                .block_on(async {
                    tokio::time::timeout(
                        Duration::from_secs(100),
                        exercise(client, &first, &second),
                    )
                    .await
                    .context("online MCP exercise timed out")?
                })
        },
    );
}

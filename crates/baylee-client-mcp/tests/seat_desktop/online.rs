//! Drive a real desktop, two stdio companions and the owned Central stack.
use super::{Invitation, Stdio, Value, call_tool, dialog, json, submit_until_receipt};
use anyhow::Context as _;
use baylee_client_e2e::prelude::*;
use rmcp::{RoleClient, ServiceExt as _, service::RunningService};
use std::{path::PathBuf, time::Duration};
use tokio::process::Child;

pub(super) struct Companion {
    service: RunningService<RoleClient, ()>,
    process: Child,
}

impl Companion {
    pub(super) async fn start(invite: &Invitation) -> Result<Self> {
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

    pub(super) async fn call(&self, tool: &'static str, args: Value) -> Result<Value> {
        call_tool(&self.service, tool, args).await
    }

    pub(super) async fn submit(&self, offer: &Value, request: u64, answer: Value) -> Result<()> {
        submit_until_receipt(
            &self.service,
            &json!({"decision_id":offer["decision_id"],"request_id":request,"answer":answer}),
        )
        .await
    }

    pub(super) async fn close(mut self) -> Result<()> {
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

fn sign_in(client: &Client, username: &str, password: &str) -> Result<()> {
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
    let door = client.wait_until("Central sign-in or the local gateway row", |s| {
        s.control("Shared(Focus(Username))").is_some() || saved(s).is_some()
    })?;
    if door.control("Shared(Focus(Username))").is_none() {
        client.click(press(saved(&door).context("local gateway row")?))?;
    }
    client.wait_until("Central sign-in", |s| {
        s.control("Shared(Focus(Username))").is_some()
    })?;
    client.click(press("Shared(Focus(Username))"))?;
    client.type_text(username)?;
    client.click(press("Shared(Focus(Password))"))?;
    client.type_text(password)?;
    client.click(press("Front(Submit)"))?;
    client.wait_for("Central authentication", Duration::from_secs(90), |s| {
        s.state()["account"]["central_ready"] == true
            && s.state()["account"]["front_moving"] != true
    })?;
    for _ in 0..3 {
        let screen = client.wait_until("admission or the saved gateway row", |s| {
            s.state()["account"]["gateway_authenticated"] == true
                || s.control("GotIt").is_some()
                || (saved(s).is_some()
                    && s.shows("Online · Compatible")
                    && s.state()["account"]["front_moving"] != true)
        })?;
        if screen.control("GotIt").is_some() {
            client.click(press("GotIt"))?;
        } else if screen.state()["account"]["gateway_authenticated"] == true {
            break;
        } else if let Some(row) = saved(&screen) {
            client.steady_control(&row)?;
            client.click(press(row))?;
            break;
        }
    }
    client.wait_until("online gateway admission", |s| {
        s.state()["account"]["gateway_authenticated"] == true
    })?;
    client.wait_until("the online lobby or an existing waiting room", |s| {
        [
            "Play(CreateTable)",
            "Hub(Tab(Tables))",
            "Room(RoomDeckPicker(2))",
        ]
        .iter()
        .any(|way| s.control(way).is_some())
    })?;
    Ok(())
}

fn seat_deck(client: &Client, seat: u8) -> Result<()> {
    client.click(press(format!("Room(RoomDeckPicker({seat}))")))?;
    let prefix = format!("Room(RoomDeck(0, {seat}, ");
    let picker = client.wait_until("the starter deck picker", |s| {
        s.controls()
            .iter()
            .any(|control| control.press.starts_with(&prefix))
    })?;
    let choices: Vec<_> = picker
        .controls()
        .iter()
        .filter(|control| control.press.starts_with(&prefix))
        .collect();
    let chosen = choices[usize::from(seat) % choices.len()];
    client.click(press(&chosen.press))
}

async fn approve(client: &mut Client, companion: &Companion, seat: u8) -> Result<()> {
    let (ready, click) = tokio::join!(biased; companion.call("seat_ready", json!({})), async {
        tokio::task::block_in_place(|| dialog::approve(client, seat, Duration::from_secs(20)))
    });
    click?;
    let ready = ready?;
    if seat == 1 {
        ensure!(ready["status"] == "deck_required", "{ready}");
    } else {
        ensure!(
            ready["status"] == "ready"
                && ready["seat"] == format!("P{}", seat + 1)
                && ready["reports"] == true,
            "{ready}"
        );
    }
    for _ in 0..2 {
        ensure!(companion.call("seat_next", json!({"wait_ms":10})).await?["status"] == "waiting");
    }
    Ok(())
}

async fn assign_private_deck(first: &Companion, second: &Companion) -> Result<()> {
    let setup = first.call("seat_setup", json!({})).await?;
    ensure!(setup["status"] == "ok" && setup["table"]["online"] == true);
    ensure!(
        setup["table"]["mode"] == "free_for_all"
            && setup["table"]["seats"].as_array().unwrap().len() == 3
    );
    ensure!(setup["deck"].is_null() && !setup.to_string().contains("synthetic"));
    ensure!(setup["deck_locked"] == false);
    let assigned = second.call("seat_setup", json!({})).await?;
    ensure!(assigned["deck_locked"] == true && assigned["deck"].is_string());
    let blocked = second
        .call(
            "seat_deck_set",
            json!({"name":"Forbidden","document":"60 Mountain"}),
        )
        .await?;
    ensure!(blocked["status"] == "deck_locked");
    ensure!(second.call("seat_setup", json!({})).await?["deck"] == assigned["deck"]);
    let imported = first
        .call(
            "seat_deck_import",
            json!({"document":"60 Island", "name":"Island Alternative"}),
        )
        .await?;
    ensure!(imported["status"] == "imported", "{imported}");
    let choice = json!({"deck_id":imported["deck_id"]});
    ensure!(second.call("seat_deck_select", choice.clone()).await?["status"] == "unknown_deck");
    let selected = first.call("seat_deck_select", choice).await?;
    ensure!(selected["status"] == "updated", "{selected}");
    ensure!(selected["deck"] == "Island Alternative");
    let replaced = first
        .call(
            "seat_deck_set",
            json!({"name":"Independent Grove", "document":"60 Forest"}),
        )
        .await?;
    ensure!(
        replaced["status"] == "updated" && replaced["deck"] == "Independent Grove",
        "{replaced}"
    );
    ensure!(first.call("seat_setup", json!({})).await?["deck"] == "Independent Grove");
    let named = first
        .call("seat_profile", json!({"name":"Canopy", "icon":"star"}))
        .await?;
    ensure!(named["status"] == "updated", "{named}");
    ensure!(first.call("seat_ready", json!({})).await?["status"] == "ready");
    Ok(())
}

async fn exercise(client: &mut Client, one: &Invitation, two: &Invitation) -> Result<()> {
    let first = Companion::start(one).await?;
    let second = Companion::start(two).await?;
    approve(client, &first, 1).await?;
    approve(client, &second, 2).await?;
    assign_private_deck(&first, &second).await?;
    client.wait_until("both MCP chairs ready", |s| {
        s.shows("Canopy")
            && s.shows("\u{f005}")
            && s.shows("Independent Grove")
            && s.shows("MCP agent · seat 2 · Ready")
            && s.shows("MCP agent · seat 3 · Ready")
    })?;
    dialog::show_ready(client, one)?;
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
    ensure!(
        a["text"]
            .as_str()
            .is_some_and(|text| text.contains("Forest"))
    );
    ensure!(
        first
            .call("seat_profile", json!({"name":"Late edit"}))
            .await?["status"]
            == "setup_closed"
    );
    let answer = |offer: &Value| json!({"decision_id":offer["decision_id"],"request_id":1,"answer":{"pick":["keep"]}});
    for _ in 0..2 {
        ensure!(first.call("seat_submit", answer(&a)).await?["status"] == "accepted");
    }
    ensure!(second.call("seat_submit", answer(&b)).await?["status"] == "accepted");
    client.wait_until("the host's opening hand", |s| s.control("Keep").is_some())?;
    client.click(press("Keep"))?;
    let mut received_priority = false;
    for _ in 0..5 {
        let screen = client.screen()?;
        if screen.control("Pass").is_some() {
            client.click(press("Pass"))?;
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
    for (companion, offer) in [(&first, &a), (&second, &b)] {
        let report = json!({"request_id":1,"decision_id":offer["decision_id"],"observed":"Synthetic observation","expected":"Synthetic expectation"});
        let saved = companion.call("report_bug", report.clone()).await?;
        ensure!(saved["status"] == "saved_locally");
        ensure!(companion.call("report_bug", report).await?["report_id"] == saved["report_id"]);
    }
    client.wait_until("both disclosed seats playing", |s| {
        // The narrow seat chip ellipsizes long names. Its hover hint
        // carries the full disclosed identity, including the profile icon.
        s.shows("LLM-MCP-P2")
            && s.shows("LLM-MCP-P3")
            && s.shows("\u{f005}")
            && s.state()["chips"][1]["hint"]
                .as_str()
                .is_some_and(|hint| hint.contains("LLM-MCP-P2 ★ Canopy"))
    })?;
    client.screenshot("04-table-mcp-seats")?;
    revoke_first_chair(client, &second).await?;
    first.close().await?;
    second.close().await
}

async fn revoke_first_chair(client: &mut Client, second: &Companion) -> Result<()> {
    client.click(press("ToggleGameMenu"))?;
    client.wait_until("the table settings action", |s| {
        s.control("Settings").is_some()
    })?;
    client.click(press("Settings"))?;
    client.click(press("Settings(Section(Gameplay))"))?;
    client.wait_until("MCP revocation at the table", |s| {
        s.control("Room(Mcp(Revoke(1)))").is_some()
    })?;
    client.screenshot("05-table-revocation")?;
    client.click(press("Room(Mcp(Revoke(1)))"))?;
    client.wait_until("the retired chair's controls are gone", |s| {
        s.control("Room(Mcp(Revoke(1)))").is_none() && s.control("Room(Mcp(Revoke(2)))").is_some()
    })?;
    let remaining = second.call("seat_next", json!({"wait_ms":10})).await?;
    ensure!(matches!(
        remaining["status"].as_str(),
        Some("waiting" | "decision")
    ));
    Ok(())
}

#[test]
#[ignore = "opens a client window against an owned Central and gateway fixture"]
fn online_room_pairs_two_agents_and_applies_real_gateway_answers() {
    let fixture = fixture().expect("owned online test fixture");
    // A freshly provisioned local stack has no starter decks.
    if std::env::var_os("BAYLEE_E2E_ONLINE_NATIVE_FIXTURE").is_none() {
        let mut account = baylee_account::Account::login(
            baylee_account::Endpoint::development(&fixture.central).unwrap(),
            fixture.username.clone(),
            fixture.password.to_string(),
            vec![],
        )
        .expect("sign in to owned Central");
        if account.list_decks().unwrap().is_empty() {
            account
                .save_deck(
                    None,
                    None,
                    baylee_account::decks::DeckDraft {
                        name: "Island test".into(),
                        format: "freeform".into(),
                        cards: vec!["60 Island".into()],
                        ..Default::default()
                    },
                )
                .expect("seed empty test library");
        }
    }
    e2e::run_with(
        Launch::new()
            .lang("en")
            .setting("reduce_motion", true.into())
            .env("BAYLEE_GATEWAY", &fixture.gateway)
            .env("BAYLEE_CENTRAL_DEV_ENDPOINT", &fixture.central),
        |client| {
            sign_in(client, &fixture.username, &fixture.password)?;
            if client
                .screen()?
                .control("Room(RoomDeckPicker(2))")
                .is_none()
            {
                client.open_the_tables()?;
                client.click(press("Play(CreateTable)"))?;
                client.wait_until("the table configuration", |s| {
                    s.control("Play(Open)").is_some()
                })?;
                client.click(press("Play(Template(Mixed))"))?;
                client.click(press("Play(Players(3))"))?;
                client.click(press("Play(Open)"))?;
            }
            client.wait_until("the waiting room", |s| {
                s.control("Room(RoomDeckPicker(2))").is_some()
            })?;
            for seat in [0, 2] {
                seat_deck(client, seat)?;
            }
            let first = dialog::invite(client, 1, &[])?;
            let second = dialog::invite(client, 2, &[&first])?;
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

struct Fixture {
    gateway: String,
    central: String,
    username: String,
    password: zeroize::Zeroizing<String>,
}

fn fixture() -> Result<Fixture> {
    let read = |path| -> Result<Value> {
        Ok(serde_json::from_slice(&std::fs::read(PathBuf::from(
            path,
        ))?)?)
    };
    let field = |row: &Value, key| -> Result<String> {
        Ok(row[key].as_str().context("fixture field")?.into())
    };
    let (gateway, central, username, password) =
        if let Some(marker) = std::env::var_os("BAYLEE_E2E_ONLINE_NATIVE_FIXTURE") {
            let row = read(marker)?;
            ensure!(row["mode"] == "synthetic-only" && row["username"] == "synthetic");
            (
                field(&row, "gateway")?,
                field(&row, "central")?,
                field(&row, "username")?,
                // Public synthetic fixture input from gateway's e2e_central.
                "synthetic legacy password".into(),
            )
        } else {
            let account = read(
                std::env::var_os("BAYLEE_E2E_ONLINE_ACCOUNT")
                    .context("synthetic stack account file")?,
            )?;
            (
                std::env::var("BAYLEE_E2E_ONLINE_GATEWAY")?,
                "http://127.0.0.1:28790".into(),
                field(&account, "username")?,
                field(&account, "password")?,
            )
        };
    for origin in [&gateway, &central] {
        ensure!(
            origin
                .strip_prefix("http://127.0.0.1:")
                .is_some_and(|port| port.parse::<u16>().is_ok()),
            "fixture must be on loopback"
        );
    }
    Ok(Fixture {
        gateway,
        central,
        username,
        password: zeroize::Zeroizing::new(password),
    })
}

//! Play an owned four-seat desktop match to an authoritative result.
use super::{
    Invitation, approve_companion, json,
    online::{Companion, invite, read_invite},
    open_offline_table,
};
use anyhow::Context as _;
use baylee_client_e2e::prelude::*;
use std::time::Duration;

async fn ready(client: &mut Client, companion: &Companion, seat: &str, land: &str) -> Result<()> {
    let (first, approval) = tokio::join!(biased; companion.call("seat_ready", json!({})), async {
        tokio::task::block_in_place(|| approve_companion(client, Duration::from_secs(30)))
    });
    approval?;
    let first = first?;
    ensure!(
        matches!(first["status"].as_str(), Some("ready" | "deck_required")),
        "{first}"
    );
    let imported = companion
        .call("seat_deck_import", json!({"document":format!("60 {land}")}))
        .await?;
    ensure!(imported["status"] == "imported", "{imported}");
    let selected = companion
        .call("seat_deck_select", json!({"deck_id":imported["deck_id"]}))
        .await?;
    ensure!(selected["status"] == "updated", "{selected}");
    let ready = companion.call("seat_ready", json!({})).await?;
    ensure!(
        ready["status"] == "ready" && ready["seat"] == seat,
        "{ready}"
    );
    Ok(())
}

async fn restart(
    client: &mut Client,
    previous: &[&Invitation; 3],
) -> Result<(Invitation, Companion)> {
    let unapproved = Companion::start(previous[0]).await?;
    let denied = unapproved.call("seat_ready", json!({})).await?;
    ensure!(denied["status"] == "already_paired", "{denied}");
    let read = unapproved.call("seat_next", json!({"wait_ms":0})).await?;
    ensure!(read["status"] == "not_approved", "{read}");
    unapproved.close().await?;

    client.wait_until("the interactive table", Screen::at_rest)?;
    client.click(press("ToggleGameMenu"))?;
    client.wait_until("the table settings action", |s| {
        s.control("Settings").is_some()
    })?;
    client.click(press("Settings"))?;
    client.click(press("Settings(Section(Gameplay))"))?;
    client.wait_until("live MCP revocation", |s| {
        s.control("Room(Mcp(Revoke(1)))").is_some()
    })?;
    client.click(press("Room(Mcp(Revoke(1)))"))?;
    client.wait_until("live MCP replacement", |s| {
        s.control("Room(Mcp(Pair(1)))").is_some()
    })?;
    client.click(press("Room(Mcp(Pair(1)))"))?;
    let invite = read_invite(client, previous)?;
    let companion = Companion::start(&invite).await?;
    let (ready, approval) = tokio::join!(biased; companion.call("seat_ready", json!({})), async {
        tokio::task::block_in_place(|| approve_companion(client, Duration::from_secs(30)))
    });
    approval?;
    let ready = ready?;
    ensure!(
        ready["status"] == "ready" && ready["seat"] == "P2",
        "{ready}"
    );
    client.click(press("Settings(CloseSettings)"))?;
    Ok((invite, companion))
}

async fn play(
    client: &mut Client,
    previous: &[&Invitation; 3],
    companions: [Companion; 3],
) -> Result<()> {
    let aliases = ["P2", "P3", "P4"];
    let lands = ["Forest", "Mountain", "Plains"];
    for (companion, (alias, land)) in companions.iter().zip(aliases.into_iter().zip(lands)) {
        ready(client, companion, alias, land).await?;
    }

    client.wait_until("all three ready badges in the waiting room", |screen| {
        screen.texts().filter(|text| *text == "Ready").count() == 3
            && screen.control("Room(StartRoom(0))").is_some()
    })?;
    client.settled()?;
    client.click(press("Room(StartRoom(0))"))?;
    client.wait_for(
        "the four-seat table opens",
        Duration::from_secs(40),
        Screen::in_duel,
    )?;
    let [first, second, third] = companions;
    let opening = json!({"wait_ms":25000,"full":true});
    let (a, b, c) = tokio::try_join!(
        first.call("seat_next", opening.clone()),
        second.call("seat_next", opening.clone()),
        third.call("seat_next", opening.clone()),
    )?;
    ensure!(
        [&a, &b, &c]
            .into_iter()
            .all(|offer| offer["status"] == "decision"),
        "the starting game did not deliver all three mulligans: {a} / {b} / {c}"
    );
    first.close().await?;
    let (_renewed_invite, first) = restart(client, previous).await?;
    let restored = first.call("seat_next", opening).await?;
    ensure!(restored["decision_id"] == a["decision_id"] && restored["text"] == a["text"]);
    let companions = [first, second, third];
    for (index, (companion, offer)) in companions.iter().zip([a, b, c]).enumerate() {
        let text = offer["text"].as_str().context("private opening hand")?;
        ensure!(
            offer["status"] == "decision" && offer["player"] == aliases[index],
            "{offer}"
        );
        ensure!(text.contains("Keep") && text.contains(lands[index]));
        ensure!(
            lands
                .iter()
                .enumerate()
                .all(|(other, land)| other == index || !text.contains(land))
        );

        let recovered = companion
            .call(
                "seat_next",
                json!({"wait_ms":0,"last_decision_id":u64::MAX}),
            )
            .await?;
        ensure!(recovered["decision_id"] == offer["decision_id"] && recovered["text"] == text);
        companion
            .submit(&offer, 1, json!({"pick":["keep"]}))
            .await?;
    }
    finish_game(client, &companions).await?;
    for companion in companions {
        companion.close().await?;
    }
    Ok(())
}

async fn finish_game(client: &Client, companions: &[Companion; 3]) -> Result<()> {
    let [first, second, third] = companions;
    let aliases = ["P2", "P3", "P4"];
    client.wait_until("the host's opening hand", |s| s.control("Keep").is_some())?;
    // Let each chair pass on a real priority offer before ending this
    // synthetic match via three voluntary concessions.
    let mut passed = [false; 3];
    let mut conceded = [false; 3];
    let mut requests = [2; 3];
    let deadline = tokio::time::Instant::now() + Duration::from_secs(90);
    while conceded.contains(&false) {
        ensure!(
            tokio::time::Instant::now() < deadline,
            "priority or concession did not progress: {passed:?} / {conceded:?}"
        );
        let screen = client.screen()?;
        if screen.control("Keep").is_some() {
            client.click(press("Keep"))?;
        } else if screen.control("Pass").is_some() {
            client.click(press("Pass"))?;
        }
        let next = json!({"wait_ms":500});
        let (a, b, c) = tokio::try_join!(
            first.call("seat_next", next.clone()),
            second.call("seat_next", next.clone()),
            third.call("seat_next", next),
        )?;
        let all_passed = !passed.contains(&false);
        for (index, (companion, offer)) in companions.iter().zip([a, b, c]).enumerate() {
            if offer["kind"] != "priority" || conceded[index] {
                continue;
            }
            ensure!(offer["player"] == aliases[index], "{offer}");
            let answer = if all_passed {
                json!({"concede":"End the scripted four-seat fixture."})
            } else {
                json!({"pick":["pass"]})
            };
            companion.submit(&offer, requests[index], answer).await?;
            requests[index] += 1;
            passed[index] = true;
            conceded[index] = all_passed;
        }
    }

    let terminal = json!({"wait_ms":15000,"full":true});
    let (a, b, c) = tokio::try_join!(
        first.call("seat_next", terminal.clone()),
        second.call("seat_next", terminal.clone()),
        third.call("seat_next", terminal),
    )?;
    let result =
        json!({"status":"terminal","result":{"winner":{"Player":0},"reason":"LastPlayerStanding"}});
    for receipt in [a, b, c] {
        ensure!(receipt == result, "{receipt}");
    }
    Ok(())
}

#[test]
#[ignore = "opens a client window and plays three independent MCP seats"]
fn offline_four_seats_play_to_a_terminal_result() {
    e2e::run_with(
        Launch::new()
            .lang("en")
            .setting("reduce_motion", true.into()),
        |client| {
            open_offline_table(client, 4)?;
            let first = invite(client, 1, &[])?;
            let second = invite(client, 2, &[&first])?;
            let third = invite(client, 3, &[&first, &second])?;
            tokio::runtime::Builder::new_multi_thread()
                .worker_threads(2)
                .enable_all()
                .build()?
                .block_on(async {
                    let companions = [
                        Companion::start(&first).await?,
                        Companion::start(&second).await?,
                        Companion::start(&third).await?,
                    ];
                    play(client, &[&first, &second, &third], companions).await
                })
        },
    );
}

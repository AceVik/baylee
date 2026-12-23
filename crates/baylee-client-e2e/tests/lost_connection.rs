//! A game on a gateway whose connection goes: cut, silent, and with the
//! client closed in the middle.
//!
//! These need a local guest stack, named by its port, and are skipped without
//! one (`docs/dev/e2e.md` §"Losing the connection"):
//!
//! ```bash
//! BAYLEE_E2E_STACK_PORT=28776 cargo dev e2e lost_connection
//! ```
use anyhow::{Context as _, ensure};
use baylee_client_e2e::{
    devctl::Devctl,
    prelude::*,
    wire::{Condition, Wire},
};
use serde_json::json;
use std::time::Duration;

const LOST: &str = "Connection lost";
/// The client asks after ten quiet seconds and gives up ten later; then it
/// tries again with a growing pause.
const NOTICED: Duration = Duration::from_secs(45);

/// The local stack's port, once it has said that it takes guests and asks for
/// no terms: never a gateway somebody plays on.
fn stack() -> Option<u16> {
    let Ok(port) = std::env::var("BAYLEE_E2E_STACK_PORT") else {
        eprintln!("skipped: BAYLEE_E2E_STACK_PORT names no local stack");
        return None;
    };
    let port = port.parse().expect("a port");
    let info = Devctl::new(port)
        .get("info", Duration::from_secs(5))
        .expect("the local stack answers");
    assert!(
        info["guests"] == true && info["auth_mode"] == "guests" && info["terms"].is_null(),
        "expected a private guest-only loopback stack without terms: {info}"
    );
    Some(port)
}

fn launch(wire: &Wire) -> Launch {
    let origin = wire.origin();
    Launch::new()
        .setting("gateways", json!([origin]))
        .env("BAYLEE_GATEWAY", &origin)
        .env("BAYLEE_DEV_WORLD_GATEWAY", &origin)
        .env("BAYLEE_CENTRAL_DEV_ENDPOINT", "http://127.0.0.1:9")
        .env("BAYLEE_GAME", "")
        .env("BAYLEE_SEAT_TOKEN", "")
        .env("BAYLEE_REPLAY", "")
}

/// From the front door to the opening hand of a game the gateway hosts.
fn sit_down_as_a_guest(client: &mut Client) -> Result<()> {
    // Never a row the client lists by itself: this one is the wire's.
    for step in [
        "Front(WithoutAccount)",
        "Front(StackGateway { save: false })",
        "Front(GuestFace)",
    ] {
        client.wait_until(step, |s| s.at_rest() && s.control(step).is_some())?;
        client.click(press(step))?;
    }
    client.wait_until("the guest form", |s| {
        s.at_rest() && s.control("Shared(Focus(GuestName))").is_some()
    })?;
    client.type_text("Arven")?;
    client.click(press("Front(Submit)"))?;
    client.wait_until("the gateway's lobby", |s| {
        s.flag("/account/gateway_authenticated")
            && !s.flag("/account/entrance_active")
            && !s.flag("/account/journey_active")
            && s.control("Play(PlayHouse)").is_some()
    })?;
    client.screenshot("lobby")?;
    client.sit_down_with_the_house()?;
    Ok(())
}

/// Breaks the wire for `length`, and has the table say so and come back.
fn lose_it(client: &mut Client, wire: &Wire, how: Condition, length: Duration) -> Result<()> {
    let before = client.screen()?;
    wire.set(how);
    client
        .wait_for("the table says it lost the connection", NOTICED, |s| {
            s.shows(LOST)
        })
        .context("after the wire broke")?;
    client.screenshot(&format!("lost-{how:?}"))?;
    std::thread::sleep(length);
    let still = client.screen()?;
    ensure!(
        still.in_duel(),
        "the table closed while the connection was lost"
    );
    wire.set(Condition::Whole);
    let after = client
        .wait_for("the connection again", NOTICED, |s| {
            s.in_duel() && !s.shows(LOST) && s.at_rest()
        })
        .context("after the wire was mended")?;
    client.screenshot(&format!("back-{how:?}"))?;
    ensure!(
        after.at("/view/turn").as_u64() >= before.at("/view/turn").as_u64(),
        "the table went back in time"
    );
    Ok(())
}

/// A whole game with four breaks of different kinds, each at a question.
#[test]
#[ignore = "opens a client window and needs a local stack: cargo dev e2e"]
fn a_game_goes_on_after_every_break() {
    let Some(port) = stack() else { return };
    let wire = Wire::to(port).unwrap();
    e2e::run_with(launch(&wire), |client| {
        sit_down_as_a_guest(client)?;
        let mut asked = 0;
        let played = client.play_to_the_end(Duration::from_secs(500), |client, _| {
            asked += 1;
            match asked {
                3 => lose_it(client, &wire, Condition::Cut, Duration::from_secs(1)),
                12 => lose_it(client, &wire, Condition::Quiet, Duration::from_secs(1)),
                24 => lose_it(client, &wire, Condition::Cut, Duration::from_secs(25)),
                36 => lose_it(client, &wire, Condition::Quiet, Duration::from_secs(20)),
                _ => Ok(()),
            }
        })?;
        eprintln!("{played:?}");
        ensure!(asked > 36, "the game ended before the last break");
        client.wait_until("the result", |s| s.control("End(Leave)").is_some())?;
        client.screenshot("result")?;
        Ok(())
    });
}

/// The client is closed in the middle of a game and opened again.
#[test]
#[ignore = "opens a client window and needs a local stack: cargo dev e2e"]
fn a_reopened_client_finds_its_game_again() {
    let Some(port) = stack() else { return };
    let wire = Wire::to(port).unwrap();
    let launch = launch(&wire);
    e2e::run_with(launch.clone(), |client| {
        sit_down_as_a_guest(client)?;
        client.press("K")?;
        let table = client.wait_until("the first turn", |s| {
            s.in_duel() && s.control("Keep").is_none() && !s.at("/interaction/pending").is_null()
        })?;
        let hand = table.cards_in("hand").count();
        client.restart(&launch)?;
        client.screenshot("reopened")?;
        let found = client.wait_for("the way back", Duration::from_secs(60), |s| {
            s.in_duel() || s.control("Play(Return)").is_some()
        })?;
        client.screenshot("way-back")?;
        if !found.in_duel() {
            client.click(press("Play(Return)"))?;
        }
        let again = client.wait_for("the same table", Duration::from_secs(60), |s| {
            s.in_duel() && s.at_rest() && s.cards_in("hand").next().is_some()
        })?;
        client.screenshot("table-again")?;
        ensure!(
            again.cards_in("hand").count() == hand,
            "{hand} cards before, {} after",
            again.cards_in("hand").count()
        );
        client.arm_concession()?;
        Ok(())
    });
}

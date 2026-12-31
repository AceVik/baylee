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
    prelude::*,
    stack,
    wire::{Condition, Wire},
};
use std::time::Duration;

const LOST: &str = "Connection lost";
/// The client asks after ten quiet seconds and gives up ten later; then it
/// tries again with a growing pause.
const NOTICED: Duration = Duration::from_secs(45);

fn launch(wire: &Wire) -> Launch {
    stack::launch(&wire.origin())
}

/// From the front door to the opening hand of a game the gateway hosts.
fn sit_down_as_a_guest(client: &mut Client) -> Result<()> {
    client.enter_as_a_guest("Arven")?;
    client.screenshot("lobby")?;
    client.play_the_house_as_a_guest()?;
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
    let Some(port) = stack::port() else { return };
    let wire = Wire::to(port).unwrap();
    e2e::run_with(launch(&wire), |client| {
        sit_down_as_a_guest(client)?;
        let mut asked = 0;
        // A debug game can take eight minutes on its own. Each break also
        // has two waits of up to 45 seconds, plus 47 seconds offline in all.
        // The player still checks each question and stops on a stalled view.
        let played = client.play_to_the_end(Duration::from_mins(15), |client, _| {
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
    let Some(port) = stack::port() else { return };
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
        client.enter_as_the_kept_guest()?;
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

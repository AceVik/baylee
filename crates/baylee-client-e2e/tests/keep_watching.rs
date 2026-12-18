//! The local seat concedes while two independent house players still compete.
//! Nothing in this test advances the game on behalf of either remaining seat.
use baylee_client_e2e::prelude::*;
use std::time::Duration;

const STAY: &str = "Keep watching";
const LEAVE: &str = "Leave the table";
const STOP: &str = "Stop watching";

fn three_players() -> Launch {
    Launch::new().env("BAYLEE_DEV_SEED", "4242").env(
        "BAYLEE_DEV_SEAT_BOARD",
        "Forest;Grizzly Bears;1:Plains;1:Wall of Swords;2:Island;2:Wall of Air",
    )
}

fn mats(screen: &Screen) -> Vec<u64> {
    let mut ids: Vec<_> = screen
        .at("/arrangement/mats")
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|mat| mat["seat"].as_u64())
        .collect();
    ids.sort_unstable();
    ids
}

fn mats_landed(screen: &Screen) -> bool {
    screen
        .at("/arrangement/mats")
        .as_array()
        .is_some_and(|mats| {
            !mats.is_empty()
                && mats.iter().all(|mat| {
                    (0..2).all(|axis| {
                        mat["at"][axis]
                            .as_f64()
                            .zip(mat["slot"][axis].as_f64())
                            .is_some_and(|(shown, target)| (shown - target).abs() < 0.01)
                    })
                })
        })
}

fn concede(client: &mut Client) -> Result<()> {
    client.play_local_table(3)?;
    let before = client.wait_until("three playing boards", |s| {
        mats(s) == [0, 1, 2] && mats_landed(s)
    })?;
    before.expect_not_shown(STAY)?;
    client.screenshot("three-players")?;
    client.arm_concession()?;
    let shot = std::env::var_os("BAYLEE_E2E_VIDEO")
        .is_some()
        .then(|| client.start_clip(3200))
        .transpose()?;
    client.click(text("Concede? Press again"))?;
    let choice = client.wait_until("the eliminated player's choice", |s| {
        s.shows(STAY) || s.at("/phase") == "Finished"
    })?;
    ensure!(
        choice.at("/phase") == "Playing" && choice.at("/view/seats/0/loss") == "Conceded",
        "the local seat should be out while the other two still play"
    );
    choice.expect_shows(STAY)?;
    choice.expect_shows(LEAVE)?;
    client.screenshot("eliminated")?;
    if let Some(id) = shot {
        client.finish_clip(&id, "regroup", || Ok(()))?;
    }
    Ok(())
}

fn expect_lobby(client: &Client) -> Result<()> {
    client.wait_until("back in the offline lobby", |s| {
        s.at_rest()
            && s.at("/phase") == "Closed"
            && s.flag("/account/offline")
            && s.control("Play(PlayHouse)").is_some()
            && !s.shows(STAY)
            && !s.shows(STOP)
    })?;
    Ok(())
}

#[test]
#[ignore = "opens a client window: cargo dev e2e keep_watching"]
fn keep_watching_after_a_three_player_concession() {
    e2e::run_with(three_players(), |client| {
        concede(client)?;
        client.click(text(STAY))?;
        let watching = client.wait_until("only the two surviving boards remain", |s| {
            !s.shows(STAY) && s.shows(STOP) && mats(s) == [1, 2] && mats_landed(s)
        })?;
        let Some(turn) = watching.at("/view/turn").as_u64() else {
            bail!("missing turn number")
        };
        let next = client.wait_for("a later live turn", Duration::from_secs(60), |s| {
            s.at("/view/turn").as_u64().is_some_and(|t| t > turn) && s.at("/phase") == "Playing"
        })?;
        next.expect_shows(STOP)?;
        next.expect_not_shown(STAY)?;
        ensure!(mats(&next) == [1, 2], "the eliminated board came back");
        ensure!(
            next.at("/view/seat") == 0
                && next.at("/view/awaiting") != 0
                && next.at("/view/hand").as_array().is_some_and(Vec::is_empty)
                && next.cards_in("hand").next().is_none(),
            "watching must never borrow a surviving player's hand or decisions"
        );
        client.screenshot("watching")?;
        client.click(text(STOP))?;
        expect_lobby(client)
    });
}

#[test]
#[ignore = "opens a client window: cargo dev e2e keep_watching"]
fn keep_watching_can_be_declined() {
    let launch = three_players().preference("reduce_motion", true.into());
    e2e::run_with(launch, |client| {
        concede(client)?;
        client.click(text(LEAVE))?;
        expect_lobby(client)
    });
}

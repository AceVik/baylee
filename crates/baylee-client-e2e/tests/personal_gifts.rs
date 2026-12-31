//! Two personal gifts as after a sign-in: the lobby opens them in turn, each
//! once, and a restarted client remembers which it has shown.
use baylee_client_e2e::prelude::*;
use serde_json::json;
use std::time::{Duration, Instant};

const GIFT: &str = "A personal gift";

fn stage(client: &Client) -> Result<()> {
    let reply = client.devctl().post("advent", &json!({"action":"gifts"}))?;
    ensure!(reply["ok"] == true, "{reply}");
    Ok(())
}

/// Nothing opens within two seconds.
fn stays_closed(client: &Client, when: &str) -> Result<()> {
    let start = Instant::now();
    let screen = client.wait_until("the end of the gift watch", |s| {
        s.shows(GIFT) || start.elapsed() >= Duration::from_secs(2)
    })?;
    ensure!(!screen.shows(GIFT), "a gift opened {when}");
    Ok(())
}

#[test]
#[ignore = "opens a window; run through cargo dev e2e"]
fn personal_gifts_open_in_turn_and_only_once() {
    let launch = Launch::new().viewport(Viewport::FULL_HD);
    e2e::run_with(launch.clone(), |client| {
        stage(client)?;
        stays_closed(client, "over the front door")?;
        client.enter_offline_lobby()?;
        for gift in ["Sunwatch", "Tidal Palace"] {
            client.wait_until(gift, |s| s.shows(gift) && s.shows(GIFT))?;
            client.settled()?;
            client.screenshot(gift)?;
            client.press("Escape")?;
            client.wait_until("the gift to close", |s| !s.shows(gift))?;
        }
        stays_closed(client, "a second time")?;

        client.restart(&launch)?;
        client.enter_offline_lobby()?;
        stage(client)?;
        stays_closed(client, "again after a restart")
    });
}

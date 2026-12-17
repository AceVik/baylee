//! Signed-in header, image fill and updater. All three are local fixtures.
//! No cache workers, release downloads, installers or gateway sessions.
use baylee_client_e2e::prelude::*;
use serde_json::json;

#[test]
#[ignore = "opens a passive client window: cargo dev e2e"]
fn gateway_activity_cache_limit_and_hover() {
    let launch = Launch::new()
        .lang("de")
        .env("BAYLEE_E2E_RANKED_FIXTURE", "1");
    e2e::run_with(launch, |client| {
        let reply = client.devctl().post(
            "shell",
            &json!({
                "ranked_lobby": true, "card_fill": "downloading"
            }),
        )?;
        ensure!(reply["ranked_lobby"] == true && reply["card_fill"] == "downloading");
        let gateway = "Header(Gateway)";
        let images = "Header(CardFill)";
        client.wait_until("signed-in lobby", |s| {
            s.control(gateway).is_some()
                && s.control(images).is_some()
                && s.at_rest()
                && !s.flag("/account/entrance_active")
                && !s.flag("/account/journey_active")
        })?;
        client.click(press(gateway))?;
        client.wait_until("gateway details", |s| {
            s.shows("127") && s.shows("Wartende Tische")
        })?;
        client.steady_control(gateway)?;
        client.screenshot("gateway")?;
        client.press("Escape")?;
        client.wait_until("gateway details closed", |s| !s.shows("Wartende Tische"))?;
        client.hover(press(images))?;
        client.wait_until("compact download status", |s| {
            s.shows("In der Warteschlange")
        })?;
        client.screenshot("bilder-hover")?;
        client.click(press(images))?;
        client.wait_until("pinned download panel", |s| s.shows("Aktueller Durchlauf"))?;
        client.screenshot("bilder-details")?;
        client
            .devctl()
            .post("shell", &json!({"card_fill":"budget"}))?;
        client.wait_until("explicit cache limit", |s| {
            s.shows("Limit auf") && s.shows("74")
        })?;
        client.screenshot("bilder-limit")?;
        client.press("Escape")?;
        client.devctl().post("shell", &json!({"card_fill":"off"}))?;
        Ok(())
    });
}

#[test]
#[ignore = "opens a passive client window: cargo dev e2e"]
fn updater_progress_retry_and_pause() {
    e2e::run_with(Launch::new().lang("de"), |client| {
        client.devctl().post(
            "shell",
            &json!({"update":{
                "stage":"found","version":"0.4.2-beta.1","size":150_000_000
            }}),
        )?;
        let progress = |received: u64| {
            client.devctl().post(
                "shell",
                &json!({"update":{
                    "stage":"downloading","received":received,"total":150_000_000u64,
                    "rate":3_200_000,"left":33,"streams":4,"sparkline":true
                }}),
            )
        };
        progress(45_000_000)?;
        client.wait_until("updater transfer", |s| s.control("Pause").is_some())?;
        let pause = client.steady_control("Pause")?.locate(&press("Pause"))?;
        progress(75_000_000)?;
        client.wait_until("next reading", |s| s.shows("75 von 150 MB"))?;
        let updated = client.steady_control("Pause")?;
        for label in ["Download", "Prüfen", "Entpacken", "Bereit"] {
            ensure!(
                updated.nodes().iter().any(|node| {
                    !node.hidden && node.text.as_deref() == Some(label) && node.lines == 1
                }),
                "update stage {label} is missing or wrapped"
            );
        }
        let after = updated.locate(&press("Pause"))?;
        ensure!(
            (after.y - pause.y).abs() <= 1.0 && (after.x - pause.x).abs() <= 1.0,
            "pause moved from {pause:?} to {after:?}"
        );
        client.screenshot("update")?;
        client.devctl().post(
            "shell",
            &json!({"update":{"stage":"retrying","wait_secs":8,"why":"HTTP 503"}}),
        )?;
        client.wait_until("retry", |s| s.shows("503"))?;
        client.screenshot("update-retry")?;
        client.devctl().post(
            "shell",
            &json!({"update":{"stage":"paused","version":"0.4.2-beta.1","received":75_000_000,"total":150_000_000}}),
        )?;
        client.wait_until("paused", |s| {
            s.control("Resume").is_some() && s.control("Cancel").is_some()
        })?;
        client.screenshot("update-pause")?;
        Ok(())
    });
}

//! Deck appearance, signed-in header, image fill and updater. Local fixtures.
//! No cache workers, release downloads, installers or gateway sessions.
use baylee_client_e2e::prelude::*;
use serde_json::json;

#[test]
#[ignore = "opens a passive client window: cargo dev e2e"]
fn deck_appearance_gallery() {
    e2e::run_with(Launch::new().lang("de"), |client| {
        let reply = client
            .devctl()
            .post("advent", &json!({"action":"appearance"}))?;
        ensure!(reply["ok"] == true, "{reply}");
        client.wait_until("deck gallery", |s| {
            s.shows("Smaragdhain") && s.shows("ausgerüstet")
        })?;
        let initial = client.settled()?;
        let anchor = initial.locate(&text("Kartenhülle"))?;
        let reset = initial.locate(&text("Standarddesign"))?;
        let tile = initial.locate(&text("Smaragdhain"))?;
        let check = |screen: &Screen| -> Result<()> {
            let tab = screen.locate(&text("Kartenhülle"))?;
            ensure!(
                (tab.x - anchor.x).abs() <= 1. && (tab.y - anchor.y).abs() <= 1.,
                "gallery shifted {anchor:?} -> {tab:?}"
            );
            let current = screen.locate(&text("Standarddesign"))?;
            ensure!(
                (current.x - reset.x).abs() <= 1. && (current.y - reset.y).abs() <= 1.,
                "footer shifted {reset:?} -> {current:?}"
            );
            Ok(())
        };
        client.hover(text("Smaragdhain"))?;
        let hovered = client.settled()?;
        check(&hovered)?;
        ensure!(
            hovered.locate(&text("Smaragdhain"))? == tile,
            "hover moved a gallery tile"
        );
        client.click(text("Smaragdhain"))?;
        client.wait_until("preview sleeve", |s| s.shows("Rückgängig"))?;
        let sleeve = client.settled()?;
        check(&sleeve)?;
        let apply = sleeve.locate(&text("Für dieses Deck ausrüsten"))?;
        ensure!(
            (apply.y - reset.y).abs() <= 1.,
            "default design must stay in the footer"
        );
        client.screenshot("huellen")?;
        client.click(text("Spielmatte"))?;
        client.wait_until("mat gallery", |s| {
            s.shows("Nachtwache") && s.shows("ausgerüstet")
        })?;
        check(&client.settled()?)?;
        client.click(text("Ahornpfad"))?;
        client.wait_until("preview playmat", |s| s.shows("Rückgängig"))?;
        client.click(text("A–Z"))?;
        check(&client.settled()?)?;
        client.screenshot("spielmatten")?;
        client.click(text("Deckbanner"))?;
        client.wait_until("banner gallery", |s| s.shows("1 / 2"))?;
        client.click(text("Ahornpfad"))?;
        client.wait_until("crop controls", |s| s.shows("Rückgängig"))?;
        let banner = client.settled()?;
        check(&banner)?;
        let zoom = banner.locate(&text("Zoom"))?;
        client.click(text("Zoom"))?;
        let zoomed = client.settled()?;
        check(&zoomed)?;
        ensure!(zoomed.locate(&text("Zoom"))? == zoom, "zoom button moved");
        client.click(text("Zoom"))?;
        client.settled()?;
        client.screenshot("banner")?;
        client.click(text("Kartenhülle"))?;
        client.wait_until("remembered sleeve", |s| {
            s.shows("Spezial") && s.shows("Rückgängig")
        })?;
        client.click(text("Standarddesign"))?;
        client.wait_until("default preview", |s| !s.shows("Spezial"))?;
        client.click(text("Rückgängig"))?;
        client.wait_until("equipped sleeve", |s| s.shows("ausgerüstet"))?;
        check(&client.settled()?)?;
        client.resize(Viewport::NARROW)?;
        let small = client.settled()?;
        for caption in ["Standarddesign", "Spielmatte", "Smaragdhain"] {
            ensure!(small.window().contains(&small.locate(&text(caption))?, 1.));
        }
        client.screenshot("kompakt")?;
        client.press("Escape")?;
        client.wait_until("close gallery", |s| !s.shows("Wintersonne"))?;
        Ok(())
    });
}

#[test]
#[ignore = "opens a passive client window: cargo dev e2e"]
fn deck_appearance_large_text_and_paging() {
    let launch = Launch::new()
        .lang("en")
        .viewport(Viewport::FULL_HD)
        .text_step(TextStep::Xl);
    e2e::run_with(launch, |client| {
        client
            .devctl()
            .post("advent", &json!({"action":"appearance"}))?;
        client.wait_until("large sleeve gallery", |s| s.shows("Emerald Grove"))?;
        client.settled()?;
        client.click(text("Deck banner"))?;
        client.wait_until("first banner page", |s| s.shows("1 / 2"))?;
        client.click(text("Crystal Peak"))?;
        client.wait_until("preview banner", |s| s.shows("Undo"))?;
        let first = client.settled()?;
        let pager = first.locate(&text("1 / 2"))?;
        let (x, y) = first
            .nodes()
            .iter()
            .filter(|node| !node.hidden && node.text.as_deref() == Some("\u{f061}"))
            .map(|node| node.rect.centre())
            .find(|&(x, y)| x > pager.right() && (y - pager.centre().1).abs() < 5.)
            .ok_or_else(|| anyhow::anyhow!("no next page arrow beside the counter"))?;
        client.click(at(x, y))?;
        client.wait_until("second banner page", |s| {
            s.shows("2 / 2") && s.shows("Sunwatch")
        })?;
        let second = client.settled()?;
        second.expect_shows("Crystal Peak")?;
        for caption in ["Deck banner", "Standard design", "Apply to this deck"] {
            let before = first.locate(&text(caption))?;
            ensure!(before == second.locate(&text(caption))?, "{caption} moved");
            ensure!(second.window().contains(&before, 1.));
        }
        client.screenshot("banner-xl")?;
        Ok(())
    });
}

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

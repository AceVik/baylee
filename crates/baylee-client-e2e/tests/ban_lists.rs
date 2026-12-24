//! The page of ban lists as a player uses it, on made-up answers of a
//! gateway (`docs/client.md` §"The ban lists' page"). Pictures at a desktop's
//! window, a small one and a phone's.
use baylee_client_e2e::prelude::*;

const OPEN: &str = "Shared(Bans(Open))";

/// The builder's deck check on a new deck, with the lists read.
fn to_the_check(client: &Client) -> Result<()> {
    client
        .devctl()
        .post("shell", &serde_json::json!({"ranked_lobby": true}))?;
    client.wait_until("local lobby", |s| {
        s.at_rest() && !s.flag("/account/entrance_active") && !s.flag("/account/journey_active")
    })?;
    client
        .devctl()
        .post("shell", &serde_json::json!({"ban_lists": true}))?;
    client.click(press("Header(Nav(1))"))?;
    // An empty shelf says "New deck" twice, in the list's heading and in the
    // list; the key is one.
    client.wait_until("the deck shelf", |s| s.control("Decks(NewDeck)").is_some())?;
    client.press("n")?;
    // The fixture's gateway is not there, and the builder takes no press until
    // its request for the card pool has failed.
    let second = std::time::Duration::from_secs(1);
    for _ in 0..30 {
        client.click(press("Build(OpenCheck)"))?;
        let open = client.wait_for("the way in", second, |s| s.control(OPEN).is_some());
        if open.is_ok() {
            return Ok(());
        }
    }
    anyhow::bail!("the deck check did not open")
}

#[test]
#[ignore = "opens a client window: cargo dev e2e ban_lists"]
fn ban_lists_are_read_and_searched_over_the_deck_builder() {
    let launch = Launch::new()
        .viewport(Viewport::FULL_HD)
        .lang("de")
        .env("BAYLEE_E2E_RANKED_FIXTURE", "1");
    e2e::run_with(launch, |client| {
        to_the_check(client)?;
        client.click(press(OPEN))?;
        let page = client.settled()?;
        page.expect_layout_ok()?;
        page.expect_shows("Skullclamp ist auf Probe erlaubt bis 15. Feb. 2027")?;
        page.expect_shows("GEBANNT · 33")?;
        client.screenshot("ban-lists")?;

        client.click(press("Shared(Bans(Format(1)))"))?;
        client
            .settled()?
            .expect_shows("Keine Änderung seit 24. Dez. 2026")?;
        client.click(press("Shared(Bans(Format(0)))"))?;
        client.type_text("mox")?;
        let found = client.settled()?;
        found.expect_shows("GEBANNT · 5")?;
        found.expect_not_shown("Black Lotus")?;
        client.screenshot("ban-lists-search")?;

        // Esc clears the search, then gives the deck check back.
        client.press("Escape")?;
        client.settled()?.expect_shows("GEBANNT · 33")?;
        client.press("Escape")?;
        client.wait_until("the deck check again", |s| s.control(OPEN).is_some())?;
        Ok(())
    });
}

#[test]
#[ignore = "opens a client window: cargo dev e2e ban_lists"]
fn ban_lists_fit_a_small_window() {
    let launch = Launch::new()
        .viewport(Viewport::NARROW)
        .env("BAYLEE_E2E_RANKED_FIXTURE", "1");
    e2e::run_with(launch, |client| {
        to_the_check(client)?;
        client.click(press(OPEN))?;
        for (viewport, name) in [
            (Viewport::NARROW, "ban-lists-narrow"),
            (Viewport::PHONE, "ban-lists-phone"),
        ] {
            client.resize(viewport)?;
            let page = client.settled()?;
            page.expect_layout_ok()?;
            assert!(page.control("Shared(Bans(Close))").is_some());
            client.screenshot(name)?;
        }
        Ok(())
    });
}

//! A duel against the house AI, offline: the opening hand, the keyboard,
//! the pointer, and the table at the desktop sizes.
use baylee_client_e2e::prelude::*;
use std::time::Duration;

/// The assistant's draft never reaches the dump, so its editing is checked by
/// its measures (`/state.draft`): how long it is and how much is selected.
fn draft(client: &Client, what: &str, chars: u64, selected: u64) -> Result<()> {
    let is = |s: &Screen, field: &str| s.at(&format!("/draft/{field}")).as_u64();
    let screen = client.wait_until(what, |s| {
        is(s, "chars") == Some(chars) && is(s, "selected") == Some(selected)
    })?;
    screen.expect_not_shown("What happened?")
}

fn edit_private_draft(client: &mut Client) -> Result<()> {
    client.press(Key::named("Digit1").ctrl())?;
    let filled = client.wait_until("a suggested question in the draft", |s| {
        s.at("/draft/chars").as_u64().is_some_and(|n| n > 1)
    })?;
    let whole = filled.at("/draft/chars").as_u64().unwrap_or_default();
    client.settled()?;
    client.screenshot("log-template")?;
    // The assistant remains private even when the draft spans three runs.
    client.press(Key::named("KeyA").ctrl())?;
    draft(client, "the whole draft selected", whole, whole)?;
    client.settled()?;
    client.screenshot("draft-selected")?;
    client.type_text("Ö")?;
    draft(client, "one letter in place of the selection", 1, 0)?;
    client.settled()?;
    client.screenshot("draft-replaced")?;
    client.press(Key::named("KeyZ").ctrl())?;
    draft(
        client,
        "the question back, selected as it was",
        whole,
        whole,
    )?;
    client.press(Key::named("KeyY").ctrl())?;
    draft(client, "the letter again", 1, 0)?;
    // Typing is undone a word at a time.
    client.type_text(" zwei drei")?;
    draft(client, "three words", 11, 0)?;
    client.press(Key::named("KeyZ").ctrl())?;
    draft(client, "the last word undone", 7, 0)?;
    for left in [2, 1] {
        client.press(Key::named("KeyZ").ctrl())?;
        draft(client, "another step undone", left, 0)?;
    }
    client.press(Key::named("KeyZ").ctrl())?;
    draft(client, "the question back once more", whole, whole)?;
    client.settled()?;
    client.screenshot("draft-restored")?;
    Ok(())
}

/// Exercise both log surfaces without spending quota or sending a real game.
#[test]
#[ignore = "opens a client window: cargo dev e2e"]
fn log_assistant_survives_the_transition_to_results() {
    let launch = Launch::new()
        .preference("reduce_motion", false.into())
        .env("BAYLEE_DEV_SEED", "4242")
        .env(
            "BAYLEE_DEV_SEAT_BOARD",
            "Forest;Forest;Grizzly Bears;Craw Wurm;1:Plains;1:Wall of Swords",
        );
    e2e::run_with(launch, |client| {
        client.play_the_house()?;
        client.press("K")?;
        client.wait_until("hand kept with both battlefields visible", |s| {
            s.control("Keep").is_none()
                && ["Grizzly Bears", "Wall of Swords"].iter().all(|name| {
                    s.cards_in("table")
                        .any(|c| c.name == *name && !c.rect.is_empty())
                })
        })?;
        client.press("L")?;
        client.wait_until("live log", |s| s.shows("AI assistant"))?;
        let screen = client.settled()?;
        let (x, y) = screen.locate(&text("\u{f0b2}"))?.centre();
        client.drag(at(x, y), at(x - 90.0, y + 20.0))?;
        let moved = client.settled()?;
        client.screenshot("table-log")?;
        ensure!(
            moved.locate(&text("\u{f0b2}"))?.centre().0 < x - 30.0,
            "log did not move"
        );
        let (left, top) = moved.locate(&text("\u{f424}"))?.centre();
        client.drag(at(left, top), at(left - 72.0, top))?;
        let grown = client.settled()?;
        ensure!(
            grown.locate(&text("\u{f424}"))?.centre().0 < left - 25.0,
            "log did not grow"
        );
        client.click(text("AI assistant"))?;
        client.settled()?;
        client.screenshot("log-question")?;
        client.press(Key::named("KeyP").ctrl())?;
        client.settled()?;
        client.screenshot("log-excerpt")?;
        client.press(Key::named("KeyP").ctrl())?;
        client.settled()?;
        edit_private_draft(client)?;
        client.press("Escape")?;
        client.settled()?.expect_shows("AI assistant")?;
        client.press("L")?;
        client.wait_until("log closed", |s| !s.shows("AI assistant"))?;
        client.settled()?;
        client.screenshot("before-concession")?;
        client.arm_concession()?;
        let record = std::env::var_os("BAYLEE_E2E_VIDEO").is_some();
        let shot = record.then(|| client.start_clip(3300)).transpose()?;
        client.click(text("Concede? Press again"))?;
        // Sample the burst before the sheet covers the battlefield. GPU
        // readback times vary, so only assert on the stable endpoints.
        std::thread::sleep(Duration::from_millis(490));
        client.screenshot("mana-charge")?;
        std::thread::sleep(Duration::from_millis(420));
        client.screenshot("mana-burst")?;
        std::thread::sleep(Duration::from_millis(130));
        client.screenshot("mana-afterglow")?;
        if let Some(id) = shot {
            client.finish_clip(&id, "elimination", || Ok(()))?;
        }
        client.hover(at(90., 110.))?;
        client.wait_until("results with log", |s| {
            s.at("/phase") == "Finished"
                && s.shows("AI assistant")
                && s.shows("Search log")
                && s.shows("Back to the lobby")
        })?;
        // The layout is stable before the animated reveal has finished.
        std::thread::sleep(Duration::from_millis(650));
        client.settled()?.expect_shows("You lost")?;
        client.screenshot("finished-log")?;
        client.click(text("AI assistant"))?;
        client.settled()?;
        client.screenshot("finished-question")?;
        client.press("Escape")?;
        client.settled()?.expect_shows("AI assistant")?;
        // Keep the lobby in the capture as well. A short readback window can
        // miss it when a debug build is compiling shaders on the first frame.
        let shot = record.then(|| client.start_clip(3300)).transpose()?;
        client.click(text("Back to the lobby"))?;
        std::thread::sleep(Duration::from_millis(145));
        client.screenshot("leaving-results")?;
        if let Some(id) = shot {
            client.finish_clip(&id, "homeward", || Ok(()))?;
        }
        client.wait_until("offline lobby with no results overlay", |s| {
            s.at_rest()
                // The most recent projection remains available for replays.
                && s.at("/phase") == "Closed"
                && s.flag("/account/offline")
                && s.control("Play(PlayHouse)").is_some()
                && !s.shows("Back to the lobby")
        })?;
        client
            .steady_control("Play(PlayHouse)")?
            .expect_not_shown("Search log")?;
        client.screenshot("lobby-after-duel")?;
        Ok(())
    });
}

#[test]
#[ignore = "opens a client window: cargo dev e2e"]
fn the_house_game_opens_at_the_opening_hand() {
    e2e::run(|client| {
        let table = client.play_the_house()?;
        ensure!(table.cards_in("hand").count() == 7, "a hand of seven");
        table.expect_shows("Keep this hand?")?;
        table.locate(&press("Keep"))?;
        table.locate(&press("Mulligan"))?;
        table.expect_layout_ok()
    });
}

#[test]
#[ignore = "opens a client window: cargo dev e2e"]
fn the_key_on_the_keep_button_keeps_the_hand() {
    e2e::run(|client| {
        client.play_the_house()?;
        client.press("K")?;
        let kept = client.wait_until("the hand kept", |s| s.control("Keep").is_none())?;
        kept.expect_not_shown("Keep this hand?")?;
        ensure!(kept.cards_in("hand").count() == 7, "the hand stays seven");
        Ok(())
    });
}

#[test]
#[ignore = "opens a client window: cargo dev e2e"]
fn clicking_mulligan_deals_a_new_hand() {
    e2e::run(|client| {
        let first = client.play_the_house()?;
        let before: Vec<u64> = first.cards_in("hand").map(|c| c.object).collect();
        client.click(press("Mulligan"))?;
        let again = client.wait_until("a new hand", |s| {
            let now: Vec<u64> = s.cards_in("hand").map(|c| c.object).collect();
            now.len() == 7 && now != before
        })?;
        again.expect_shows("Keep this hand?")
    });
}

#[test]
#[ignore = "opens a client window: cargo dev e2e"]
fn the_card_cursor_walks_the_hand() {
    e2e::run(|client| {
        let table = client.play_the_house()?;
        let hand: Vec<u64> = table.cards_in("hand").map(|c| c.object).collect();
        ensure!(table.hovered().is_none(), "nothing under the cursor yet");
        client.press("D")?;
        let first = client.wait_until("a card under the cursor", |s| s.hovered().is_some())?;
        let first = first.hovered().unwrap_or_default();
        ensure!(hand.contains(&first), "the cursor starts in the hand");
        client.press("D")?;
        let next = client.wait_until("the cursor moved", |s| {
            s.hovered().is_some_and(|card| card != first)
        })?;
        ensure!(
            next.hovered().is_some_and(|card| hand.contains(&card)),
            "the cursor stays in the hand"
        );
        Ok(())
    });
}

#[test]
#[ignore = "opens a client window: cargo dev e2e"]
fn hovering_a_card_puts_it_under_the_cursor() {
    e2e::run(|client| {
        let table = client.play_the_house()?;
        let card = table.cards_in("hand").nth(2).cloned();
        let Some(card) = card else {
            bail!("no third card")
        };
        client.hover(in_hand(card.name.as_str()))?;
        client.wait_until("the hovered card", |s| s.hovered() == Some(card.object))?;
        Ok(())
    });
}

#[test]
#[ignore = "opens a client window: cargo dev e2e"]
fn the_table_fits_every_desktop_viewport() {
    e2e::run(|client| {
        client.play_the_house()?;
        client.across(Viewport::DESKTOP, |client, viewport| {
            let table = client.settled()?;
            table.expect_layout_ok()?;
            for card in table.cards_in("hand") {
                ensure!(
                    table.window().contains(&card.rect, 1.0),
                    "{} lies outside the window at {viewport}: {}",
                    card.name,
                    card.rect
                );
            }
            table.locate(&press("Keep")).map(drop)
        })
    });
}

/// Several of the player's own triggers at once ask for their order, in the
/// real client: the sheet stands, says what each does, and Ctrl+Enter sends it.
#[test]
#[ignore = "opens a client window: cargo dev e2e"]
fn the_order_of_triggers_is_asked_and_enter_sends_the_suggestion() {
    let launch = Launch::new().env(
        "BAYLEE_DEV_SEAT_BOARD",
        "Phyrexian Arena; Copper Tablet; Verdant Force; Thallid",
    );
    e2e::run_with(launch, |client| {
        client.play_the_house()?;
        client.press("K")?;
        let sheet = client.wait_for(
            "the order of triggers",
            std::time::Duration::from_secs(30),
            |s| {
                s.at("/interaction/pending/Arrange/prompt") == "TriggerOrder"
                    && !s.flag("/recall/new")
                    && s.shows("Order your triggers")
                    && s.shows("Resolves first")
            },
        )?;
        sheet.expect_shows("Copper Tablet")?;
        sheet.expect_shows("Verdant Force")?;
        client.press("Enter")?;
        client
            .wait_until("the sheet gone", |s| {
                s.at("/interaction/pending/Arrange").is_null() && !s.shows("Order your triggers")
            })?
            .expect_not_shown("Order your triggers")
    });
}

/// A library is searched by name. With the stack's panel open beside it the
/// list is 503 wide in a window of 1280, and its rows showed a thumbnail and
/// a type line and no name at all.
#[test]
#[ignore = "opens a client window: cargo dev e2e"]
fn a_searched_library_names_its_cards_at_every_size() {
    const LANDS: [&str; 5] = ["Plains", "Island", "Swamp", "Mountain", "Forest"];
    let launch = Launch::new().viewport(Viewport::DESKTOP_FLOOR).env(
        "BAYLEE_DEV_SEAT_BOARD",
        "Land Tax;1:Plains;1:Plains;1:Plains",
    );
    e2e::run_with(launch, |client| {
        client.play_the_house()?;
        client.press("K")?;
        client.wait_until("Land Tax accepts an answer", |s| {
            !s.at("/interaction/pending/YesNo").is_null() && !s.flag("/recall/new")
        })?;
        client.press("Y")?;
        client.wait_until("the search", |s| {
            !s.at("/interaction/pending/ChooseCards").is_null()
        })?;
        for &size in Viewport::ALL {
            client.resize(size)?;
            let screen = client.settled()?;
            client.screenshot(size.name)?;
            // A row's name stands in the box that clips it.
            let seen = screen
                .nodes()
                .iter()
                .filter(|n| !n.hidden && n.text.as_deref().is_some_and(|t| LANDS.contains(&t)))
                .filter_map(|n| Some(screen.nodes()[n.parent?].rect.w.min(n.rect.w)))
                .fold(0.0_f32, f32::max);
            ensure!(seen > 20.0, "{}: {seen} px of a name", size.name);
        }
        Ok(())
    });
}

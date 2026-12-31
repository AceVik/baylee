//! Runs of equal triggers and what the client remembers
//! (`docs/client/triggers.md` §"Answering a run of equal triggers" and
//! §"What the client remembers"), at the real table: two Tuktuk Scrappers
//! ("you may destroy target artifact …") and a Hagra Diabolist ("you may
//! have target player lose life …") watch two Allies enter at once, so each
//! of the three asks twice. What the player presses is counted: every
//! trigger took two presses before (13 here), now the six take seven, and
//! two once an answer is remembered.

use std::time::Duration;

use anyhow::Context;
use baylee_client_e2e::prelude::*;
use serde_json::json;

const BOARD: &str = "Plains; Plains; Plains; Plains; Mountain; Mountain; Swamp; Swamp; \
     Tuktuk Scrapper; Tuktuk Scrapper; Hagra Diabolist; \
     1:Sol Ring; 1:Ornithopter; 1:Darksteel Ingot; 1:Mind Stone";

const HAND: &str = "Join the Ranks; Join the Ranks; Ondu Cleric; Kazandu Blademaster";

const LONG: Duration = Duration::from_secs(120);

const TUKTUK: &str = "Tuktuk Scrapper";
const HAGRA: &str = "Hagra Diabolist";

fn launch() -> Launch {
    Launch::new()
        .lang("en")
        .preference("reduce_motion", true.into())
        .env("BAYLEE_DEV_SEED", "4242")
        .env("BAYLEE_DEV_SEAT_BOARD", BOARD)
        .env("BAYLEE_DEV_SEAT_HAND", HAND)
}

/// Which question stands (`"ChooseTargets"`).
fn kind(s: &Screen) -> String {
    match s.at("/interaction/pending") {
        serde_json::Value::Object(map) => map.keys().next().cloned().unwrap_or_default(),
        other => other.as_str().unwrap_or_default().to_owned(),
    }
}

/// A question of this kind stands for the player, nothing is on its way, and
/// no remembered answer is about to be given.
fn asks(s: &Screen, wanted: &str) -> bool {
    kind(s) == wanted
        && s.at("/view/awaiting") == s.at("/view/seat")
        && s.at("/outbox").as_u64() == Some(0)
        && s.at("/recall/answering") != &json!(true)
}

/// A trigger of this card asks for its target.
fn asks_for(s: &Screen, card: &str) -> bool {
    asks(s, "ChooseTargets") && s.at("/view/targeting/source/name") == card
}

/// How many of the run wait, and how many are aimed.
fn run(s: &Screen) -> (u64, u64) {
    let read = |at| s.at(at).as_u64().unwrap_or(0);
    (read("/recall/waiting"), read("/recall/picked"))
}

fn life(s: &Screen, seat: usize) -> i64 {
    s.at(&format!("/view/seats/{seat}/life"))
        .as_i64()
        .unwrap_or(0)
}

/// The sheet's row for a target, counted from nought.
fn row(s: &Screen, index: usize) -> Result<Target> {
    let wanted = index.to_string();
    let button = s
        .at("/buttons")
        .as_array()
        .and_then(|all| {
            all.iter()
                .find(|b| b["kind"] == "choice" && b["label"] == wanted.as_str())
        })
        .context("the target's row")?;
    let side = |k: &str| button[k].as_f64().unwrap_or(0.0) as f32;
    Ok(at(side("at_x"), side("at_y")))
}

/// The topmost button that answers to `label`: the note's, over the stack's.
fn first(s: &Screen, label: &str) -> Result<Target> {
    let number = |b: &serde_json::Value, k: &str| b[k].as_f64().unwrap_or(0.0) as f32;
    s.at("/buttons")
        .as_array()
        .into_iter()
        .flatten()
        .filter(|b| b["label"] == label)
        .min_by(|a, b| number(a, "at_y").total_cmp(&number(b, "at_y")))
        .map(|b| at(number(b, "at_x"), number(b, "at_y")))
        .with_context(|| format!("a button {label}"))
}

/// The middle of a permanent.
fn permanent(s: &Screen, name: &str) -> Result<Target> {
    let card = s
        .cards_in("table")
        .find(|c| c.name == name)
        .with_context(|| format!("{name} on the table"))?;
    let (x, y) = card.rect.centre();
    Ok(at(x, y))
}

fn open_a_game(client: &Client) -> Result<()> {
    client.play_offline()?;
    client.click(press("Play(PlayHouse)"))?;
    client.wait_for("the opening hand", Duration::from_secs(60), |s| {
        s.in_duel() && s.at_rest() && s.cards_in("hand").next().is_some()
    })?;
    client.press("K")
}

/// Casts Join the Ranks, resolves it, and confirms the order of the six
/// triggers, which is the first press they cost.
fn two_allies_enter(client: &Client) -> Result<()> {
    let s = client.wait_for("a main phase of the player's", LONG, |s| {
        s.at_rest()
            && asks(s, "Priority")
            && s.at("/view/active") == s.at("/view/seat")
            && s.at("/view/step") == "Main"
            && s.at("/view/stack").as_array().is_some_and(Vec::is_empty)
    })?;
    let card = s
        .cards_in("hand")
        .find(|c| c.name == "Join the Ranks")
        .context("the spell")?;
    let (x, y) = card.rect.centre();
    client.click(at(x, y))?;
    client.wait_until("the spell armed", |s| !s.at("/armed").is_null())?;
    client.press("Space")?;
    client.wait_for("the spell on the stack", LONG, |s| {
        asks(s, "Priority")
            && s.at("/view/stack")
                .as_array()
                .is_some_and(|x| !x.is_empty())
    })?;
    client.press("Space")?;
    client.wait_for("the order of the triggers", LONG, |s| asks(s, "Arrange"))?;
    client.press("Enter")
}

/// Pictures of what stands, at a desktop's sizes. A phone's sheet is built
/// for its window and its thumb, so it has a test of its own.
fn photograph(client: &mut Client, name: &str) -> Result<()> {
    client.screenshot(name)?;
    client.across(
        &[Viewport::FULL_HD, Viewport::DESKTOP_FLOOR],
        |client, viewport| {
            client.screenshot(&format!("{name}-{}", viewport.name))?;
            Ok(())
        },
    )
}

fn hold(client: &Client, down: bool) -> Result<()> {
    let body = if down {
        json!({"name": "ShiftLeft", "hold": true})
    } else {
        json!({"name": "ShiftLeft", "release": true})
    };
    client.devctl().post("key", &body)?;
    Ok(())
}

#[test]
#[ignore = "opens a client window: cargo dev e2e trigger_run"]
fn trigger_run_is_aimed_together_and_remembered() {
    e2e::run_with(launch(), |client| {
        open_a_game(client)?;
        two_allies_enter(client)?;
        let mut presses = 1;

        // Four artifacts, four triggers: a click each, and one to send them.
        let s = client.wait_for("the first Scrapper", LONG, |s| asks_for(s, TUKTUK))?;
        ensure!(run(&s) == (4, 0), "four wait together: {:?}", run(&s));
        photograph(client, "scrapper-asked")?;
        for (n, name) in ["Sol Ring", "Mind Stone", "Ornithopter"].iter().enumerate() {
            let s = client.settled()?;
            client.click(permanent(&s, name)?)?;
            presses += 1;
            client.wait_until("one more aimed", |s| run(s) == (4, n as u64 + 1))?;
        }
        photograph(client, "scrapper-three-aimed")?;
        // Nothing has been sent, so the last one can be taken back.
        client.press("Escape")?;
        client.wait_until("one taken back", |s| run(s) == (4, 2))?;
        let s = client.settled()?;
        client.click(permanent(&s, "Ornithopter")?)?;
        client.wait_until("aimed again", |s| run(s) == (4, 3))?;
        // The fourth would only find what is indestructible.
        client.press("N")?;
        presses += 1;

        // Two bits of the memory's switch: this turn, this game.
        let s = client.wait_for("the first Diabolist", LONG, |s| asks_for(s, HAGRA))?;
        ensure!(run(&s) == (2, 0), "two wait together: {:?}", run(&s));
        client.press(Key::named("R").shift())?;
        client.press(Key::named("R").shift())?;
        let s = client.settled()?;
        client.click(row(&s, 1)?)?;
        client.wait_until("one aimed", |s| run(s) == (2, 1))?;
        photograph(client, "diabolist-all-at-one")?;
        client.press("Space")?;
        presses += 2;
        client.wait_for("the six on the stack", LONG, |s| {
            asks(s, "Priority") && s.at("/view/stack").as_array().is_some_and(|x| x.len() >= 5)
        })?;
        eprintln!("the first time: {presses} presses");
        ensure!(presses <= 7, "{presses} presses");
        client.screenshot("learned")?;

        // They resolve: the life the preview promised is gone.
        let before = life(&client.screen()?, 1);
        for _ in 0..12 {
            let s = client.wait_for("priority", LONG, |s| asks(s, "Priority"))?;
            let stack = s.at("/view/stack").as_array().map_or(0, Vec::len);
            if stack == 0 {
                break;
            }
            client.press("Space")?;
            client.wait_for("the top resolving", LONG, |s| {
                s.at("/view/stack").as_array().map_or(0, Vec::len) != stack
            })?;
        }
        // Three artifacts and two losses, at five Allies.
        let after = life(&client.screen()?, 1);
        ensure!(after == before - 25, "{before} → {after}");
        client.screenshot("resolved")?;

        // The second time the Diabolist answers itself. A key held down
        // keeps the answer waiting where it can be read.
        two_allies_enter(client)?;
        // A key that soon after the question would be a double press.
        client.wait_for("the Scrappers again", LONG, |s| {
            asks_for(s, TUKTUK) && s.at("/recall/new") == &json!(false)
        })?;
        client.press("N")?;
        hold(client, true)?;
        client.wait_for("a remembered answer", LONG, |s| {
            s.at("/recall/answering") == &json!(true)
        })?;
        let s = client.settled()?;
        ensure!(
            s.at("/recall/answering") == &json!(true),
            "a held key keeps it waiting"
        );
        photograph(client, "answering")?;
        hold(client, false)?;
        let s = client.wait_for("the memory's two answers", LONG, |s| {
            asks(s, "Priority") && s.at("/recall/note/answered").as_u64() == Some(2)
        })?;
        client.keep("answered", &s);
        client.screenshot("answered")?;
        // The note is the way to everything that is remembered.
        client.click(first(&client.settled()?, "Remembered")?)?;
        photograph(client, "list")?;
        client.click(text("Back"))?;
        client.screenshot("menu")?;
        client.click(text("Settings"))?;
        client.click(press("Settings(Section(Gameplay))"))?;
        client.screenshot("settings")?;
        Ok(())
    });
}

/// The same run under a thumb, on a landscape phone.
#[test]
#[ignore = "opens a client window: cargo dev e2e trigger_run"]
fn trigger_run_fits_a_phone() {
    e2e::run_with(launch().viewport(Viewport::PHONE), |client| {
        client.devctl().post("shell", &json!({"input": "touch"}))?;
        open_a_game(client)?;
        two_allies_enter(client)?;
        client.wait_for("the first Scrapper", LONG, |s| asks_for(s, TUKTUK))?;
        client.settled()?;
        client.screenshot("scrapper-asked")?;
        for (n, name) in ["Sol Ring", "Mind Stone"].iter().enumerate() {
            client.tap(text(*name))?;
            client.wait_until("one more aimed", |s| run(s) == (4, n as u64 + 1))?;
        }
        client.settled()?;
        client.screenshot("scrapper-two-aimed")?;
        client.tap(text("Not for the other 2"))?;
        client.wait_for("the first Diabolist", LONG, |s| asks_for(s, HAGRA))?;
        client.settled()?;
        client.screenshot("diabolist-asked")?;
        Ok(())
    });
}

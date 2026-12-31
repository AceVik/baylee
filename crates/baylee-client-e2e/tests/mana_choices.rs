//! Two things a payment must not do at the real table: spend life the player
//! did not choose (`docs/client/payment.md` §"Colour or 2 life"), and ask twice about
//! one ability that several permanents granted (`docs/client/abilities.md`
//! §"Mana at the top of the sheet").

use std::time::Duration;

use anyhow::Context;
use baylee_client_e2e::prelude::*;

/// Every size the pay row and the sheets are looked at.
const SIZES: [Viewport; 3] = [Viewport::PHONE, Viewport::DESKTOP_FLOOR, Viewport::FULL_HD];

/// A table with `board` and `hand` dealt, in German.
fn launch(board: &str, hand: &str) -> Launch {
    Launch::new()
        .lang("de")
        .viewport(Viewport::FULL_HD)
        .env("BAYLEE_DEV_SEED", "4242")
        .preference("reduce_motion", true.into())
        .env("BAYLEE_DEV_SEAT_BOARD", board)
        .env("BAYLEE_DEV_SEAT_HAND", hand)
}

/// Into the player's own first main phase.
fn to_my_main_phase(client: &Client) -> Result<Screen> {
    client.play_the_house()?;
    client.press("K")?;
    for _ in 0..40 {
        let screen = client.wait_for("a stop of this seat's", Duration::from_secs(180), |s| {
            s.at_rest()
                && !s.at("/interaction/pending/Priority").is_null()
                && s.at("/view/awaiting") == s.at("/view/seat")
        })?;
        if screen.at("/view/active") == screen.at("/view/seat") && screen.at("/view/step") == "Main"
        {
            return Ok(screen);
        }
        let seq = screen.at("/view/seq").as_u64();
        client.press("Space")?;
        client.wait_for("the game moving on", Duration::from_secs(60), |s| {
            s.at("/view/seq").as_u64() != seq
        })?;
    }
    bail!("the player's own main phase never came")
}

/// Photographs what stands on the screen at every size, with the pointer off
/// every card. It leaves the card before the window changes: a card that
/// slides away under a resting pointer is no pointer leaving it.
fn photograph(client: &mut Client, name: &str) -> Result<()> {
    point_at_nothing(client)?;
    for size in SIZES {
        client.resize(size)?;
        point_at_nothing(client)?;
        client.screenshot(name)?;
    }
    Ok(())
}

/// Moves the pointer above the table's far edge, where no card can lie.
#[allow(clippy::cast_precision_loss)] // window pixels
fn point_at_nothing(client: &Client) -> Result<()> {
    let size = client.viewport();
    client.hover(at(size.width as f32 * 0.5, size.height as f32 * 0.02))?;
    // An open ability sheet keeps its card's preview up.
    client.wait_until("nothing hovered", |s| {
        s.at_rest() && (s.hovered().is_none() || buttons(s, "ability") > 0)
    })?;
    Ok(())
}

/// How many buttons of `kind` stand on the screen.
fn buttons(screen: &Screen, kind: &str) -> usize {
    screen
        .at("/buttons")
        .as_array()
        .map_or(0, |all| all.iter().filter(|b| b["kind"] == kind).count())
}

/// The pay row's switch of the `symbol`-th Phyrexian symbol.
fn switch(client: &Client, symbol: u8) -> Result<Target> {
    let label = format!("PayLife({symbol})");
    let screen = client.wait_until("the symbol's switch", |s| find(s, &label).is_some())?;
    let (x, y) = find(&screen, &label).expect("just seen");
    Ok(at(x, y))
}

/// Each switch turns under the mouse just inside its upper and its lower
/// edge, 24 px apart at least at 1280x720, and under a finger on a phone,
/// 40 px each way. Both symbols are on life before and after.
fn both_symbols_are_easy_to_hit(client: &mut Client) -> Result<()> {
    let by_life = |client: &Client, wanted: u64| {
        client.wait_until("the switch turned", |s| {
            s.at("/pay/life/by_life").as_u64() == Some(wanted)
        })
    };
    client.resize(Viewport::DESKTOP_FLOOR)?;
    for symbol in [0_u8, 1] {
        let at_mana = 0b11 & !(1 << symbol);
        let (w, h) = size_of(&client.settled()?, symbol)?;
        ensure!(w >= 24.0 && h >= 24.0, "symbol {symbol}: {w} x {h}");
        for (edge, wanted) in [(-1.0, at_mana), (1.0, 0b11)] {
            let (x, y) = find(&client.settled()?, &format!("PayLife({symbol})"))
                .context("the symbol's switch")?;
            client.click(at(x, y + edge * (h / 2.0 - 1.5)))?;
            by_life(client, wanted)?;
        }
    }

    client.resize(Viewport::PHONE)?;
    pin_input(client, "touch")?;
    for symbol in [0_u8, 1] {
        let (w, h) = size_of(&client.settled()?, symbol)?;
        ensure!(w >= 40.0 && h >= 40.0, "finger, symbol {symbol}: {w} x {h}");
        let at_mana = 0b11 & !(1 << symbol);
        for (dx, dy, wanted) in [
            (0., -19., at_mana),
            (0., 19., 0b11),
            (-21., 0., at_mana),
            (21., 0., 0b11),
        ] {
            let (x, y) = find(&client.settled()?, &format!("PayLife({symbol})"))
                .context("the symbol's switch")?;
            client.tap(at(x + dx, y + dy))?;
            by_life(client, wanted)?;
        }
        if symbol == 0 {
            client.tap(switch(client, 0)?)?;
            by_life(client, 0b10)?;
            client.screenshot("dismember-one-by-life-touch")?;
            client.tap(switch(client, 0)?)?;
            by_life(client, 0b11)?;
        }
    }
    pin_input(client, "pointer")?;
    client.resize(Viewport::FULL_HD)?;
    Ok(())
}

/// Lays the table out for a finger (`touch`) or for a mouse (`pointer`).
fn pin_input(client: &Client, class: &str) -> Result<()> {
    client
        .devctl()
        .post("shell", &serde_json::json!({ "input": class }))?;
    client.settled()?;
    Ok(())
}

/// How large the `symbol`-th switch stands, in window pixels.
fn size_of(screen: &Screen, symbol: u8) -> Result<(f32, f32)> {
    let label = format!("PayLife({symbol})");
    let button = screen
        .at("/buttons")
        .as_array()
        .and_then(|all| all.iter().find(|b| b["label"] == label))
        .context("the symbol's switch")?;
    #[allow(clippy::cast_possible_truncation)] // window pixels
    Ok((
        button["w"].as_f64().context("its width")? as f32,
        button["h"].as_f64().context("its height")? as f32,
    ))
}

/// The middle of the button labelled `label`.
fn find(screen: &Screen, label: &str) -> Option<(f32, f32)> {
    let button = screen
        .at("/buttons")
        .as_array()?
        .iter()
        .find(|b| b["label"] == label)?;
    #[allow(clippy::cast_possible_truncation)] // window pixels
    Some((
        button["at_x"].as_f64()? as f32,
        button["at_y"].as_f64()? as f32,
    ))
}

/// The symbols of the drafted payment nothing pays yet.
fn open(screen: &Screen) -> Option<u64> {
    screen.at("/pay/open").as_u64()
}

/// Dismember's symbols are switched one by one, on the row and by `Q`, and
/// the total beside them follows. Then Gut Shot (`{R/P}`), its one Mountain
/// struck: the engine would take 2 life for the asking, the symbol stands
/// open, the confirm key spends nothing however often it is pressed, and the
/// engine's own question is not asked again once the player chose.
#[test]
#[ignore = "opens a client window: cargo dev e2e mana_choices"]
fn mana_choices_life_is_paid_only_once_chosen() {
    e2e::run_with(
        launch(
            "Swamp; Swamp; Mountain; 1:Grizzly Bears",
            "Dismember; Gut Shot; Forest",
        ),
        |client| {
            to_my_main_phase(client)?;

            // Dismember's {1}{B/P}{B/P} over three lands: all of it mana.
            client.click(in_hand("Dismember"))?;
            let armed = client.wait_until("Dismember armed", |s| !s.at("/pay/life").is_null())?;
            ensure!(open(&armed) == Some(0), "the lands pay all three symbols");
            let before = armed.at("/pay/life/before").as_i64();
            ensure!(armed.at("/pay/life/after").as_i64() == before);
            photograph(client, "dismember-by-mana")?;

            // The second symbol's own switch, and the first by the key.
            client.click(switch(client, 1)?)?;
            client.wait_until("2 life", |s| {
                s.at("/pay/life/by_life").as_u64() == Some(0b10)
                    && s.at("/pay/life/after").as_i64() == before.map(|n| n - 2)
            })?;
            photograph(client, "dismember-one-by-life")?;
            client.press("KeyQ")?;
            client.wait_until("4 life", |s| {
                s.at("/pay/life/by_life").as_u64() == Some(0b11) && open(s) == Some(0)
            })?;
            photograph(client, "dismember-both-by-life")?;
            both_symbols_are_easy_to_hit(client)?;
            client.press("Escape")?;
            client.wait_until("the draft as it was", |s| {
                s.at("/pay/life/by_life").as_u64() == Some(0)
            })?;
            client.press("Escape")?;
            client.wait_until("disarmed", |s| s.at("/armed").is_null())?;

            // Gut Shot, its Mountain struck: the red has no source left.
            client.click(in_hand("Gut Shot"))?;
            client.wait_until("Gut Shot armed", |s| open(s) == Some(0))?;
            client.click(card("Mountain"))?;
            client.wait_until("the red open", |s| open(s) == Some(1))?;
            photograph(client, "gut-shot-open")?;
            for _ in 0..2 {
                client.press("Space")?;
                let still = client.settled()?;
                ensure!(open(&still) == Some(1) && !still.at("/armed").is_null());
                ensure!(still.at("/pay/life/before").as_i64() == before);
            }
            client.keep("gut-shot-refused", &client.settled()?);
            photograph(client, "gut-shot-refused")?;
            pin_input(client, "touch")?;
            photograph(client, "gut-shot-refused-touch")?;
            pin_input(client, "pointer")?;
            client.press("KeyQ")?;
            client.wait_until("the red by life", |s| open(s) == Some(0))?;
            client.press("Space")?;
            let target = client.wait_until("the shot's own target", |s| {
                s.at("/armed").is_null()
                    && s.at("/interaction/pending")
                        .to_string()
                        .contains("ChooseTargets")
            })?;
            client.keep("gut-shot-target", &target);
            Ok(())
        },
    );
}

/// Two Great Divide Guides give a Forest "{T}: Add one mana of any color"
/// twice: a click asks for the colour and nothing else, and the card's
/// preview names the ability once.
#[test]
#[ignore = "opens a client window: cargo dev e2e mana_choices"]
fn mana_choices_equal_grants_are_one_question() {
    e2e::run_with(
        launch(
            "Forest; City of Brass; Great Divide Guide; Great Divide Guide; Great Divide Guide; Chromatic Lantern; Crypt Sliver; Crypt Sliver; Muscle Sliver",
            "Grizzly Bears; Terror",
        ),
        |client| {
            to_my_main_phase(client)?;
            client.click(card("Forest"))?;
            let bubble =
                client.wait_until("the Forest's colours", |s| buttons(s, "ability") > 0)?;
            client.keep("forest", &bubble);
            let rows = buttons(&bubble, "ability");
            ensure!(rows == 5, "five colours and nothing else: {rows}");
            photograph(client, "forest-colours")?;
            client.press("Escape")?;
            client.wait_until("shut", |s| s.at("/ability_menu").is_null())?;

            for name in ["City of Brass", "Great Divide Guide", "Muscle Sliver"] {
                client.click(card(name))?;
                let sheet = client.settled()?;
                client.keep(&format!("{name}-sheet"), &sheet);
                photograph(client, &format!("{name}-sheet"))?;
                client.press("Escape")?;
                client.settled()?;
                client.hover(card(name))?;
                client.wait_until("the card hovered", |s| s.hovered().is_some())?;
                std::thread::sleep(Duration::from_millis(1500));
                client.screenshot(&format!("{name}-preview"))?;
            }
            Ok(())
        },
    );
}

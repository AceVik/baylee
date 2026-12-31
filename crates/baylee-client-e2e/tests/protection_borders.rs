//! The border a protected permanent wears, on a real table and round its
//! hover preview (`docs/client/card.md` §"What a missing protection band
//! does not say"): protection by its colours, ward, and what a Sword gives
//! the creature that carries it.
//!
//! The house game's dealt board reaches the client as any view does, and
//! `/state` names the layers of the border that is drawn
//! (`cards[].border`, `preview_border`), so a band that is computed and not
//! drawn fails here too.
use std::time::Duration;

use baylee_client_e2e::prelude::*;
use serde_json::{Value, json};

const BOARD: &str = "Mirran Crusader; Tolarian Terror; Grizzly Bears; Sword of Fire and Ice; \
                     Island; Island; Island; Island; 1:Wall of Swords; 1:Plains";

/// The border drawn round the one card of this name on the table.
fn border<'a>(screen: &'a Screen, name: &str) -> &'a Value {
    let rows = screen.at("/cards").as_array();
    rows.into_iter()
        .flatten()
        .find(|card| card["zone"] == "table" && card["name"] == name)
        .map_or(&Value::Null, |card| &card["border"])
}

fn wears(border: &Value, layers: &[&str], colours: &str) -> bool {
    border["layers"] == json!(layers) && border["colours"] == colours
}

/// The house has handed the turn over and nothing is asked but what to play.
fn my_main_phase(s: &Screen) -> bool {
    s.at_rest()
        && s.at("/view/active") == s.at("/view/seat")
        && s.at("/view/awaiting") == s.at("/view/seat")
        && s.at("/view/step") == "Main"
}

fn to_my_main_phase(client: &Client) -> Result<Screen> {
    for _ in 0..40 {
        let asked = |s: &Screen| s.at_rest() && s.at("/view/awaiting") == s.at("/view/seat");
        let screen =
            client.wait_for("a question for the player", Duration::from_secs(90), asked)?;
        if my_main_phase(&screen) {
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

/// Holds the card up in the preview and reads the border it wears there.
fn preview(client: &mut Client, name: &str, layers: &[&str], colours: &str) -> Result<()> {
    client.hover(card(name))?;
    client.wait_until("the preview with the border", |s| {
        wears(s.at("/preview_border"), layers, colours)
    })?;
    client.settled()?;
    client.screenshot(&format!(
        "preview-{}",
        name.to_lowercase().replace(' ', "-")
    ))?;
    client.hover(at(1000.0, 130.0))?;
    client.wait_until("the preview gone", |s| {
        s.hovered().is_none() && s.at("/preview_border").is_null()
    })?;
    Ok(())
}

/// Every colour a protection can name, no colour at all, and two and three
/// of them at once; none of them flies, so the board comes to rest with the
/// borders moving.
const COLOURS: [(&str, &str); 10] = [
    ("Black Knight", "W"),
    ("Karoo Meerkat", "U"),
    ("Crusading Knight", "B"),
    ("Silver Knight", "R"),
    ("Blightbeetle", "G"),
    ("Tel-Jilad Chosen", "*"),
    ("Phyrexian Crusader", "WR"),
    ("Mirran Crusader", "BG"),
    ("Great Sable Stag", "UB"),
    ("Oversoul of Dusk", "UBR"),
];

/// Deals [`COLOURS`] on both sides of the table, and looks at every chain of
/// stones there and round its preview.
fn every_chain(reduce_motion: bool) {
    let board: Vec<String> = (COLOURS.iter().enumerate())
        .map(|(i, (name, _))| format!("{}{name}", if i < 5 { "" } else { "1:" }))
        .collect();
    let launch = Launch::new()
        .preference("reduce_motion", reduce_motion.into())
        .env("BAYLEE_DEV_SEED", "4242")
        .env("BAYLEE_DEV_SEAT_BOARD", &board.join("; "));
    e2e::run_with(launch, |client| {
        client.play_the_house()?;
        client.press("K")?;
        client.wait_until("every chain on the table", |s| {
            (COLOURS.iter()).all(|(name, colours)| wears(border(s, name), &["protection"], colours))
        })?;
        client.settled()?;
        client.screenshot("table")?;
        for (name, colours) in COLOURS {
            preview(client, name, &["protection"], colours)?;
        }
        Ok(())
    });
}

#[test]
#[ignore = "opens a client window: cargo dev e2e protection_borders"]
fn every_colour_of_protection_has_its_chain_in_motion() {
    every_chain(false);
}

#[test]
#[ignore = "opens a client window: cargo dev e2e protection_borders"]
fn every_colour_of_protection_has_its_chain_held_still() {
    every_chain(true);
}

#[test]
#[ignore = "opens a client window: cargo dev e2e protection_borders"]
fn protection_ward_and_a_swords_colours_are_drawn_on_the_table_and_in_the_preview() {
    let launch = Launch::new()
        .preference("reduce_motion", true.into())
        .env("BAYLEE_DEV_SEED", "4242")
        .env("BAYLEE_DEV_SEAT_BOARD", BOARD);
    e2e::run_with(launch, |client| {
        client.play_the_house()?;
        client.press("K")?;
        let table = client.wait_until("the printed borders", |s| {
            wears(border(s, "Mirran Crusader"), &["protection"], "BG")
                && wears(border(s, "Tolarian Terror"), &["ward"], "")
                && wears(border(s, "Wall of Swords"), &["defender"], "")
        })?;
        ensure!(
            border(&table, "Grizzly Bears").is_null(),
            "nothing protects the bears yet"
        );
        client.settled()?;
        client.screenshot("printed")?;
        preview(client, "Mirran Crusader", &["protection"], "BG")?;
        preview(client, "Tolarian Terror", &["ward"], "")?;

        // The Sword gives its colours to whoever carries it.
        to_my_main_phase(client)?;
        client.click(card("Sword of Fire and Ice"))?;
        client.wait_until("the equip cost's draft", |s| !s.at("/pay").is_null())?;
        client.press("Enter")?;
        client.wait_until("a creature to equip", |s| {
            s.at("/interaction/pending").to_string().contains("Target")
        })?;
        client.click(card("Tolarian Terror"))?;
        client.press("Space")?;
        client.wait_until("the equip ability on the stack", |s| {
            s.at("/view/stack")
                .as_array()
                .is_some_and(|stack| !stack.is_empty())
                && s.at("/view/awaiting") == s.at("/view/seat")
        })?;
        client.press("Space")?;
        let layers = ["protection", "ward"];
        client.wait_until("the equipped border", |s| {
            wears(border(s, "Tolarian Terror"), &layers, "UR")
        })?;
        client.hover(at(1000.0, 130.0))?;
        client.wait_until("nothing held up", |s| s.hovered().is_none())?;
        client.settled()?;
        client.screenshot("equipped")?;
        preview(client, "Tolarian Terror", &layers, "UR")
    });
}

//! A controller in hand: from the front door to a duel without a mouse or a
//! key, and what the prompts show for each kind. `docs/input.md`.
use baylee_client_e2e::prelude::*;
use std::collections::BTreeSet;
use std::time::Duration;

/// A maker's number on the bus and the family it stands for.
const KINDS: [(&str, Option<u16>, &str); 4] = [
    ("Xbox Wireless Controller", Some(0x045e), "letters"),
    ("Wireless Controller", Some(0x054c), "shapes"),
    ("Pro Controller", Some(0x057e), "letters-right"),
    ("USB Gamepad", None, "neutral"),
];

/// The layout of a telephone or a tablet, which is made for fingers.
fn laid_out_for_fingers(client: &Client) -> Result<()> {
    let touch = serde_json::json!({"input": "touch"});
    client.devctl().post("shell", &touch)?;
    Ok(())
}

/// Every kind in turn on one screen, one picture each.
fn each_kind(client: &mut Client, place: &str) -> Result<()> {
    for (name, vendor, family) in KINDS {
        client.pad_connect(name, vendor)?;
        // A button that asks for nothing still says who is in hand.
        client.pad_press("trigger-left")?;
        let screen = client.settled()?;
        ensure!(
            screen.at("/hands/pad") == family && screen.at("/hands/in_hand") == "pad",
            "{name}: {}",
            screen.at("/hands")
        );
        client.screenshot(&format!("{place}-{family}"))?;
    }
    Ok(())
}

/// From the front door over the settings, a deck and the sheet of a new table
/// to the first hand of a duel.
fn from_the_front_door_to_a_duel(launch: Launch, fingers: bool) {
    e2e::run_with(launch, |client| {
        if fingers {
            laid_out_for_fingers(client)?;
        }
        client.settled()?;
        client.pad_connect("Wireless Controller", Some(0x054c))?;
        ensure!(
            client.screen()?.at("/hands/in_hand") != "pad",
            "a controller that nobody has used is in hand"
        );
        client.pad_walk("offline", 0)?;
        each_kind(client, "front")?;
        client.pad_connect("Wireless Controller", Some(0x054c))?;
        client.pad_press("south")?;
        client.wait_until("the offline lobby", |s| s.flag("/account/offline"))?;
        client.settled()?;
        client.pad_press("down")?;
        client.settled()?;
        client.screenshot("lobby")?;

        client.pad_press("menu")?;
        client.wait_until("the settings", |s| {
            s.control("Settings(CloseSettings)").is_some()
        })?;
        client.settled()?;
        // The first step is to the open section, the next into its rows.
        for way in ["down", "right"] {
            client.pad_press(way)?;
            client.settled()?;
        }
        client.screenshot("settings")?;
        client.pad_press("east")?;
        client.wait_until("the lobby again", |s| {
            s.control("Settings(CloseSettings)").is_none()
        })?;

        // The upper buttons behind go round the places: here to the decks,
        // which at a desk are a bookmark of the book.
        client.pad_press("bumper-right")?;
        client.wait_until("the decks", |s| s.control("Decks(NewDeck)").is_some())?;
        client.settled()?;
        client.pad_press("down")?;
        client.settled()?;
        client.screenshot("decks")?;
        client.pad_press("north")?;
        client.wait_until("a new deck", |s| {
            s.controls()
                .iter()
                .any(|c| c.press.starts_with("Build(Inspect("))
        })?;
        client.settled()?;
        client.pad_walk("pool", 0)?;
        each_kind(client, "builder")?;
        client.pad_connect("Wireless Controller", Some(0x054c))?;
        client.pad_press("north")?;
        client.wait_until("the card's window", |s| {
            s.at_rest() && s.control("Build(PickerClose)").is_some()
        })?;
        client.settled()?;
        client.screenshot("card")?;
        client.pad_press("east")?;
        client.wait_until("the builder again", |s| {
            s.at_rest() && s.control("Build(PickerClose)").is_none()
        })?;
        client.settled()?;
        client.pad_press("east")?;
        client.wait_until("the decks again", |s| s.control("Decks(NewDeck)").is_some())?;
        // Out of the book, or from the page to the place before it.
        let book = client.settled()?.control("Play(PlayHouse)").is_none();
        client.pad_press(if book { "east" } else { "bumper-left" })?;
        client.settled()?;

        // At a desk Play is a step of the painted home, and the house has a
        // bell; on a phone its button is there from the start.
        for (stop, there) in [("play", "Play(House)"), ("house", "Play(PlayHouse)")] {
            let screen = client.settled()?;
            if screen.control("Play(PlayHouse)").is_none() {
                client.pad_walk(stop, 0)?;
                client.screenshot(stop)?;
                client.pad_press("south")?;
                client.wait_until(there, |s| s.at_rest() && s.control(there).is_some())?;
            }
        }
        client.pad_walk("play-house", 0)?;
        client.screenshot("play-house")?;
        client.pad_press("south")?;
        client.wait_for("the first hand", Duration::from_secs(60), |s| {
            s.in_duel() && s.at_rest() && s.control("Keep").is_some()
        })?;
        client.settled()?;
        client.screenshot("first-hand")?;
        Ok(())
    });
}

#[test]
#[ignore = "opens a client window: cargo dev e2e"]
fn a_controller_plays_at_a_desk() {
    from_the_front_door_to_a_duel(Launch::new(), false);
}

#[test]
#[ignore = "opens a client window: cargo dev e2e"]
fn a_controller_plays_on_a_phone() {
    from_the_front_door_to_a_duel(Launch::new().viewport(Viewport::PHONE).lang("de"), true);
}

#[test]
#[ignore = "opens a client window: cargo dev e2e"]
fn a_controller_plays_on_a_tablet() {
    let tablet = Viewport::new("tablet", 1180, 820);
    from_the_front_door_to_a_duel(Launch::new().viewport(tablet), true);
}

/// The sheet of a new table, whose lead action wears the button that sends.
fn a_new_table(launch: Launch, fingers: bool) {
    e2e::run_with(launch, |client| {
        if fingers {
            laid_out_for_fingers(client)?;
        }
        client.play_offline()?;
        client.click(press("Play(CreateTable)"))?;
        client.wait_until("the sheet", |s| s.control("Play(Open)").is_some())?;
        client.settled()?;
        client.pad_connect("USB Gamepad", None)?;
        // Three chairs are chosen, and the ring passes over two on its way.
        client.pad_walk("players", 1)?;
        client.pad_press("south")?;
        client.settled()?;
        client.pad_walk("players", 0)?;
        each_kind(client, "sheet")?;
        client.pad_press("north")?;
        client.wait_until("the room", |s| {
            s.at_rest() && s.control("Room(StartRoom(0))").is_some()
        })?;
        client.steady_control("Room(StartRoom(0))")?;
        client.screenshot("room")?;
        let screen = client.screen()?;
        let chairs: BTreeSet<_> = screen
            .controls()
            .iter()
            .filter(|control| control.press.starts_with("Room(Inspect("))
            .map(|control| control.press.clone())
            .collect();
        ensure!(chairs.len() == 3, "three were chosen: {chairs:?}");
        Ok(())
    });
}

#[test]
#[ignore = "opens a client window: cargo dev e2e"]
fn a_controller_opens_a_table_at_a_desk() {
    a_new_table(Launch::new(), false);
}

#[test]
#[ignore = "opens a client window: cargo dev e2e"]
fn a_controller_opens_a_table_on_a_phone() {
    a_new_table(Launch::new().viewport(Viewport::PHONE).lang("de"), true);
}

#[test]
#[ignore = "opens a client window: cargo dev e2e"]
fn a_controller_opens_a_table_on_a_long_phone() {
    let long = Viewport::new("long-phone", 915, 412);
    a_new_table(Launch::new().viewport(long).lang("de"), true);
}

#[test]
#[ignore = "opens a client window: cargo dev e2e"]
fn a_controller_opens_a_table_on_a_tablet() {
    let tablet = Viewport::new("tablet", 1180, 820);
    a_new_table(Launch::new().viewport(tablet), true);
}

/// Pulling the controller gives the prompts back to what was there before.
#[test]
#[ignore = "opens a client window: cargo dev e2e"]
fn a_controller_that_is_pulled_gives_the_hand_back() {
    e2e::run(|client| {
        client.settled()?;
        client.press("Tab")?;
        client.wait_until("the keyboard", |s| s.at("/hands/in_hand") == "keys")?;
        client.pad_connect("Xbox Wireless Controller", Some(0x045e))?;
        client.pad_press("trigger-left")?;
        client.wait_until("the controller", |s| s.at("/hands/in_hand") == "pad")?;
        client.pad_disconnect()?;
        client.wait_until("the keyboard again", |s| s.at("/hands/in_hand") == "keys")?;
        Ok(())
    });
}

/// Settings › Controls, reached and changed with a controller: after "Confirm
/// with: right button" the right button confirms and the lower one goes back.
fn the_controls_page(launch: Launch, fingers: bool) {
    e2e::run_with(launch, |client| {
        if fingers {
            laid_out_for_fingers(client)?;
        }
        client.settled()?;
        client.pad_connect("Xbox Wireless Controller", Some(0x045e))?;
        client.pad_press("menu")?;
        client.wait_until("the settings", |s| {
            s.control("Settings(CloseSettings)").is_some()
        })?;
        client.settled()?;
        client.pad_walk("nav", CONTROLS)?;
        client.pad_press("south")?;
        client.wait_until("the controls", |s| {
            s.control("Settings(PadConfirms(Right))").is_some()
        })?;
        client.settled()?;
        client.pad_walk("pad-pictures", 2)?;
        client.screenshot("controls")?;
        client.pad_press("south")?;
        client.settled()?;
        client.pad_walk("pad-confirms", 2)?;
        client.screenshot("controls-shapes")?;
        client.pad_press("south")?;
        client.settled()?;
        client.pad_walk("pad-pictures", 3)?;
        client.pad_press("east")?;
        client.settled()?;
        client.screenshot("controls-right")?;
        client.pad_press("south")?;
        client.wait_until("the front door again", |s| {
            s.control("Settings(CloseSettings)").is_none()
        })?;
        Ok(())
    });
}

/// The place of the section among the settings.
const CONTROLS: u64 = 4;

#[test]
#[ignore = "opens a client window: cargo dev e2e"]
fn a_controller_sets_its_buttons_at_a_desk() {
    the_controls_page(Launch::new(), false);
}

#[test]
#[ignore = "opens a client window: cargo dev e2e"]
fn a_controller_sets_its_buttons_on_a_phone() {
    the_controls_page(Launch::new().viewport(Viewport::PHONE).lang("de"), true);
}

#[test]
#[ignore = "opens a client window: cargo dev e2e"]
fn a_controller_sets_its_buttons_on_a_tablet() {
    the_controls_page(
        Launch::new().viewport(Viewport::new("tablet", 1180, 820)),
        true,
    );
}

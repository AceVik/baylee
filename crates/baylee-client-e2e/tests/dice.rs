//! Dice and coins on the real table (`docs/client/dice.md` §"Dice and coins on the
//! table"): the roll for who goes first, and what cards throw. No throw may lie on a
//! card, cover an answer or hold the game up.

use std::time::Duration;

use baylee_client_e2e::prelude::*;
use serde_json::{Value, json};

fn launch(viewport: Viewport) -> Launch {
    Launch::new()
        .lang("de")
        .viewport(viewport)
        .preference("reduce_motion", false.into())
        .preference("sky", "day".into())
        .preference("dice", json!({"throws": "on"}))
        .env("BAYLEE_DEV_SEED", "4242")
        .env("BAYLEE_DEV_GPU", "1")
}

fn casts(screen: &Screen) -> Vec<Value> {
    screen
        .at("/arrangement/dice/table")
        .as_array()
        .cloned()
        .unwrap_or_default()
}

fn lie(screen: &Screen) -> bool {
    let casts = casts(screen);
    !casts.is_empty() && casts.iter().all(|cast| cast["rolling"] == false)
}

fn place(cast: &Value) -> Result<Rect> {
    let [x, y, w, h]: [f32; 4] = serde_json::from_value(cast["rect"].clone())?;
    Ok(Rect::new(x, y, w, h))
}

/// Nothing a player reads or presses is under the dice.
fn clear_of_everything(screen: &Screen) -> Result<()> {
    for cast in casts(screen) {
        let dice = place(&cast)?;
        ensure!(
            screen.window().contains(&dice, 1.),
            "a throw off the window: {dice}"
        );
        for card in screen.cards_in("table") {
            ensure!(
                dice.overlap(&card.rect).is_empty(),
                "a throw at {dice} on {} at {}",
                card.name,
                card.rect
            );
        }
        for control in screen.controls() {
            // A sheet as large as the window is no control under the dice.
            ensure!(
                control.rect.h > 300. || dice.overlap(&control.rect).is_empty(),
                "a throw at {dice} on {} at {}",
                control.press,
                control.rect
            );
        }
        for plate in screen.at("/plates").as_array().into_iter().flatten() {
            // A plate beside the table is told lying: what it covers either
            // way round is its middle.
            let name = place(plate)?;
            let (x, y) = name.centre();
            let deep = name.w.min(name.h);
            let name = Rect::new(x - deep * 0.5, y - deep * 0.5, deep, deep);
            ensure!(
                plate["shown"] != true || dice.overlap(&name).is_empty(),
                "a throw at {dice} on the name plate at {name}"
            );
        }
        let radius = cast["radius"].as_f64().unwrap_or_default();
        ensure!(radius >= 9., "dice of {radius} pixels");
    }
    Ok(())
}

/// The roll for the first turn, thrown while the opening hand is being
/// looked at, and the hand kept while the dice lie there.
fn first_roll(client: &mut Client, seats: usize) -> Result<()> {
    let rolled = client.wait_for("everybody's die", Duration::from_secs(150), |s| {
        s.in_duel() && casts(s).len() == seats && s.control("Keep").is_some()
    })?;
    clear_of_everything(&rolled)?;
    client.screenshot("first-roll-in-the-air")?;
    // A tie is rolled again among those who tied.
    let decided = client.wait_for("who begins", Duration::from_secs(30), |s| {
        lie(s) && casts(s).iter().any(|cast| begins(&cast["note"]))
    })?;
    clear_of_everything(&decided)?;
    client.screenshot("first-roll")?;
    ensure!(
        decided.control("Keep").is_some(),
        "the roll took the question away"
    );
    let casts = casts(&decided);
    let number = |cast: &Value| cast["what"].as_str().and_then(|n| n.parse::<u8>().ok());
    let winner = casts
        .iter()
        .find(|cast| begins(&cast["note"]))
        .expect("just seen");
    ensure!(
        casts
            .iter()
            .filter(|cast| cast["number"] != winner["number"])
            .all(|cast| number(cast) < number(winner)),
        "whoever begins did not roll the most: {casts:?}"
    );
    let me = decided.at("/view/active") == decided.at("/view/seat");
    ensure!(
        me == (winner["note"] == "Du beginnst"),
        "the dice and the game disagree on who begins"
    );
    // Answered over the lying dice.
    client.press("K")?;
    client.wait_until("the hand kept", |s| s.control("Keep").is_none())?;
    client.wait_until("the dice gone", |s| self::casts(s).is_empty())?;
    Ok(())
}

fn begins(note: &Value) -> bool {
    note.as_str().is_some_and(|note| note.contains("beginn"))
}

fn to_my_main_phase(client: &Client) -> Result<()> {
    for _ in 0..60 {
        let screen = client.wait_for("a stop of this seat's", Duration::from_secs(180), |s| {
            s.at_rest() && s.at("/view/awaiting") == s.at("/view/seat")
        })?;
        if screen.at("/view/active") == screen.at("/view/seat") && screen.at("/view/step") == "Main"
        {
            return Ok(());
        }
        let seq = screen.at("/view/seq").as_u64();
        client.press("Space")?;
        client.wait_for("the game moving on", Duration::from_secs(60), |s| {
            s.at("/view/seq").as_u64() != seq
        })?;
    }
    bail!("the player's own main phase never came")
}

fn thrown(screen: &Screen) -> u64 {
    screen
        .at("/arrangement/dice/thrown")
        .as_u64()
        .unwrap_or_default()
}

/// Uses the ability of `name`, the first row of those that say `row`, pays for it and lets it
/// resolve, until dice are in the air.
fn use_ability(client: &Client, name: &str, row: Option<&str>) -> Result<Screen> {
    let before = thrown(&client.settled()?);
    client.click(card(name))?;
    if let Some(row) = row {
        client.wait_until("the ability's row", |s| s.shows(row))?;
        client.press("1")?;
    }
    for _ in 0..12 {
        // The throw comes a moment after its ability has resolved. A key
        // pressed in that moment would end the main phase.
        let screen = client.wait_until("the ability or its throw", |s| {
            thrown(s) > before || (s.at_rest() && under_way(s))
        })?;
        if thrown(&screen) > before {
            return Ok(screen);
        }
        client.press("Space")?;
        std::thread::sleep(Duration::from_millis(350));
    }
    client.wait_until("the throw", |s| thrown(s) > before)
}

/// An ability is waiting for its price or on the stack, and it is this
/// seat's turn to say so: an ability that asks for a card while it resolves
/// is on the stack too, and a key would tick one.
fn under_way(screen: &Screen) -> bool {
    !screen.at("/interaction/pending/Priority").is_null()
        && (!screen.at("/pay").is_null()
            || !screen.at("/armed").is_null()
            || screen
                .at("/view/stack")
                .as_array()
                .is_some_and(|stack| !stack.is_empty()))
}

/// What a frame cost the graphics card since the last call, in the test's
/// output: the same table with dice on it and without.
fn cost(client: &Client, of: &str) -> Result<()> {
    let perf = client.devctl().post("perf", &json!({"reset": true}))?;
    let passes = perf["gpu"].as_object().cloned().unwrap_or_default();
    let all: f64 = passes
        .values()
        .filter_map(|pass| pass["ms"]["mean"].as_f64())
        .sum();
    let opaque = &perf["gpu"]["main_opaque_pass_3d"]["ms"]["mean"];
    println!("{of}: {all:.3} ms, {opaque} of them for what is opaque");
    Ok(())
}

fn throws_of_cards(client: &mut Client, shots: bool) -> Result<()> {
    for (name, row, dice, shot) in [
        ("Frenetic Efreet", None, 1, "coin"),
        ("Arcane Investigator", None, 1, "d20"),
        (
            "Luck Bobblehead",
            Some("Roll X six-sided dice"),
            5,
            "five-d6",
        ),
    ] {
        cost(client, "before")?;
        let screen = use_ability(client, name, row)?;
        let cast = casts(&screen);
        ensure!(
            cast.len() == 1 && cast[0]["dice"] == dice,
            "{name} threw {cast:?}"
        );
        ensure!(cast[0]["who"] == "Du", "{name}: {cast:?}");
        clear_of_everything(&screen)?;
        cost(client, "the way there")?;
        let lying = client.wait_until("the dice lying", lie)?;
        println!("{shot}: {}", lying.at("/arrangement/dice/table"));
        clear_of_everything(&lying)?;
        if shots {
            client.screenshot(shot)?;
        }
        cost(client, shot)?;
        let after = client.wait_until("the dice gone", |s| casts(s).is_empty())?;
        // The d20 lets its player look for a card.
        if after.flag("/browser/for_choice") {
            client.press("Enter")?;
            client.send_zone_answer()?;
            // The rest go under the library, in the order they lie in.
            client.wait_until("the others to order", |s| {
                !s.at("/interaction/pending/Arrange").is_null() && s.shows("Unter die Bibliothek")
            })?;
            client.send_zone_answer()?;
            client.wait_until("the search over", |s| !s.flag("/browser/for_choice"))?;
        }
    }
    Ok(())
}

const BOARD: &str = "Frenetic Efreet; Arcane Investigator; Luck Bobblehead; Luck Bobblehead; Luck Bobblehead; Luck Bobblehead; Luck Bobblehead; Island; Island; Island; Island; Island; Island; Mountain; Mountain; 1:Grizzly Bears";

/// A table of `seats` against the house, and its roll for the first turn.
fn rolls_for_the_first_turn(viewport: Viewport, seats: usize) {
    e2e::run_with(launch(viewport), |client| {
        client.play_offline()?;
        if seats == 2 {
            client.click(press("Play(PlayHouse)"))?;
        } else {
            client.click(press("Play(CreateTable)"))?;
            client.click(press(format!("Play(Players({seats}))")))?;
            client.click(press("Play(Open)"))?;
            let last = format!("Room(Inspect({}))", seats - 1);
            client.wait_until("all requested chairs", |s| s.control(&last).is_some())?;
            client.click(press("Room(StartRoom(0))"))?;
        }
        first_roll(client, seats)
    });
}

#[test]
#[ignore = "opens a client window: cargo dev e2e dice"]
fn dice_two_players_roll_for_the_first_turn() {
    rolls_for_the_first_turn(Viewport::FULL_HD, 2);
}

#[test]
#[ignore = "opens a client window: cargo dev e2e dice"]
fn dice_two_players_roll_on_a_phone() {
    rolls_for_the_first_turn(Viewport::PHONE, 2);
}

#[test]
#[ignore = "opens a client window: cargo dev e2e dice"]
fn dice_four_players_roll_for_the_first_turn() {
    rolls_for_the_first_turn(Viewport::FULL_HD, 4);
}

#[test]
#[ignore = "opens a client window: cargo dev e2e dice"]
fn dice_eight_players_roll_for_the_first_turn() {
    rolls_for_the_first_turn(Viewport::FULL_HD, 8);
}

#[test]
#[ignore = "opens a client window: cargo dev e2e dice"]
fn dice_and_coins_of_cards_fall_on_the_table() {
    e2e::run_with(
        launch(Viewport::FULL_HD).env("BAYLEE_DEV_SEAT_BOARD", BOARD),
        |client| {
            client.play_offline()?;
            client.click(press("Play(PlayHouse)"))?;
            first_roll(client, 2)?;
            to_my_main_phase(client)?;
            throws_of_cards(client, true)
        },
    );
}

#[test]
#[ignore = "opens a client window: cargo dev e2e dice"]
fn dice_on_a_phone_leave_the_question_free() {
    e2e::run_with(
        launch(Viewport::PHONE).env("BAYLEE_DEV_SEAT_BOARD", BOARD),
        |client| {
            client.play_offline()?;
            client.click(press("Play(PlayHouse)"))?;
            first_roll(client, 2)?;
            to_my_main_phase(client)?;
            throws_of_cards(client, true)
        },
    );
}

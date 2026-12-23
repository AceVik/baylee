//! The Ring and a dungeon as a player meets them (`docs/client.md` §"The
//! Ring" and §"Dungeons"), on a real table against the house: the Ring
//! tempts four times, and a dungeon is walked from its first room to its
//! last on the map, with the mouse, the keys and a finger.
//!
//! What is drawn is read off `/state.journeys`: the circles and their boxes,
//! the map's rooms and their states, the marker.
use std::time::Duration;

use anyhow::Context;
use baylee_client_e2e::prelude::*;
use serde_json::Value;

/// The house has handed the turn over and nothing is asked but what to play.
fn my_main_phase(s: &Screen) -> bool {
    s.at_rest()
        && s.at("/view/active") == s.at("/view/seat")
        && s.at("/view/awaiting") == s.at("/view/seat")
        && s.at("/view/step")
            .as_str()
            .is_some_and(|step| step.contains("Main"))
        && s.at("/view/stack").as_array().is_none_or(Vec::is_empty)
        && !s.at("/interaction/pending/Priority").is_null()
}

/// The client asks this seat something, and has read both the view and the
/// question that came with it.
fn asked(s: &Screen) -> bool {
    s.at_rest()
        && s.at("/view/awaiting") == s.at("/view/seat")
        && !s.at("/interaction/pending").is_null()
        && s.at("/outbox") == 0
}

/// Answers whatever stands between here and the player's own main phase with
/// an empty stack: it passes, attacks with nobody and leaves a room's scry
/// as it lies.
fn to_my_main_phase(client: &Client) -> Result<Screen> {
    for _ in 0..80 {
        client.wait_for("a question for the player", Duration::from_secs(90), asked)?;
        // The view and its question are two messages: read them again once
        // both have had time to arrive.
        std::thread::sleep(Duration::from_millis(400));
        let screen = client.screen()?;
        if !asked(&screen) {
            continue;
        }
        if my_main_phase(&screen) {
            return Ok(screen);
        }
        let seq = screen.at("/view/seq").as_u64();
        if !screen.at("/interaction/pending/Priority").is_null() {
            client.press("Space")?;
        } else if screen.control("DeclareNothing").is_some() {
            client.click(press("DeclareNothing"))?;
        } else {
            client.click(press("Confirm"))?;
        }
        client.wait_for("the game moving on", Duration::from_secs(60), |s| {
            s.at("/view/seq").as_u64() != seq
        })?;
    }
    bail!("the player's own main phase never came")
}

/// The middle of a box `/state` reports as `[x, y, w, h]`.
fn middle(rect: &Value) -> Result<Target> {
    let side = |i: usize| rect[i].as_f64().context("a drawn box");
    #[allow(clippy::cast_possible_truncation)] // pixels
    Ok(at(
        (side(0)? + side(2)? / 2.0) as f32,
        (side(1)? + side(3)? / 2.0) as f32,
    ))
}

/// One card of that name in `zone` that is not turned: a hand and a pile
/// hold several, and any of them will do.
fn upright(client: &Client, zone: &str, name: &str) -> Result<Target> {
    let screen = client.settled()?;
    let card = screen
        .cards_in(zone)
        .find(|card| card.name.starts_with(name) && card.rect.h > card.rect.w)
        .with_context(|| format!("no upright {name} in the {zone}"))?;
    let (x, y) = card.rect.centre();
    Ok(at(x, y))
}

/// How the map draws `room`: `Here`, `Walked`, `Next`, `Ahead`, `Closed`,
/// `Offered`, `Chosen`.
fn state_of(s: &Screen, room: usize) -> &str {
    s.at(&format!("/journeys/map/rooms/{room}/state"))
        .as_str()
        .unwrap_or_default()
}

fn room(s: &Screen, room: usize) -> Result<Target> {
    middle(s.at(&format!("/journeys/map/rooms/{room}/rect")))
}

fn said(s: &Screen, seat: usize, words: &str) -> bool {
    let plates = s.at("/plates").as_array();
    plates.into_iter().flatten().any(|plate| {
        plate["seat"].as_u64() == Some(seat as u64)
            && plate["hint"]
                .as_str()
                .is_some_and(|hint| hint.contains(words))
    })
}

fn launch(board: &str, hand: &str) -> Launch {
    Launch::new()
        .lang("en")
        .env("BAYLEE_DEV_SEED", "4242")
        .env("BAYLEE_DEV_SEAT_BOARD", board)
        .env("BAYLEE_DEV_SEAT_HAND", hand)
}

#[test]
#[ignore = "opens a client window: cargo dev e2e the_ring_tempts"]
fn the_ring_tempts_four_times_and_the_table_says_so() {
    let hand = "Birthday Escape; Birthday Escape; Birthday Escape; Birthday Escape";
    let board = "Island; Island; Island; Island; Grizzly Bears; Hill Giant; 1:Plains";
    let small = launch(board, hand).viewport(Viewport::DESKTOP_FLOOR);
    e2e::run_with(small, |client| {
        client.play_the_house()?;
        client.press("K")?;
        let before = to_my_main_phase(client)?;
        ensure!(
            before
                .at("/journeys/ring/marks")
                .as_array()
                .is_some_and(Vec::is_empty),
            "no Ring before it tempts anybody"
        );
        for level in 1..=4 {
            client.click(upright(client, "hand", "Birthday Escape")?)?;
            client.wait_until("the spell's payment", |s| s.control("SendArmed").is_some())?;
            client.click(press("SendArmed"))?;
            client.wait_until("the spell on the stack", |s| {
                s.at("/view/stack")
                    .as_array()
                    .is_some_and(|stack| !stack.is_empty())
                    && s.at("/view/awaiting") == s.at("/view/seat")
            })?;
            // The last of the four is watched at a tenth of its speed: the
            // Ring tempts before it asks who bears it, and stands large over
            // its player's plate while the question is already there.
            if level == 4 {
                client.timescale(0.1)?;
            }
            client.press("Space")?;
            if level == 4 {
                client.wait_for("the Ring growing", Duration::from_secs(60), |s| {
                    s.at("/journeys/ring/growing").as_u64() > Some(0)
                })?;
                std::thread::sleep(Duration::from_millis(3500));
                client.screenshot("the-ring-tempts")?;
                client.timescale(1.0)?;
            }
            client.wait_until("the question for a Ring-bearer", |s| {
                s.shows("Choose your Ring-bearer")
            })?;
            client.click(upright(client, "table", "Grizzly Bears")?)?;
            client.press("Space")?;
            client.wait_for("the Ring's level", Duration::from_secs(30), |s| {
                said(s, 0, &format!("the Ring, level {level}"))
            })?;
            to_my_main_phase(client)?;
        }
        let screen = client.settled()?;
        let marks = screen.at("/journeys/ring/marks");
        ensure!(
            marks.as_array().is_some_and(
                |marks| marks.len() == 2 && marks.iter().all(|mark| mark["player"] == 0)
            ),
            "one circle on my plate and one on my chip: {marks}"
        );
        client.screenshot("ring-level-four")?;
        // The sheet behind the plate says all four abilities.
        client.hover(middle(&marks[0]["rect"])?)?;
        client.wait_until("the plate's sheet", |s| {
            s.shows("The Ring · level 4 of 4") && s.shows("Ring-bearer: Grizzly Bears")
        })?;
        client.screenshot("ring-sheet")?;
        client.hover(upright(client, "table", "Grizzly Bears")?)?;
        client.wait_until("the bearer's preview", |s| s.shows("Ring-bearer · level 4"))?;
        client.settled()?;
        client.screenshot("ring-bearer")?;
        Ok(())
    });
}

/// The row of the ability sheet that says to venture.
fn venture_row(s: &Screen) -> Option<Target> {
    s.at("/buttons").as_array()?.iter().find_map(|button| {
        let venture = button["kind"] == "ability" && button.to_string().contains("enture");
        #[allow(clippy::cast_possible_truncation)] // pixels
        let side = |name: &str| button[name].as_f64().map(|v| v as f32);
        venture.then_some(())?;
        Some(at(side("at_x")?, side("at_y")?))
    })
}

/// Presses `target` with the mouse, or with a finger.
fn hit(client: &Client, finger: bool, target: Target) -> Result<()> {
    if finger {
        client.tap(target)
    } else {
        client.click(target)
    }
}

/// Turns one Dungeon Map: its second ability, paid with the lands, until it
/// resolves.
fn turn_a_map(client: &Client, finger: bool) -> Result<()> {
    to_my_main_phase(client)?;
    hit(client, finger, upright(client, "table", "Dungeon Map")?)?;
    let menu = client.wait_until("the map's abilities", |s| {
        !s.at("/ability_menu").is_null() && venture_row(s).is_some()
    })?;
    hit(
        client,
        finger,
        venture_row(&menu).context("the venture's row")?,
    )?;
    client.wait_until("the venture's payment", |s| {
        s.control("SendArmed").is_some()
    })?;
    hit(client, finger, press("SendArmed"))?;
    client.wait_until("the venture on the stack", |s| {
        s.at("/view/stack")
            .as_array()
            .is_some_and(|stack| !stack.is_empty())
            && s.at("/view/awaiting") == s.at("/view/seat")
    })?;
    client.press("Space")?;
    Ok(())
}

/// Turns one Dungeon Map and waits for the question on its map.
fn venture(client: &Client, finger: bool) -> Result<Screen> {
    turn_a_map(client, finger)?;
    client.wait_until("the map", |s| !s.at("/journeys/map").is_null())?;
    client.settled()
}

/// Until a map has come down and stands.
const OPEN: Duration = Duration::from_millis(700);

/// Goes to the last room, which asks nothing and whose effect completes the
/// dungeon: a seal where its name stood, looked at a fifth as fast.
fn complete_the_mine(client: &mut Client, finger: bool) -> Result<()> {
    turn_a_map(client, finger)?;
    client.wait_until("the last room's effect", |s| {
        s.shows("4/4 Temple of Dumathoin")
            && s.at("/view/awaiting") == s.at("/view/seat")
            && s.at("/view/stack")
                .as_array()
                .is_some_and(|stack| !stack.is_empty())
    })?;
    client.timescale(0.2)?;
    client.press("Space")?;
    client.wait_for("the seal", Duration::from_secs(60), |s| {
        s.at("/journeys/seals/0") == 0
    })?;
    std::thread::sleep(Duration::from_secs(3));
    client.screenshot("completed")?;
    client.timescale(1.0)?;
    client.wait_until("the seal gone", |s| s.at("/journeys/seals/0").is_null())?;
    Ok(())
}

fn walk_the_lost_mine(launch: Launch, finger: bool) {
    e2e::run_with(launch, |client| {
        if finger {
            client
                .devctl()
                .post("shell", &serde_json::json!({"input": "touch"}))?;
            client.settled()?;
        }
        client.play_the_house()?;
        client.press("K")?;

        // Which dungeon: a chip each. The mouse, and then the button.
        let screen = venture(client, finger)?;
        ensure!(state_of(&screen, 0) == "Next", "nobody is in it yet");
        // A digit stands before each where there are keys.
        let answer = |digit: usize, said: &str| {
            text(if finger {
                said.to_owned()
            } else {
                format!("{digit} · {said}")
            })
        };
        hit(client, finger, answer(3, "Tomb of Annihilation · 5 rooms"))?;
        client.wait_until("the Tomb's own map", |s| {
            s.at("/journeys/map/rooms")
                .as_array()
                .is_some_and(|rooms| rooms.len() == 5)
        })?;
        std::thread::sleep(OPEN);
        client.screenshot("which-dungeon")?;
        hit(
            client,
            finger,
            answer(1, "Lost Mine of Phandelver · 7 rooms"),
        )?;
        client.wait_until("the Mine's map", |s| {
            s.shows("Enter Lost Mine of Phandelver")
        })?;
        hit(client, finger, press("Confirm"))?;
        client.wait_until("the dungeon in the command zone", |s| {
            s.at("/view/awaiting") == s.at("/view/seat") && s.at("/journeys/map").is_null()
        })?;

        // The first fork, with the keys alone.
        let screen = venture(client, finger)?;
        ensure!(
            [0, 1, 2].map(|at| state_of(&screen, at)) == ["Here", "Offered", "Offered"],
            "the fork: {}",
            screen.at("/journeys/map/rooms")
        );
        std::thread::sleep(OPEN);
        client.screenshot("the-fork")?;
        client.press("D")?;
        client.wait_until("the first room taken", |s| state_of(s, 1) == "Chosen")?;
        client.press("D")?;
        client.wait_until("the second instead", |s| state_of(s, 2) == "Chosen")?;
        client.press("A")?;
        client.wait_until("and back, closing the other way", |s| {
            state_of(s, 1) == "Chosen" && state_of(s, 5) == "Closed"
        })?;
        client.press("Enter")?;
        client.wait_until("the marker's room entered", |s| {
            s.at("/journeys/map").is_null()
        })?;

        // The second, with a finger: the first tap takes, the second enters.
        let screen = venture(client, finger)?;
        ensure!(state_of(&screen, 1) == "Here" && state_of(&screen, 4) == "Offered");
        if finger {
            let tall = screen.at("/journeys/map/rooms/4/rect/3").as_f64();
            ensure!(
                tall.is_some_and(|tall| tall >= 44.0),
                "a room is {tall:?} px tall"
            );
        }
        client.tap(room(&screen, 4)?)?;
        let taken =
            client.wait_until("the room under the finger", |s| state_of(s, 4) == "Chosen")?;
        client.tap(room(&taken, 4)?)?;
        client.wait_until("the second tap entering it", |s| {
            s.at("/journeys/map").is_null()
        })?;

        // The map to look at, from the dungeon's own card. On a phone the
        // players' chips stand over the command zone: there it is the room's
        // name beside them, as tall as a finger.
        to_my_main_phase(client)?;
        if finger {
            let screen = client.wait_until("the room's name on the table", |s| {
                s.at("/journeys/badges/0/player") == 0
            })?;
            let tall = screen.at("/journeys/badges/0/rect/3").as_f64();
            ensure!(
                tall.is_some_and(|tall| tall >= 44.0),
                "the room's name is {tall:?} px tall"
            );
            client.tap(middle(screen.at("/journeys/badges/0/rect"))?)?;
        } else {
            client.click(card("Lost Mine of Phandelver — Dark Pool"))?;
        }
        let look = client.wait_until("the map to look at", |s| state_of(s, 4) == "Here")?;
        ensure!(look.at("/journeys/map/marker/room") == 4);
        std::thread::sleep(OPEN);
        client.screenshot("a-look")?;
        client.press("Escape")?;
        client.wait_until("the map put away", |s| s.at("/journeys/map").is_null())?;
        complete_the_mine(client, finger)
    });
}

const MINE: &str = "Dungeon Map; Dungeon Map; Dungeon Map; Dungeon Map; Island; Island; Island; \
                    Island; Island; Island; Island; Island; Island; Island; Island; Island; \
                    1:Plains";

#[test]
#[ignore = "opens a client window: cargo dev e2e a_dungeon_is_walked"]
fn a_dungeon_is_walked_on_its_map() {
    walk_the_lost_mine(
        launch(MINE, "Island").viewport(Viewport::DESKTOP_FLOOR),
        false,
    );
}

#[test]
#[ignore = "opens a client window: cargo dev e2e a_dungeon_is_walked"]
fn a_dungeon_is_walked_on_a_phones_map() {
    walk_the_lost_mine(launch(MINE, "Island").viewport(Viewport::PHONE), true);
}

#[test]
#[ignore = "opens a client window: cargo dev e2e a_dungeon_is_walked"]
fn a_dungeon_is_walked_on_a_wide_map() {
    walk_the_lost_mine(launch(MINE, "Island").viewport(Viewport::FULL_HD), false);
}

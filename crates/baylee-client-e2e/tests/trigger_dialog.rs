//! The dialog in which a player sorts their own triggers
//! (`docs/client.md` §"The order of a player's own triggers"), photographed
//! in every state it can be in, for whoever judges its look.
//!
//! What a board asks is set up by cards that all watch the same thing: a
//! creature that enters, or a land.
use std::time::Duration;

use anyhow::Context;
use baylee_client_e2e::prelude::*;

/// From a phone's window to 4K.
const SIZES: [Viewport; 4] = [
    Viewport::PHONE,
    Viewport::new("desk", 1280, 800),
    Viewport::FULL_HD,
    Viewport::UHD,
];

const LONG: Duration = Duration::from_secs(180);
/// A control only an open sheet has, whatever it asks.
const OPEN: &str = "Counts";
const FOLD: &str = "Fold";

/// Three free creatures and nothing to pay for.
const FREE: &str = "0:Ornithopter;0:Ornithopter;0:Ornithopter;0:Plains";

/// `times` copies of each of these for the player.
fn board(cards: &[(&str, usize)]) -> String {
    let mut all = vec!["0:Plains".to_owned()];
    for (card, times) in cards {
        all.extend(std::iter::repeat_n(format!("0:{card}"), *times));
    }
    all.join(";")
}

fn launch(cards: &[(&str, usize)], hand: &str) -> Launch {
    Launch::new()
        .lang("de")
        .viewport(Viewport::FULL_HD)
        .preference("reduce_motion", true.into())
        .env("BAYLEE_DEV_SEED", "4242")
        .env("BAYLEE_DEV_SEAT_BOARD", &board(cards))
        .env("BAYLEE_DEV_SEAT_HAND", hand)
}

fn point_at_nothing(client: &Client) -> Result<()> {
    client.hover(at(3.0, 3.0))?;
    client.wait_until("no tooltip and no card", |s| {
        s.at_rest() && s.hovered().is_none() && s.at("/tooltip").is_null()
    })?;
    Ok(())
}

fn picture(client: &mut Client, name: &str) -> Result<()> {
    point_at_nothing(client)?;
    let name = format!("{name}-{}", client.viewport().name);
    client.screenshot(&name)?;
    Ok(())
}

fn at_every_size(client: &mut Client, name: &str) -> Result<()> {
    for size in SIZES {
        client.resize(size)?;
        picture(client, name)?;
    }
    client.resize(Viewport::FULL_HD)?;
    Ok(())
}

/// Into the player's own first main phase, from the opening hand.
fn to_my_main_phase(client: &Client) -> Result<()> {
    client.press("K")?;
    for _ in 0..80 {
        let screen = client.wait_for("a stop of this seat's", LONG, |s| {
            s.at_rest() && s.at("/view/awaiting") == s.at("/view/seat")
        })?;
        if screen.at("/view/active") == screen.at("/view/seat") && screen.at("/view/step") == "Main"
        {
            return Ok(());
        }
        let seq = screen.at("/view/seq").as_u64();
        // At a full table the next stop may already be on its way, and a
        // press meant for this one would pass that one by.
        std::thread::sleep(Duration::from_millis(400));
        if client.screen()?.at("/view/seq").as_u64() != seq {
            continue;
        }
        client.press("Space")?;
        client.wait_for("the game moving on", LONG, |s| {
            s.at("/view/seq").as_u64() != seq
        })?;
    }
    bail!("the player's own main phase never came")
}

fn a_duel(client: &Client) -> Result<()> {
    client.play_offline()?;
    client.click(press("Play(PlayHouse)"))?;
    client.wait_for("the opening hand", LONG, |s| {
        s.in_duel() && s.at_rest() && s.control("Keep").is_some()
    })?;
    to_my_main_phase(client)
}

fn a_table_of(client: &Client, players: usize) -> Result<()> {
    client.play_offline()?;
    client.click(press("Play(CreateTable)"))?;
    client.click(press(format!("Play(Players({players}))")))?;
    client.click(press("Play(Open)"))?;
    let last = format!("Room(Inspect({}))", players - 1);
    client.wait_until("every chair", |s| s.control(&last).is_some())?;
    client.click(press("Room(StartRoom(0))"))?;
    client.wait_for("the opening hand", LONG, |s| {
        s.in_duel() && s.at_rest() && s.control("Keep").is_some()
    })?;
    to_my_main_phase(client)
}

/// Plays `card`, which sets everything on the board off.
fn play(client: &Client, card: &str) -> Result<()> {
    let screen = client.wait_for("a quiet main phase", LONG, |s| {
        s.at_rest()
            && s.at("/view/awaiting") == s.at("/view/seat")
            && s.at("/interaction/pending")
                .to_string()
                .contains("Priority")
            && s.at("/view/stack").as_array().is_some_and(Vec::is_empty)
    })?;
    let (x, y) = screen
        .cards_in("hand")
        .find(|c| c.name == card)
        .with_context(|| format!("{card} in the hand"))?
        .rect
        .centre();
    client.click(at(x, y))?;
    if card == "Ornithopter" {
        client.wait_until("it is armed", |s| !s.at("/armed").is_null())?;
        client.press("Space")?;
        client.wait_for("it is on the stack", LONG, |s| {
            s.at("/view/stack")
                .as_array()
                .is_some_and(|x| !x.is_empty())
        })?;
        client.press("Space")?;
    }
    Ok(())
}

/// Plays it and waits for the sheet.
fn ask(client: &Client, card: &str) -> Result<()> {
    play(client, card)?;
    client.wait_for("the sheet", LONG, |s| {
        s.at_rest() && s.control(OPEN).is_some()
    })?;
    Ok(())
}

/// Sends the order and passes until the stack is empty again.
fn send_and_resolve(client: &Client) -> Result<()> {
    client.press("Enter")?;
    client.wait_for("the triggers on the stack", LONG, |s| {
        s.at_rest()
            && s.control(OPEN).is_none()
            && s.at("/view/stack").as_array().is_some_and(|x| x.len() > 1)
    })?;
    for _ in 0..80 {
        let screen = client.wait_for("a stop", LONG, |s| {
            s.at_rest() && s.at("/view/awaiting") == s.at("/view/seat")
        })?;
        if screen
            .at("/view/stack")
            .as_array()
            .is_some_and(Vec::is_empty)
        {
            return Ok(());
        }
        let seq = screen.at("/view/seq").as_u64();
        client.press("Space")?;
        client.wait_for("the next one", LONG, |s| s.at("/view/seq").as_u64() != seq)?;
    }
    bail!("the stack never emptied")
}

const TWO: [(&str, usize); 2] = [("Soul Warden", 1), ("Impact Tremors", 1)];

/// Two different triggers, folded to the bar, its counts, a rule laid down
/// and the note of its answer, and the list that holds it.
#[test]
#[ignore = "opens a client window: cargo dev e2e trigger_dialog"]
fn two_of_them_and_a_rule() {
    e2e::run_with(launch(&TWO, FREE), |client| {
        a_duel(client)?;
        ask(client, "Ornithopter")?;
        at_every_size(client, "two")?;
        client.click(press(FOLD))?;
        client.wait_until("the bar", |s| s.control(OPEN).is_none())?;
        at_every_size(client, "folded")?;
        client.press("X")?;
        client.wait_until("the sheet again", |s| s.control(OPEN).is_some())?;
        send_and_resolve(client)?;

        ask(client, "Ornithopter")?;
        client.press("I")?;
        at_every_size(client, "counts")?;
        client.press("I")?;
        client.click(press("Reach(Game)"))?;
        client.settled()?;
        at_every_size(client, "rule")?;
        send_and_resolve(client)?;

        play(client, "Ornithopter")?;
        client.wait_for("the rule's answer on the stack", LONG, |s| {
            s.at_rest() && s.at("/view/stack").as_array().is_some_and(|x| x.len() == 2)
        })?;
        ensure!(client.screen()?.control(OPEN).is_none(), "it asked");
        client.screenshot("note-full-hd")?;
        client.click(press("Remembered"))?;
        client.settled()?;
        at_every_size(client, "remembered")?;
        client.click(text("Zurück"))?;
        client.click(text("Einstellungen"))?;
        client.click(press("Settings(Section(Gameplay))"))?;
        client.hover(press("Settings(ToggleTriggerNote)"))?;
        client.settled()?;
        client.screenshot("settings-full-hd")?;
        Ok(())
    });
}

/// One with a "may" and one that chooses a target; each with the tooltips of
/// the row above, and a row carried across the others.
#[test]
#[ignore = "opens a client window: cargo dev e2e trigger_dialog"]
fn three_with_a_choice() {
    let cards = [
        ("Impact Tremors", 1),
        ("Soul's Attendant", 1),
        ("Warstorm Surge", 1),
    ];
    e2e::run_with(launch(&cards, FREE), |client| {
        a_duel(client)?;
        ask(client, "Ornithopter")?;
        at_every_size(client, "three")?;
        client.hover(press("Way(TargetsFirst)"))?;
        client.wait_until("its name in the head", |s| s.shows("Mit Ziel zuerst"))?;
        client.screenshot("tool-named-full-hd")?;
        client.hover(press("Reach(Always)"))?;
        client.wait_until("its tooltip", |s| !s.at("/tooltip").is_null())?;
        client.screenshot("reach-tooltip-full-hd")?;
        client.press("3")?;
        client.settled()?;
        picture(client, "moved")
    });
}

#[test]
#[ignore = "opens a client window: cargo dev e2e trigger_dialog"]
fn five_twins() {
    let cards = [
        ("Soul Warden", 5),
        ("Impact Tremors", 1),
        ("Corpse Knight", 1),
    ];
    e2e::run_with(launch(&cards, FREE), |client| {
        a_duel(client)?;
        ask(client, "Ornithopter")?;
        at_every_size(client, "twins")
    });
}

const MIXED: [(&str, usize); 12] = [
    ("Soul Warden", 3),
    ("Essence Warden", 2),
    ("Soul's Attendant", 2),
    ("Suture Priest", 1),
    ("Impact Tremors", 3),
    ("Purphoros, God of the Forge", 1),
    ("Corpse Knight", 2),
    ("Terror of the Peaks", 1),
    ("Warstorm Surge", 2),
    ("Witty Roastmaster", 1),
    ("Genesis Chamber", 1),
    ("Ajani's Welcome", 1),
];

#[test]
#[ignore = "opens a client window: cargo dev e2e trigger_dialog"]
fn twenty_mixed() {
    e2e::run_with(launch(&MIXED, FREE), |client| {
        a_duel(client)?;
        ask(client, "Ornithopter")?;
        at_every_size(client, "twenty")
    });
}

#[test]
#[ignore = "opens a client window: cargo dev e2e trigger_dialog"]
fn sixty_of_them() {
    let cards = MIXED.map(|(card, times)| {
        // One of a legend is all the table keeps.
        let legend = card.contains(", ");
        (card, if legend { 1 } else { times * 3 })
    });
    e2e::run_with(launch(&cards, FREE), |client| {
        a_duel(client)?;
        ask(client, "Ornithopter")?;
        at_every_size(client, "sixty")
    });
}

/// A land that hits its player for two and the opponent for one, with two
/// and one life left: one order wins and the other loses.
#[test]
#[ignore = "opens a client window: cargo dev e2e trigger_dialog"]
fn an_order_that_wins_and_one_that_loses() {
    let cards = [("Ankh of Mishra", 1), ("Tunneling Geopede", 1)];
    let launch = launch(&cards, FREE).env("BAYLEE_DEV_SEAT_LIFE", "0:2;1:1");
    e2e::run_with(launch, |client| {
        a_duel(client)?;
        ask(client, "Plains")?;
        at_every_size(client, "wins")?;
        client.press("R")?;
        client.settled()?;
        at_every_size(client, "loses")
    });
}

#[test]
#[ignore = "opens a client window: cargo dev e2e trigger_dialog"]
fn a_table_of_four() {
    e2e::run_with(launch(&MIXED[..5], FREE), |client| {
        a_table_of(client, 4)?;
        ask(client, "Ornithopter")?;
        at_every_size(client, "four")
    });
}

#[test]
#[ignore = "opens a client window: cargo dev e2e trigger_dialog"]
fn a_table_of_eight() {
    e2e::run_with(launch(&TWO, FREE), |client| {
        a_table_of(client, 8)?;
        ask(client, "Ornithopter")?;
        at_every_size(client, "eight")
    });
}

const FIVE: [(&str, usize); 4] = [
    ("Impact Tremors", 1),
    ("Soul's Attendant", 1),
    ("Warstorm Surge", 1),
    ("Soul Warden", 2),
];

fn one_look(name: &str, launch: Launch) {
    e2e::run_with(launch, |client| {
        a_duel(client)?;
        ask(client, "Ornithopter")?;
        picture(client, name)
    });
}

#[test]
#[ignore = "opens a client window: cargo dev e2e trigger_dialog"]
fn look_smallest_writing() {
    one_look("smallest", launch(&FIVE, FREE).text_step(TextStep::Xs));
}

#[test]
#[ignore = "opens a client window: cargo dev e2e trigger_dialog"]
fn look_largest_writing() {
    one_look("largest", launch(&FIVE, FREE).text_step(TextStep::Xl));
}

#[test]
#[ignore = "opens a client window: cargo dev e2e trigger_dialog"]
fn look_english() {
    one_look("english", launch(&FIVE, FREE).lang("en"));
}

/// A language whose words run long.
#[test]
#[ignore = "opens a client window: cargo dev e2e trigger_dialog"]
fn look_french() {
    one_look("french", launch(&FIVE, FREE).lang("fr"));
}

/// A row on the screen: the trigger it stands for, and its middle.
struct Placed {
    label: String,
    x: f32,
    y: f32,
}

/// The rows as they are drawn, from the top.
#[allow(clippy::cast_possible_truncation)] // places on a screen
fn rows(screen: &Screen) -> Vec<Placed> {
    let number =
        |button: &serde_json::Value, key: &str| button[key].as_f64().map_or(0.0, |n| n as f32);
    let mut rows: Vec<Placed> = screen
        .at("/buttons")
        .as_array()
        .into_iter()
        .flatten()
        .filter(|button| button["kind"] == "browser-card")
        .map(|button| Placed {
            label: button["label"].to_string(),
            x: number(button, "at_x"),
            y: number(button, "at_y"),
        })
        .collect();
    rows.sort_by(|a, b| a.y.total_cmp(&b.y));
    rows
}

/// A row on its way: under the pointer, with the others making room and the
/// line where it would land; and the order it leaves behind.
#[test]
#[ignore = "opens a client window: cargo dev e2e trigger_dialog"]
fn a_row_is_carried() {
    let launch = launch(&FIVE, FREE).preference("reduce_motion", false.into());
    e2e::run_with(launch, |client| {
        a_duel(client)?;
        ask(client, "Ornithopter")?;
        let screen = client.settled()?;
        let places = rows(&screen);
        ensure!(places.len() == 4, "{} rows", places.len());
        let (x, first, third) = (places[0].x, places[0].y, places[2].y);
        client.hold(x, first)?;
        for step in 1..=6_u8 {
            let y = first + (third + 12.0 - first) * f32::from(step) / 6.0;
            client.hover(at(x, y))?;
        }
        std::thread::sleep(Duration::from_millis(500));
        client.screenshot("carried-full-hd")?;
        client.let_go()?;
        std::thread::sleep(Duration::from_millis(80));
        client.screenshot("landing-full-hd")?;
        let after = rows(&client.settled()?);
        ensure!(after[2].label == places[0].label, "it did not land third");
        picture(client, "landed")
    });
}

/// A finger on a phone: larger targets, and a row carried by its grip.
#[test]
#[ignore = "opens a client window: cargo dev e2e trigger_dialog"]
fn under_a_finger() {
    let launch = launch(&TWO, FREE).viewport(Viewport::PHONE);
    e2e::run_with(launch, |client| {
        a_duel(client)?;
        ask(client, "Ornithopter")?;
        let keys = client.locate(&press("Reach(Game)"))?;
        client.tap(press("Reach(Game)"))?;
        client.settled()?;
        client.screenshot("finger-phone")?;
        let row = client.locate(&press("Way(Reverse)")).context("the tools")?;
        ensure!(keys.h > 0.0 && row.h > 0.0, "nothing to touch");
        let places = rows(&client.screen()?);
        ensure!(places.len() == 2, "{} rows", places.len());
        let (x, first, second) = (places[0].x, places[0].y, places[1].y);
        client.touch_start(1, x, first)?;
        std::thread::sleep(Duration::from_millis(700));
        for step in 1..=4_u8 {
            let y = first + (second + 8.0 - first) * f32::from(step) / 4.0;
            client.touch_move(1, x, y)?;
        }
        std::thread::sleep(Duration::from_millis(400));
        client.screenshot("finger-carries-phone")?;
        client.touch_end(1, x, second + 8.0)?;
        let after = rows(&client.settled()?);
        ensure!(after[1].label == places[0].label, "it did not land second");
        client.screenshot("finger-dropped-phone")?;
        Ok(())
    });
}

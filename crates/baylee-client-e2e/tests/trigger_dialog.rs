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

/// Passes until the stack is empty again.
fn resolve(client: &Client) -> Result<()> {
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
        client.press("Enter")?;
        resolve(client)?;

        ask(client, "Ornithopter")?;
        client.press("I")?;
        at_every_size(client, "counts")?;
        client.press("I")?;
        client.click(press("Reach(Game)"))?;
        client.settled()?;
        at_every_size(client, "rule")?;
        client.press("Enter")?;
        resolve(client)?;

        play(client, "Ornithopter")?;
        client.wait_for("the rule's answer on the stack", LONG, |s| {
            s.at_rest() && s.at("/view/stack").as_array().is_some_and(|x| x.len() == 2)
        })?;
        ensure!(client.screen()?.control(OPEN).is_none(), "it asked");
        client.screenshot("note-full-hd")?;
        client.click(press("Remembered"))?;
        client.settled()?;
        at_every_size(client, "remembered")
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
        at_every_size(client, "three")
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
    let cards = MIXED.map(|(card, times)| (card, times * 3));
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

/// The smallest and the largest writing, English, and a language whose words
/// run long.
#[test]
#[ignore = "opens a client window: cargo dev e2e trigger_dialog"]
fn other_sizes_and_languages() {
    let cards = [
        ("Impact Tremors", 1),
        ("Soul's Attendant", 1),
        ("Warstorm Surge", 1),
        ("Soul Warden", 2),
    ];
    let plain = || launch(&cards, FREE);
    let looks = [
        ("smallest", plain().text_step(TextStep::Xs)),
        ("largest", plain().text_step(TextStep::Xl)),
        ("english", plain().lang("en")),
        ("french", plain().lang("fr")),
    ];
    e2e::run_with(plain(), |client| {
        for (name, launch) in looks {
            client.restart(&launch)?;
            a_duel(client)?;
            ask(client, "Ornithopter")?;
            picture(client, name)?;
        }
        Ok(())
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
        Ok(())
    });
}

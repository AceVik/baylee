//! The shelf under the table: the two standing orders at its right end, the
//! icons at both of them and what they say (`docs/keyboard-map/turn.md`
//! §"The shelf's two switches", `docs/client/ledge.md` §"The shelf's icons").
//!
//! Each test leaves the table's pictures and, beside each, the shelf cut out
//! of it at 1:1 (`…-shelf.png`), for whoever judges its look.
use std::{path::Path, process::Command, thread::sleep, time::Duration};

use anyhow::Context;
use baylee_client_e2e::prelude::*;
use serde_json::json;

/// From a phone's window to 4K.
const SIZES: [Viewport; 4] = [
    Viewport::PHONE,
    Viewport::DESKTOP_FLOOR,
    Viewport::FULL_HD,
    Viewport::UHD,
];

const TURNS: &str = "ShelfSwitch(SkipOpponentTurns)";
const STACK: &str = "ShelfSwitch(PassStack)";
/// The longest the house takes for its turn.
#[cfg(unix)]
const WHOLE_TURN: Duration = Duration::from_secs(120);
const BURGER: &str = "ToggleGameMenu";

/// Off, one of them on, both on.
const STATES: [(&str, [bool; 2]); 3] = [
    ("off", [false, false]),
    ("one", [true, false]),
    ("both", [true, true]),
];

fn launch() -> Launch {
    Launch::new()
        .lang("de")
        .viewport(Viewport::FULL_HD)
        .preference("reduce_motion", true.into())
        .env("BAYLEE_DEV_SEED", "4242")
        .env(
            "BAYLEE_DEV_SEAT_BOARD",
            "0:Swamp;0:Swamp;0:Mountain;0:Mountain;0:Forest;0:Forest;0:Island;\
             0:Wirewood Symbiote;1:Llanowar Elves;1:Forest",
        )
        .env(
            "BAYLEE_DEV_SEAT_HAND",
            "0:Dismember;0:Sprouting Thrinax;0:Lightning Bolt;0:Unsummon;0:Brainstorm;\
             0:Island;0:Forest",
        )
}

/// Whether a switch is on, by what it says of itself.
fn is_on(screen: &Screen, switch: &str) -> Option<bool> {
    let buttons = screen.at("/buttons").as_array()?;
    let row = buttons.iter().find(|row| row["label"] == switch)?;
    row["on"].as_bool()
}

/// Where both switches stand.
fn places(screen: &Screen) -> Result<[Rect; 2]> {
    let place = |name: &str| {
        let control = screen.control(name);
        control
            .map(|c| c.rect)
            .with_context(|| format!("no {name}"))
    };
    Ok([place(TURNS)?, place(STACK)?])
}

/// Presses the switches into this state, where they stand.
fn set(client: &Client, want: [bool; 2]) -> Result<()> {
    for (switch, want) in [TURNS, STACK].into_iter().zip(want) {
        if is_on(&client.screen()?, switch) != Some(want) {
            client.click(press(switch))?;
            client.wait_until("the switch turned", |s| is_on(s, switch) == Some(want))?;
        }
    }
    Ok(())
}

/// The pointer where nothing is.
#[allow(clippy::cast_precision_loss)] // window pixels
fn point_at_nothing(client: &Client) -> Result<()> {
    let size = client.viewport();
    client.hover(at(size.width as f32 * 0.5, size.height as f32 * 0.02))?;
    client.wait_until("no tooltip and no card", |s| {
        s.at_rest() && s.hovered().is_none() && s.at("/tooltip").is_null()
    })?;
    Ok(())
}

/// The chat's door, which a signed-in player has.
fn with_the_chat(client: &Client) -> Result<()> {
    let session = json!({"friends": 8, "lines": 6});
    client.devctl().post("seed", &session)?;
    client.wait_until("the chat's door", |s| s.control("ToggleChat").is_some())?;
    Ok(())
}

/// The whole table, and the shelf cut out of it with what stands over it.
fn picture(client: &mut Client, name: &str, over: f32) -> Result<()> {
    let screen = client.screen()?;
    let burger = screen.control(BURGER).context("no menu button")?.rect;
    let name = format!("{name}-{}", client.viewport().name);
    let table = client.screenshot(&name)?;
    crop(&table, burger, over)
}

#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss
)] // window pixels
fn crop(table: &Path, burger: Rect, over: f32) -> Result<()> {
    let picture = image::open(table)?;
    let air = burger.h * 0.6;
    let top = (burger.y - air - over).max(0.0) as u32;
    let bottom = ((burger.bottom() + air) as u32).min(picture.height());
    let shelf = picture.crop_imm(0, top, picture.width(), bottom - top);
    let name = table.file_stem().and_then(|name| name.to_str());
    let name = format!("{}-shelf.png", name.context("a picture's name")?);
    shelf.save(table.with_file_name(name))?;
    Ok(())
}

/// The picture of every state of the switches at every size. They stand where
/// they stood whatever is asked, and turning one answers nothing.
fn every_state(client: &mut Client, what: &str) -> Result<()> {
    for size in SIZES {
        client.resize(size)?;
        let stood = places(&client.screen()?)?;
        for (name, want) in STATES {
            let asked = client.screen()?.at("/view/seq").as_u64();
            set(client, want)?;
            point_at_nothing(client)?;
            let screen = client.screen()?;
            ensure!(places(&screen)? == stood, "{what} at {size}: they moved");
            ensure!(
                screen.at("/view/seq").as_u64() == asked,
                "{what} at {size}: a switch answered"
            );
            picture(client, &format!("{what}-{name}"), 0.0)?;
        }
        set(client, [false, false])?;
    }
    client.resize(Viewport::FULL_HD)?;
    Ok(())
}

/// Rests on every icon of the shelf in turn and photographs what it says.
fn every_tooltip(client: &mut Client) -> Result<()> {
    let screen = client.screen()?;
    let shelf = screen.control(BURGER).context("no menu button")?.rect;
    let mut icons: Vec<Rect> = screen
        .controls()
        .iter()
        .filter(|c| (c.rect.centre().1 - shelf.centre().1).abs() < 2.0)
        .filter(|c| {
            c.press.starts_with("SortHand")
                || c.press.starts_with("Shelf")
                || c.press.starts_with("Toggle")
        })
        .map(|c| c.rect)
        .collect();
    // The zones' door carries no action: it is the gap in the row.
    let log = screen.control("ToggleLog").context("no log door")?.rect;
    icons.push(Rect::new(
        f32::midpoint(log.x, shelf.x),
        log.y,
        log.w,
        log.h,
    ));
    icons.sort_by(|a, b| a.x.total_cmp(&b.x));
    for (index, icon) in icons.into_iter().enumerate() {
        let (x, y) = icon.centre();
        client.hover(at(x, y))?;
        sleep(Duration::from_millis(700));
        let screen = client.wait_until("its tooltip", |s| !s.at("/tooltip").is_null())?;
        let lines = screen.at("/tooltip/lines").as_array();
        ensure!(lines.is_some_and(|l| l.len() == 2), "a name and a sentence");
        let bubble: [f32; 4] = serde_json::from_value(screen.at("/tooltip/rect").clone())?;
        let [left, top, width, height] = bubble;
        let bubble = Rect::new(left, top, width, height);
        ensure!(bubble.overlap(&icon).is_empty(), "it stands on its icon");
        ensure!(
            screen.window().contains(&bubble, 0.5),
            "it leaves the window"
        );
        picture(client, &format!("tooltip-{index}"), height * 1.4)?;
        point_at_nothing(client)?;
    }
    Ok(())
}

/// Every order the hand can be in, pressed at its icon.
fn every_order(client: &mut Client) -> Result<()> {
    for order in ["Mana", "Name", "Type", "Color", "Draw"] {
        client.click(press(format!("SortHand({order})")))?;
        client.settled()?;
        point_at_nothing(client)?;
        picture(client, &format!("order-{}", order.to_lowercase()), 0.0)?;
    }
    Ok(())
}

/// Into the player's own first main phase.
fn to_my_main_phase(client: &Client) -> Result<()> {
    client.press("K")?;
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

/// Holds the engine of this test's own client, or lets it go on. Nobody is
/// asked while it stands, for as long as the pictures take.
#[cfg(unix)]
fn hold(client: &Client, held: bool) -> Result<()> {
    let client = client.pid().context("no client")?.to_string();
    let signal = if held { "-STOP" } else { "-CONT" };
    let status = Command::new("pkill")
        .args([signal, "-P", &client, "-f", "baylee-engine-local"])
        .status()?;
    ensure!(status.success(), "no engine of this client's");
    Ok(())
}

/// Passes into the house's turn, which asks this seat nothing with both orders
/// on, and holds the engine there.
#[cfg(unix)]
fn until_nobody_asks(client: &Client) -> Result<()> {
    let mine = |s: &Screen, field: &str| s.at(field) == s.at("/view/seat");
    set(client, [true, true])?;
    for _ in 0..40 {
        let screen = client.wait_for("a stop or the house's turn", WHOLE_TURN, |s| {
            mine(s, "/view/awaiting") || !mine(s, "/view/active")
        })?;
        if mine(&screen, "/view/awaiting") {
            if screen.control("DeclareNothing").is_some() {
                client.click(press("DeclareNothing"))?;
            } else {
                client.press("Space")?;
            }
            sleep(Duration::from_millis(60));
            continue;
        }
        hold(client, true)?;
        sleep(Duration::from_millis(400));
        let screen = client.screen()?;
        if !mine(&screen, "/view/awaiting") && screen.at("/interaction/pending").is_null() {
            return Ok(());
        }
        hold(client, false)?;
    }
    bail!("this seat was asked at every look")
}

#[test]
#[ignore = "opens a client window: cargo dev e2e table_shelf"]
fn the_shelf_of_a_duel() {
    e2e::run_with(launch(), |client| {
        client.play_offline()?;
        client.click(press("Play(PlayHouse)"))?;
        client.wait_for("the opening hand", Duration::from_secs(120), |s| {
            s.in_duel() && s.at_rest() && s.control("Keep").is_some()
        })?;
        every_state(client, "hand-asked")?;

        to_my_main_phase(client)?;
        every_state(client, "asked")?;
        for size in [Viewport::FULL_HD, Viewport::UHD] {
            client.resize(size)?;
            every_order(client)?;
        }
        for size in SIZES {
            client.resize(size)?;
            every_tooltip(client)?;
        }

        // The longest pay row this hand has.
        set(client, [true, false])?;
        for (spell, what) in [
            ("Dismember", "paying-life"),
            ("Sprouting Thrinax", "paying"),
        ] {
            // Armed anew at every size: a card that slides away under a
            // resting pointer keeps its preview up.
            for size in SIZES {
                client.resize(size)?;
                client.click(in_hand(spell))?;
                client.wait_until("a spell armed", |s| !s.at("/armed").is_null())?;
                point_at_nothing(client)?;
                places(&client.screen()?)?;
                picture(client, what, 0.0)?;
                client.press("Escape")?;
                client.wait_until("the spell put back", |s| s.at("/armed").is_null())?;
            }
        }

        // Its targets are asked for once it is on its way.
        client.click(in_hand("Lightning Bolt"))?;
        client.wait_until("the Bolt armed", |s| !s.at("/armed").is_null())?;
        client.press("Space")?;
        point_at_nothing(client)?;
        client.wait_for("its targets", Duration::from_secs(30), |s| {
            s.at("/armed").is_null() && s.at("/interaction/pending").to_string().contains("Target")
        })?;
        for size in SIZES {
            client.resize(size)?;
            point_at_nothing(client)?;
            places(&client.screen()?)?;
            picture(client, "targets", 0.0)?;
        }
        Ok(())
    });
}

#[cfg(unix)]
#[test]
#[ignore = "opens a client window: cargo dev e2e table_shelf"]
fn the_shelf_while_nobody_is_asked() {
    e2e::run_with(launch(), |client| {
        client.play_the_house()?;
        to_my_main_phase(client)?;
        until_nobody_asks(client)?;
        let shown = every_state(client, "waiting");
        hold(client, false)?;
        shown
    });
}

#[test]
#[ignore = "opens a client window: cargo dev e2e table_shelf"]
fn the_shelf_of_eight() {
    e2e::run_with(launch(), |client| {
        client.play_offline()?;
        client.click(press("Play(CreateTable)"))?;
        client.click(press("Play(Players(8))"))?;
        client.click(press("Play(Open)"))?;
        client.wait_until("all eight chairs", |s| {
            s.control("Room(Inspect(7))").is_some()
        })?;
        client.click(press("Room(StartRoom(0))"))?;
        client.wait_for("the opening hand", Duration::from_secs(180), |s| {
            s.in_duel() && s.at_rest() && s.control("Keep").is_some()
        })?;
        with_the_chat(client)?;
        every_state(client, "eight")
    });
}

/// A finger on a phone: the orders stand in the menu, and a hold says what one
/// does without giving it.
#[test]
#[ignore = "opens a client window: cargo dev e2e table_shelf"]
fn the_shelf_under_a_finger() {
    e2e::run_with(launch().viewport(Viewport::PHONE), |client| {
        client.play_offline()?;
        client.click(press("Play(PlayHouse)"))?;
        client.wait_for("the opening hand", Duration::from_secs(120), |s| {
            s.in_duel() && s.at_rest() && s.control("Keep").is_some()
        })?;
        client.devctl().post("shell", &json!({"input": "touch"}))?;
        client.settled()?;
        client.tap(press(BURGER))?;
        client.wait_until("the orders in the menu", |s| is_on(s, TURNS).is_some())?;
        client.settled()?;
        for want in [true, false, true] {
            client.tap(press(TURNS))?;
            client.wait_until("the switch turned", |s| is_on(s, TURNS) == Some(want))?;
            ensure!(client.screen()?.control("Keep").is_some(), "it answered");
        }
        client.settled()?;
        picture(client, "finger", 0.0)?;
        // With the chat's door, which a signed-in player has, the doors share
        // what the question leaves them.
        with_the_chat(client)?;
        client.settled()?;
        picture(client, "finger-chat", 0.0)?;
        let (x, y) = client.locate(&press(STACK))?.centre();
        client.touch_start(1, x, y)?;
        sleep(Duration::from_millis(900));
        picture(client, "finger-holds", 0.0)?;
        client.touch_end(1, x, y)?;
        client.settled()?;
        ensure!(is_on(&client.screen()?, STACK) == Some(false), "it pressed");
        client.tap(press(BURGER))?;
        client.wait_until("the menu closed", |s| s.control(TURNS).is_none())?;
        to_my_main_phase(client)?;
        // The hand peeks over the edge: a first tap on a card's head opens it.
        for _ in 0..2 {
            let hand = client.settled()?;
            let mut held = hand.cards_in("hand").filter(|c| c.name == "Dismember");
            let card = held.next().context("Dismember in the hand")?.rect;
            if hand.at("/armed").is_null() {
                client.tap(at(card.centre().0, card.y + 12.0))?;
            }
        }
        client.wait_until("a spell armed", |s| !s.at("/armed").is_null())?;
        client.settled()?;
        picture(client, "finger-chat-paying-life", 0.0)?;
        Ok(())
    });
}

//! Native contacts on a scaled landscape canvas. No real gateway or account.
use anyhow::Context as _;
use baylee_client_e2e::prelude::*;
use std::time::Duration;

fn phone(client: &Client) -> Result<()> {
    client
        .devctl()
        .post("shell", &serde_json::json!({"input":"touch"}))?;
    client.settled()?;
    Ok(())
}

fn panel(screen: &Screen, name: &str) -> Option<Rect> {
    let bounds = screen.at(&format!("/presentation/touch/{name}"));
    let read = |key: &str| serde_json::from_value::<f32>(bounds[key].clone()).ok();
    Some(Rect::new(read("x")?, read("y")?, read("w")?, read("h")?))
}

fn phone_launch() -> Launch {
    // The mark of a deck that will not play breathes, and a screen that
    // breathes never comes to rest.
    Launch::new()
        .viewport(Viewport::PHONE)
        .lang("de")
        .preference("reduce_motion", true.into())
}

#[test]
#[ignore = "reads a card from an offline deck editor on a phone"]
fn tap_a_card_picture_without_adding_it() {
    e2e::run_with(phone_launch(), |client| {
        phone(client)?;
        client.tap(press("Front(PlayOffline)"))?;
        client.wait_until("offline", |s| s.flag("/account/offline"))?;
        client.tap(press("Header(Nav(1))"))?;
        client.wait_until("the book's list of decks", |s| {
            s.control("Decks(NewDeck)").is_some()
        })?;
        let decks = client.settled()?;
        // The word in the list's heading, and on an empty shelf the one in the
        // list too: a finger has to be able to hit each.
        let words: Vec<_> = decks
            .controls()
            .iter()
            .filter(|c| c.press == "Decks(NewDeck)")
            .collect();
        ensure!(
            words.iter().all(|c| c.rect.w >= 44. && c.rect.h >= 44.),
            "a new deck too small for a finger: {:?}",
            words.iter().map(|c| c.rect.to_string()).collect::<Vec<_>>()
        );
        let (x, y) = words[0].rect.centre();
        client.tap(at(x, y))?;
        let pool = client.wait_until("pool pictures", |s| {
            s.controls()
                .iter()
                .any(|c| c.press.starts_with("Build(Inspect("))
        })?;
        let picture = pool
            .controls()
            .iter()
            .filter(|c| {
                c.press.starts_with("Build(Inspect(")
                    && c.rect.h > 0.
                    && c.rect.x >= 0.
                    && c.rect.right() < 844.
                    && c.rect.y > 55.
                    && c.rect.bottom() < 360.
            })
            .min_by(|a, b| a.rect.w.total_cmp(&b.rect.w))
            .expect("one visible picture");
        let (x, y) = picture.rect.centre();
        client.tap(at(x, y))?;
        client.wait_until("card window", |s| s.control("Build(PickerClose)").is_some())?;
        let read = client.settled()?;
        client.screenshot("inspector")?;
        let close = read
            .controls()
            .iter()
            .find(|c| c.press == "Build(PickerClose)" && c.rect.w < 125.)
            .expect("visible close control");
        let (x, y) = close.rect.centre();
        client.tap(at(x, y))?;
        let after = client.wait_until("back to the pool", |s| {
            s.control("Build(PickerClose)").is_none()
        })?;
        ensure!(
            after
                .controls()
                .iter()
                .all(|c| !c.press.starts_with("Build(InspectRow("))
        );
        Ok(())
    });
}

#[test]
#[ignore = "opens a client window for native contact gestures"]
fn help_is_readable_without_pressing_or_swiping_the_button() {
    e2e::run_with(phone_launch(), |client| {
        phone(client)?;
        let menu = press("Front(FrontMenu)");
        let (x, y) = client.settled()?.locate(&menu)?.centre();
        let closed = |s: &Screen| {
            s.control("Shared(PickLang(En))")
                .is_none_or(|c| c.rect.w < 1.)
        };
        client.touch_start(1, x, y)?;
        client.touch_move(1, x - 38., y)?;
        client.touch_move(1, x, y)?;
        client.touch_end(1, x, y)?;
        ensure!(closed(&client.settled()?), "returning swipe became a tap");
        client.touch_start(1, x, y)?;
        client.touch_cancel(1, x, y)?;
        ensure!(closed(&client.settled()?), "cancel became a tap");
        client.touch_start(1, x, y)?;
        client.touch_start(2, x - 14., y)?;
        client.touch_end(2, x - 14., y)?;
        client.touch_end(1, x, y)?;
        ensure!(closed(&client.settled()?), "two fingers became a tap");
        client.touch_start(1, x, y)?;
        let help = client.wait_until("a held control's explanation", |s| {
            panel(s, "TouchHelp").is_some()
        })?;
        let bounds = panel(&help, "TouchHelp").unwrap();
        ensure!(bounds.y > y + 20. && bounds.x >= 0. && bounds.right() <= 844.);
        client.touch_end(1, x, y)?;
        let reading = client.settled()?;
        ensure!(closed(&reading) && panel(&reading, "TouchHelp").is_some());
        client.screenshot("help")?;
        client.tap(menu)?;
        let open = client.wait_until("one short tap opens the language picker", |s| {
            !closed(s) && panel(s, "TouchHelp").is_none()
        })?;
        // Drawn; a finger reaches 44 (`touch_sizes`).
        ensure!(open.locate(&press("Shared(PickLang(En))"))?.h >= 34.5);
        for language in open.controls() {
            if language.press.starts_with("Shared(PickLang(") {
                ensure!(
                    open.window().contains(&language.rect, 1.0),
                    "{} leaves the glass: {}",
                    language.press,
                    language.rect
                );
            }
        }
        client.screenshot("picker")?;
        Ok(())
    });
}

#[test]
#[ignore = "opens an offline room to exercise tap and drag team assignment"]
fn teams_by_tap_and_by_drag() {
    team_gestures(Viewport::PHONE, 390.);
}

#[test]
#[ignore = "checks the eight-seat board at 2404 × 1080 with a density of 390 dpi"]
fn teams_on_a_wide_phone() {
    team_gestures(Viewport::new("wide-phone", 986, 443), 443.);
}

/// Where a finger meets a seat's picture. The middle of the seat's own
/// target can lie under the controls beside the name.
fn portrait(screen: &Screen, seat: u8) -> Result<(f32, f32)> {
    let target = screen.locate(&press(format!("Room(Inspect({seat}))")))?;
    Ok((target.x + 24., target.centre().1))
}

fn team_gestures(view: Viewport, foot: f32) {
    e2e::run_with(phone_launch().viewport(view), |client| {
        phone(client)?;
        client.tap(press("Front(PlayOffline)"))?;
        client.wait_until("offline", |s| s.flag("/account/offline"))?;
        client.tap(press("Play(CreateTable)"))?;
        client.tap(press("Play(Players(8))"))?;
        client.tap(press("Play(Open)"))?;
        client.wait_until("eight seats", |s| s.control("Room(Inspect(7))").is_some())?;
        client.settled()?;
        let (x, y) = portrait(&client.settled()?, 0)?;
        client.tap(at(x, y))?;
        client.tap(press("Room(SeatTeam(0, 0, 1))"))?;
        client.wait_until("first team", |s| s.shows("1   P1"))?;
        let before = client.settled()?;
        let (sx, sy) = portrait(&before, 1)?;
        let (dx, dy) = before.locate(&press("Room(TeamTarget(1))"))?.centre();
        client.touch_start(1, sx, sy)?;
        client.touch_move(1, sx.midpoint(dx), sy.midpoint(dy))?;
        client.touch_move(1, dx, dy)?;
        client.touch_end(1, dx, dy)?;
        let room = client.wait_until("team after dragging", |s| s.shows("1   P1 · P2"))?;
        ensure!(room.control("Room(CloseDetail)").is_none());
        client.screenshot("teams")?;
        let (x, y) = portrait(&client.settled()?, 1)?;
        client.tap(at(x, y))?;
        client.tap(press("Room(SeatTeam(0, 1, 0))"))?;
        client.wait_until("one seat remains", |s| {
            s.shows("1   P1") && !s.shows("1   P1 · P2")
        })?;
        // Start on a seat control rather than a portrait. This swipe must
        // scroll the room without opening the seat swap dialog.
        let picker = press("Room(RoomDeckPicker(7))");
        let mut lower = client.settled()?;
        for _ in 0..4 {
            if lower
                .locate(&picker)
                .is_ok_and(|deck| deck.bottom() <= foot)
            {
                break;
            }
            let (x, y) = (0..8)
                .filter_map(|seat| {
                    let dot = lower
                        .locate(&press(format!("Room(Position({seat}))")))
                        .ok()?;
                    Some(dot.centre())
                })
                .filter(|(_, y)| *y < foot - 20.)
                .max_by(|a, b| a.1.total_cmp(&b.1))
                .context("no seat dot to start the swipe on")?;
            client.touch_start(1, x, y)?;
            client.touch_move(1, x, y - 25.)?;
            client.touch_move(1, x, y - 160.)?;
            client.touch_end(1, x, y - 160.)?;
            lower = client.settled()?;
        }
        let deck = lower.locate(&picker)?;
        ensure!(deck.bottom() <= foot, "last deck still clipped at {deck:?}");
        ensure!(lower.control("Room(CloseDetail)").is_none());
        client.screenshot("lower-row")?;
        // A scroll must relinquish the contact so the next tap reaches
        // the picker belonging to this seat, including at the screen edge.
        let (x, y) = deck.centre();
        client.tap(at(x, y))?;
        client.wait_until("deck options for seat eight", |s| {
            // The built-in decks stand on the shelf every AI may play from.
            s.controls().iter().any(|c| {
                c.press.starts_with("Room(RoomDeck(0, 7,")
                    || c.press.starts_with("Room(AiDecks(Pick(")
            })
        })?;
        client.screenshot("seat-eight-deck")?;
        Ok(())
    });
}

fn seat_details(client: &mut Client) -> Result<()> {
    let s = client.settled()?;
    let [left, top, width, height]: [f32; 4] =
        serde_json::from_value(s.at("/chips/0/rect").clone())?;
    let (x, y) = (left + width * 0.5, top + height * 0.5);
    client.touch_start(1, x, y)?;
    client.wait_until("player details on hold", |s| {
        panel(s, "SeatDetails").is_some()
    })?;
    client.touch_end(1, x, y)?;
    std::thread::sleep(Duration::from_millis(330));
    client.screenshot("player")?;
    for action in ["SeatDetailsNext", "SeatDetailsPrevious", "SeatDetailsClose"] {
        let s = client.wait_until(action, |s| panel(s, action).is_some())?;
        let button = panel(&s, action).unwrap();
        ensure!(
            button.x >= 0. && button.y >= 0. && button.right() <= 844. && button.bottom() <= 390.,
            "{action} outside the phone: {button:?}"
        );
        let (x, y) = button.centre();
        client.tap(at(x, y))?;
        std::thread::sleep(Duration::from_millis(300));
    }
    client.wait_until("one tap closes the card", |s| {
        panel(s, "SeatDetails").is_none()
    })?;
    Ok(())
}

#[test]
#[ignore = "starts an offline table and reads the opening hand by touch"]
fn from_lobby_to_hand_without_a_mouse() {
    e2e::run_with(phone_launch(), |client| {
        phone(client)?;
        client.tap(press("Front(PlayOffline)"))?;
        client.wait_until("offline", |s| s.flag("/account/offline"))?;
        client.tap(press("Play(CreateTable)"))?;
        client.tap(press("Play(Players(4))"))?;
        client.settled()?;
        client.screenshot("setup")?;
        client.tap(press("Play(Open)"))?;
        client.wait_until("all four seats", |s| {
            s.control("Room(Inspect(3))").is_some()
        })?;
        client.settled()?;
        client.screenshot("room")?;
        client.tap(press("Room(Inspect(1))"))?;
        client.wait_until("seat info", |s| s.control("Room(CloseDetail)").is_some())?;
        client.screenshot("seat")?;
        // The entire shade is also a CloseDetail. Exercise the visible X.
        let close = client
            .settled()?
            .controls()
            .iter()
            .find(|c| c.press == "Room(CloseDetail)" && c.rect.w < 100.)
            .map(|c| c.rect)
            .expect("close button");
        let (x, y) = close.centre();
        client.tap(at(x, y))?;
        client.wait_until("seat info closed", |s| {
            s.control("Room(CloseDetail)").is_none()
        })?;
        client.tap(press("Room(StartRoom(0))"))?;
        client.wait_for("opening hand", Duration::from_secs(90), |s| {
            s.in_duel() && s.at_rest() && s.control("Keep").is_some()
        })?;
        client.tap(press("Keep"))?;
        client.wait_for("table after mulligan", Duration::from_secs(45), |s| {
            !s.at("/interaction/pending/Priority").is_null()
                && s.cards_in("hand").next().is_some()
                && !s.flag("/arrangement/moving")
        })?;
        seat_details(client)?;
        let s = client.settled()?;
        let card = s
            .cards_in("hand")
            .max_by(|a, b| a.rect.x.total_cmp(&b.rect.x))
            .unwrap();
        // The hand peeks: a finger finds the head of a card.
        let (x, _) = card.rect.centre();
        let y = card.rect.y.midpoint(s.window().h);
        client.touch_start(1, x, y)?;
        client.wait_until("held card preview", |s| s.hovered() == Some(card.object))?;
        std::thread::sleep(Duration::from_millis(250));
        client.screenshot("card")?;
        client.touch_move(1, x - 90., y)?;
        std::thread::sleep(Duration::from_millis(480));
        client.screenshot("reverse")?;
        client.touch_end(1, x - 90., y)?;
        let after = client.settled()?;
        ensure!(after.at("/armed") == s.at("/armed"));
        ensure!(after.cards_in("hand").any(|c| c.object == card.object));
        Ok(())
    });
}

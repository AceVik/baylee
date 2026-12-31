//! A walk through the lobby for somebody who watches: slow, with a drawn
//! pointer, from the painted home over an open table to two turns against
//! the house and back.
//!
//! It needs a local guest stack, named by its port, and is skipped without
//! one. The home's name, rank and tasks are laid out by hand, since a guest
//! has none; the tables, the waiting room and the game are the stack's.
//!
//! ```bash
//! BAYLEE_E2E_STACK_PORT=28786 cargo dev e2e lobby_tour
//! ```
//!
//! `BAYLEE_TOUR_WINDOW` (`2560x1440`), `BAYLEE_TOUR_SCALE` (`2` on a Retina
//! display) and `BAYLEE_TOUR_LANG` (`de`) change how it is shown.
use anyhow::{Context as _, ensure};
use baylee_client_e2e::{devctl::Devctl, player::question, prelude::*};
use serde_json::{Value, json};
use std::{
    io::{Read as _, Write as _},
    net::TcpStream,
    time::{Duration, Instant},
};

/// What the walk says in each language.
struct Words {
    evening: &'static str,
    beginners: &'static str,
    pairs: &'static str,
    said: [&'static str; 4],
    concede: &'static str,
    concede_again: &'static str,
}

const EN: Words = Words {
    evening: "The long evening",
    beginners: "Beginners welcome",
    pairs: "Two against two",
    said: [
        "Who has time for a long one tonight?",
        "Me! My commander wants out.",
        "My deck has only sixty cards. Nobody will notice.",
        "Good evening! I'll take the last chair.",
    ],
    concede: "Concede",
    concede_again: "Concede? Press again",
};
const DE: Words = Words {
    evening: "Der lange Abend",
    beginners: "Anfänger willkommen",
    pairs: "Zwei gegen zwei",
    said: [
        "Wer hat heute Zeit für eine lange Runde?",
        "Ich! Mein Commander will endlich raus.",
        "Mein Deck hat nur sechzig Karten. Das merkt doch keiner.",
        "Guten Abend! Ich nehme den letzten Platz.",
    ],
    concede: "Aufgeben",
    concede_again: "Aufgeben? Nochmal drücken",
};

fn asked(key: &str, otherwise: &str) -> String {
    std::env::var(key).unwrap_or_else(|_| otherwise.to_owned())
}

/// The gateway of the local stack, for the other guests at the tables.
#[derive(Clone, Copy)]
struct Stack(u16);

impl Stack {
    /// The local stack, once it has said that it takes guests and asks for
    /// no terms: never a gateway somebody plays on.
    fn find() -> Option<Self> {
        let Ok(port) = std::env::var("BAYLEE_E2E_STACK_PORT") else {
            eprintln!("skipped: BAYLEE_E2E_STACK_PORT names no local stack");
            return None;
        };
        let port = port.parse().expect("a port");
        let info = Devctl::new(port)
            .get("info", Duration::from_secs(5))
            .expect("the local stack answers");
        assert!(
            info["guests"] == true && info["auth_mode"] == "guests" && info["terms"].is_null(),
            "expected a private guest-only loopback stack without terms: {info}"
        );
        Some(Self(port))
    }

    fn post(self, route: &str, token: Option<&str>, body: &Value) -> Result<Value> {
        let body = body.to_string();
        let mut stream = TcpStream::connect(("127.0.0.1", self.0))?;
        stream.set_read_timeout(Some(Duration::from_secs(20)))?;
        let bearer = token.map_or(String::new(), |t| format!("Authorization: Bearer {t}\r\n"));
        write!(
            stream,
            "POST {route} HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Type: application/json\r\n\
             {bearer}Content-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        )?;
        let mut answer = String::new();
        stream.read_to_string(&mut answer)?;
        let (head, body) = answer.split_once("\r\n\r\n").context("no answer")?;
        let status = head.split_whitespace().nth(1).unwrap_or_default();
        ensure!(status.starts_with('2'), "{route}: {status} {body}");
        Ok(serde_json::from_str(body).unwrap_or(Value::Null))
    }
}

/// A guest who sits at a table before the walk begins.
struct Guest {
    stack: Stack,
    token: String,
    deck: Value,
}

impl Guest {
    /// Signs in with a deck of the showcase (`data/decks/showcase`).
    fn new(stack: Stack, name: &str, deck: &str, format: &str) -> Result<Self> {
        let session = stack.post("/auth/guest", None, &json!({"display_name": name}))?;
        let token = session["token"].as_str().context("no token")?.to_owned();
        let mut saved = json!({"name": "", "cards": [], "commanders": [], "format": format});
        let mut part = "cards";
        for line in deck.lines().map(str::trim) {
            if let Some(named) = line.strip_prefix("[deck:") {
                saved["name"] = named.trim_end_matches(']').into();
            } else if line.starts_with('[') {
                part = "commanders";
            } else if !line.is_empty() && !line.starts_with('#') {
                let card = line.split(" (").next().unwrap_or(line);
                saved[part]
                    .as_array_mut()
                    .context("a list")?
                    .push(card.into());
            }
        }
        let deck = stack.post("/decks", Some(&token), &saved)?["deck_id"].take();
        Ok(Self { stack, token, deck })
    }

    fn opens(&self, name: &str, seats: usize, password: &str) -> Result<String> {
        let room = json!({"deck_id": self.deck, "mode": "open", "seats": seats, "name": name,
            "password": password});
        let room = self.stack.post("/lobby/games", Some(&self.token), &room)?;
        Ok(room["game_id"].as_str().context("no table")?.to_owned())
    }

    fn joins(&self, table: &str) -> Result<()> {
        self.stack.post(
            &format!("/lobby/games/{table}/join"),
            Some(&self.token),
            &json!({"deck_id": self.deck}),
        )?;
        Ok(())
    }
}

macro_rules! showcase {
    ($name:literal) => {
        include_str!(concat!("../../../data/decks/showcase/", $name, ".txt"))
    };
}

/// Only delivery of the social frame is staged. The seat belongs to a
/// second real guest on this test's private stack.
fn invitation(size: Viewport, name: &str) {
    let Some(stack) = Stack::find() else { return };
    let origin = format!("http://127.0.0.1:{}", stack.0);
    let launch = baylee_client_e2e::stack::launch(&origin).viewport(size);
    e2e::run_with(launch, |client| {
        let host = Guest::new(stack, "Holly", showcase!("ring-lyra"), "freeform")?;
        let id = host.opens(name, 2, "")?;
        if size == Viewport::PHONE {
            client.devctl().post("shell", &json!({"input":"touch"}))?;
        }
        client.enter_as_a_guest("Willow")?;
        client.wait_until("the waiting table", |s| s.shows(name))?;
        let reply = client.devctl().post(
            "seed",
            &json!({
                "friends":1, "table_invitation":id
            }),
        )?;
        ensure!(reply["error"].is_null(), "{reply}");
        let join = |s: &Screen| {
            s.controls()
                .iter()
                .find(|c| c.press.starts_with("Button(") && c.press.ends_with(", 0)"))
                .map(|c| c.press.clone())
        };
        if size == Viewport::PHONE {
            // The compact notice opens the drawer. Accept this invitation
            // there, even if a different contact also has a request.
            let notice = client.wait_until("the compact invitation", |s| {
                s.at("/chat/invites/0/game") == id.as_str()
                    && s.controls().iter().any(|c| c.press.starts_with("Open("))
            })?;
            let invite = notice
                .at("/chat/invites/0/id")
                .as_str()
                .context("invitation id")?;
            client.tap(press_prefix("Open("))?;
            let accept = format!("AnswerInvite({invite:?}, true)");
            client.steady_control(&accept)?;
            client.tap(press(accept))?;
        } else {
            let notice = client.wait_until("the invitation and its Join button", |s| {
                s.at("/chat/invites/0/game") == id.as_str() && join(s).is_some()
            })?;
            client.click(press(join(&notice).context("Join")?))?;
        }
        client.wait_until("both guests seated and the invitation gone", |s| {
            s.shows(name)
                && s.control("Room(Ready(0, true))").is_some()
                && s.at("/chat/invites").as_array().is_some_and(Vec::is_empty)
        })?;
        client.screenshot("accepted")?;
        Ok(())
    });
}

#[test]
#[ignore = "opens a client window against a private stack: cargo dev e2e"]
fn table_invitation_from_a_notice_at_a_desk() {
    invitation(Viewport::new("desk", 1366, 768), "Birch");
}

#[test]
#[ignore = "opens a client window against a private stack: cargo dev e2e"]
fn table_invitation_from_a_notice_on_a_phone() {
    invitation(Viewport::PHONE, "Alder");
}

/// Three tables with people at them: one with a single chair left, where one
/// deck is not what it says it is, so its chair carries the warning. The
/// others play freely: a stack without a card catalog would warn of every
/// deck of a format it cannot look up.
fn people(stack: Stack, words: &Words) -> Result<Vec<Guest>> {
    let mira = Guest::new(stack, "Mira", showcase!("ring-lyra"), "freeform")?;
    let jonas = Guest::new(stack, "Jonas", showcase!("ring-tatyova"), "freeform")?;
    let juni = Guest::new(stack, "Juni", showcase!("duel-skies"), "commander")?;
    let toma = Guest::new(stack, "Toma", showcase!("duel-stompy"), "freeform")?;
    let selin = Guest::new(stack, "Selin", showcase!("ring-ryusei"), "commander")?;
    selin.opens(words.pairs, 4, "sesame")?;
    toma.opens(words.beginners, 2, "")?;
    let evening = mira.opens(words.evening, 4, "")?;
    jonas.joins(&evening)?;
    juni.joins(&evening)?;
    let people = vec![mira, jonas, juni, toma, selin];
    // A longer list to unfold, for a picture of it. A gateway lets few guests
    // in at once from one address, so these open more than one table each.
    let tables: usize = asked("BAYLEE_TOUR_TABLES", "3").parse()?;
    for n in 4..=tables {
        let host = &people[n % people.len()];
        host.opens(&format!("{} {n}", words.beginners), 2 + n % 3, "")?;
    }
    Ok(people)
}

/// How long the walk takes its time, as a share of what somebody watching
/// needs: a rehearsal is over sooner.
fn pace() -> f32 {
    asked("BAYLEE_TOUR_PACE", "1").parse().expect("a number")
}

fn rest(seconds: f32) {
    std::thread::sleep(Duration::from_secs_f32(seconds * pace()));
}

/// The client in the hands of somebody who takes their time.
struct Walk<'a> {
    client: &'a mut Client,
    began: Instant,
    pictures: bool,
}

impl Walk<'_> {
    /// Names a stop with the pace since the last one, and photographs it on
    /// a trial run.
    /// A window too large for this computer stalls: from the size it was given
    /// it goes down to the one of `BAYLEE_TOUR_SPARE`, once, at the start.
    fn spare(&mut self) -> Result<()> {
        let spare = asked("BAYLEE_TOUR_SPARE", "");
        let Some((wide, high)) = spare.split_once('x') else {
            return Ok(());
        };
        let pace = self.client.devctl().post("perf", &json!({"reset": true}))?;
        if pace["fps"].as_f64().is_some_and(|fps| fps < 40.0) {
            eprintln!("{} fps: on at {spare}", pace["fps"]);
            self.client
                .resize(Viewport::new("tour", wide.parse()?, high.parse()?))?;
        }
        Ok(())
    }

    fn stop(&mut self, name: &str) -> Result<()> {
        let pace = self.client.devctl().post("perf", &json!({"reset": true}))?;
        eprintln!(
            "{:6.1} {name}: {} fps, frames of {} ms",
            self.began.elapsed().as_secs_f32(),
            pace["fps"],
            pace["frame_ms"]
        );
        if self.pictures {
            self.client.screenshot(name)?;
        }
        Ok(())
    }

    fn glide(&self, (x, y): (f32, f32), ms: u32) -> Result<()> {
        self.client.devctl().post_within(
            "pointer/glide",
            &json!({"x": x, "y": y, "ms": f64::from(ms) * f64::from(pace())}),
            Duration::from_secs(20),
        )?;
        Ok(())
    }

    /// Moves the pointer onto a target.
    fn over(&self, target: impl Into<Target>) -> Result<()> {
        let at = self.client.locate(&target.into())?.centre();
        self.glide(at, 1100)
    }

    /// Moves the pointer onto a target, waits a moment and presses it.
    fn press(&self, target: impl Into<Target>) -> Result<()> {
        let target = target.into();
        self.over(target.clone())?;
        rest(0.7);
        self.client.click(target)
    }

    /// Play on the home: the box of cards and its plate are two rectangles of
    /// one press, so it is named by the first of them.
    fn take_up_play(&self) -> Result<()> {
        let screen = self.client.screen()?;
        let play = screen.control(HOME).context("the home shows no Play")?;
        let (x, y) = play.rect.centre();
        self.glide((x, y), 1100)?;
        rest(0.7);
        self.client.click(at(x, y))
    }

    /// Moves the pointer to a place given in shares of the window.
    fn aside(&self, x: f32, y: f32) -> Result<()> {
        let window = self.client.screen()?.window();
        self.glide((window.w * x, window.h * y), 1300)
    }

    fn until(&self, what: &str, holds: impl Fn(&Screen) -> bool) -> Result<Screen> {
        self.client
            .wait_for(what, Duration::from_secs(60), |s| s.at_rest() && holds(s))
    }
}

const HOME: &str = "Hub(Tab(Tables))";
/// The bell, which stands on Play's step and nowhere else.
const STEP: &str = "Play(House)";

/// From the front door to the painted home, as a guest of the stack.
fn come_in(walk: &Walk<'_>, words: &Words) -> Result<()> {
    let client = &walk.client;
    for step in [
        "Front(WithoutAccount)",
        "Front(StackGateway { save: false })",
        "Front(GuestFace)",
    ] {
        client.wait_until(step, |s| s.at_rest() && s.control(step).is_some())?;
        client.click(press(step))?;
    }
    client.wait_until("the guest form", |s| {
        s.at_rest() && s.control("Shared(Focus(GuestName))").is_some()
    })?;
    client.type_text("Wanderer")?;
    client.click(press("Front(Submit)"))?;
    client.devctl().post(
        "seed",
        &json!({"home": {"name": "Wanderer", "rank": "Gold II · 1712", "tables": 3,
            "tasks": "new", "news": "Tatyova's Tides"},
            "me": "Wanderer", "said": [["Mira", words.said[0]], ["Jonas", words.said[1]],
            ["Juni", words.said[2]], ["Wanderer", words.said[3]]]}),
    )?;
    walk.until("the home", |s| {
        s.flag("/account/gateway_authenticated")
            && !s.flag("/account/entrance_active")
            && !s.flag("/account/journey_active")
            && s.control(HOME).is_some()
    })?;
    Ok(())
}

/// The home at rest, and each thing on its table under the pointer.
fn look_around(walk: &mut Walk<'_>) -> Result<()> {
    walk.aside(0.5, 0.35)?;
    // Arriving is not counted, and a few seconds say whether the size is right.
    walk.client.devctl().post("perf", &json!({"reset": true}))?;
    rest(3.0);
    walk.spare()?;
    rest(7.0);
    walk.stop("home")?;
    // Named by where they lie in the master picture (`places.json`), since a
    // place a guest cannot enter has no control to be named by.
    for (name, x, y) in [
        ("ranked", 0.375, 0.865),
        ("adventure", 0.24, 0.93),
        ("profile", 0.53, 0.94),
        ("play", 0.51, 0.80),
        ("tower", 0.688, 0.80),
        ("tasks", 0.767, 0.88),
    ] {
        walk.aside(x, y)?;
        rest(4.5);
        walk.stop(name)?;
    }
    Ok(())
}

/// Play's step with the open tables, folded and unfolded to all of them.
fn the_tables(walk: &mut Walk<'_>) -> Result<()> {
    walk.take_up_play()?;
    walk.until("Play's step", |s| s.control(STEP).is_some())?;
    rest(5.0);
    walk.stop("step")?;
    for thing in ["Play(CreateTable)", "Play(House)", "Play(Join(0))"] {
        if walk.client.screen()?.control(thing).is_some() {
            walk.over(press(thing))?;
            rest(2.5);
        }
    }
    walk.stop("step-row")?;
    walk.client.press("Escape")?;
    walk.until("the home again", |s| s.control(STEP).is_none())?;
    rest(5.0);
    walk.take_up_play()?;
    walk.until("Play's step", |s| s.control(STEP).is_some())?;
    rest(1.5);
    walk.press(press("Play(AllTables)"))?;
    walk.until("every table", |s| {
        s.control("Play(Sort(OpenSeats))").is_some()
    })?;
    rest(6.0);
    walk.stop("tables")
}

/// The table with one chair left: its seats, the warning, a line of chat.
fn the_waiting_room(walk: &mut Walk<'_>, words: &Words) -> Result<()> {
    let screen = walk.client.screen()?;
    let row = screen.locate(&text(words.evening))?;
    let join = screen
        .controls()
        .iter()
        .filter(|c| c.press.starts_with("Play(Join("))
        .min_by(|a, b| {
            let away = |c: &baylee_client_e2e::Control| (c.rect.centre().1 - row.centre().1).abs();
            away(a).total_cmp(&away(b))
        })
        .context("no table to join")?
        .press
        .clone();
    walk.press(press(join))?;
    walk.until("the waiting room", |s| {
        s.controls()
            .iter()
            .any(|c| c.press.starts_with("Room(LeaveTable("))
    })?;
    rest(6.0);
    walk.stop("room")?;
    for seat in 1..4 {
        let seat = format!("Room(Inspect({seat}))");
        if walk.client.screen()?.control(&seat).is_some() {
            walk.over(press(seat))?;
            rest(2.5);
        }
    }
    walk.stop("room-warning")?;
    let chat = press("Header(Chat)");
    if walk.client.locate(&chat).is_ok() {
        walk.press(chat.clone())?;
        rest(1.5);
        walk.press(press("Tab(Fixed(Global))"))?;
        rest(0.5);
        // The first press on a window just opened can go to the window itself.
        if walk.client.screen()?.at("/chat/tab") != "global" {
            walk.client.click(press("Tab(Fixed(Global))"))?;
        }
        walk.until("the lobby's conversation", |s| {
            s.at("/chat/tab") == "global"
        })?;
        rest(6.0);
        walk.stop("room-chat")?;
        walk.press(chat)?;
        rest(1.0);
    }
    let leave = |s: &Screen| {
        s.controls()
            .iter()
            .find(|c| c.press.starts_with("Room(LeaveTable("))
            .map(|c| c.press.clone())
    };
    let standing = leave(&walk.client.screen()?).context("no way to leave the table")?;
    walk.press(press(standing))?;
    walk.until("the tables again", |s| leave(s).is_none())?;
    rest(2.0);
    Ok(())
}

/// The house, two turns of a game, and the way out of it.
fn against_the_house(walk: &mut Walk<'_>, words: &Words) -> Result<()> {
    back_to_the_home(walk)?;
    walk.take_up_play()?;
    walk.until("Play's step", |s| s.control("Play(House)").is_some())?;
    rest(1.0);
    walk.press(press("Play(House)"))?;
    walk.until("the house's page", |s| {
        s.control("Play(PlayHouse)").is_some()
    })?;
    rest(4.0);
    walk.stop("house")?;
    // A guest without a deck is offered three of the house.
    let offered = |s: &Screen| s.control("Decks(AddAndUse(1))").is_some();
    if offered(&walk.client.screen()?) {
        walk.press(press("Decks(AddAndUse(1))"))?;
        walk.until("the chosen deck", |s| !offered(s))?;
        rest(3.0);
        walk.stop("house-deck")?;
    }
    walk.press(press("Play(PlayHouse)"))?;
    walk.client
        .wait_for("the opening hand", Duration::from_secs(90), |s| {
            s.in_duel() && s.at_rest() && s.cards_in("hand").next().is_some()
        })?;
    rest(5.0);
    walk.stop("opening-hand")?;
    walk.client.press("K")?;
    two_turns(walk)?;
    walk.stop("game")?;
    rest(3.0);
    walk.press(text("\u{f0c9}"))?;
    walk.client
        .wait_until("the game's menu", |s| s.shows(words.concede))?;
    rest(1.0);
    walk.press(text(words.concede))?;
    walk.client
        .wait_until("the question", |s| s.shows(words.concede_again))?;
    walk.press(text(words.concede_again))?;
    walk.until("the result", |s| s.control("End(Leave)").is_some())?;
    rest(4.0);
    walk.stop("result")?;
    walk.press(press("End(Leave)"))?;
    walk.until("the lobby", |s| s.at("/phase") == "Closed")?;
    Ok(())
}

/// Plays lands and what they pay for, at the pace of a person, until the
/// third turn begins or the time for it is up.
fn two_turns(walk: &Walk<'_>) -> Result<()> {
    let began = Instant::now();
    let (mut last, mut tries) = (String::new(), 0);
    while began.elapsed() < Duration::from_secs(75) {
        let screen = walk.client.screen()?;
        if screen.at("/view/turn").as_u64().unwrap_or(0) > 2 {
            return Ok(());
        }
        let Some((kind, of)) = question(&screen) else {
            rest(0.2);
            continue;
        };
        let mark = format!(
            "{kind} {} {}",
            screen.at("/view/seq"),
            screen.at("/view/step")
        );
        tries = if mark == last { tries + 1 } else { 0 };
        last = mark;
        let mine = screen.at("/view/active") == screen.at("/view/seat");
        let playable = |kind: &str| -> Vec<u64> {
            of["legal"][kind]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(Value::as_u64)
                .collect()
        };
        let may = [playable("lands"), playable("castable")].concat();
        let card = screen
            .cards_in("hand")
            .find(|card| may.contains(&card.object))
            .map(|card| card.rect.centre());
        match (kind, card) {
            ("Priority", Some(at)) if mine && tries < 2 => {
                walk.glide(at, 900)?;
                rest(1.2);
                walk.client.press("Enter")?;
                rest(1.8);
            }
            ("ChooseAttackers", _) if tries == 0 => walk.client.press("W")?,
            ("Mulligan", _) => walk.client.press("K")?,
            _ if tries % 3 == 2 => walk.client.press("Enter")?,
            _ => walk.client.press("Space")?,
        }
        rest(0.9);
    }
    Ok(())
}

/// The shell's own panels over the painting, for the pictures of a trial run:
/// the settings, the friends, a conversation and the menu of the gateway.
fn the_panels(walk: &mut Walk<'_>) -> Result<()> {
    for (name, way) in [
        ("settings", "Settings(OpenSettings)"),
        ("friends", "Header(Friends)"),
        ("chat", "Header(Chat)"),
        ("menu", "Header(Gateway)"),
    ] {
        walk.press(press(way))?;
        rest(2.0);
        walk.stop(name)?;
        match name {
            // The conversation stays under Escape; its own button shuts it.
            "chat" => walk.press(press(way))?,
            "settings" => walk.press(press("Settings(CloseSettings)"))?,
            _ => walk.client.press("Escape")?,
        }
        rest(1.0);
        back_to_the_home(walk)?;
    }
    Ok(())
}

/// Back to the painted home from wherever the lobby stands.
fn back_to_the_home(walk: &Walk<'_>) -> Result<()> {
    for _ in 0..4 {
        // The view of a game that is over stays; its phase says that it is.
        let screen = walk.until("the lobby", |s| s.at("/phase") == "Closed")?;
        let step = screen.control(STEP).is_some();
        if screen.control(HOME).is_some() && !step {
            return Ok(());
        }
        walk.client.press("Escape")?;
        rest(1.5);
    }
    bail!("Escape does not lead back to the home")
}

#[test]
#[ignore = "opens a client window and needs a local stack: cargo dev e2e"]
fn lobby_tour() {
    let Some(stack) = Stack::find() else { return };
    let words = if asked("BAYLEE_TOUR_LANG", "en") == "de" {
        &DE
    } else {
        &EN
    };
    let guests = people(stack, words).expect("the other guests sit down");
    let size = asked("BAYLEE_TOUR_WINDOW", "1920x1080");
    let (wide, high) = size.split_once('x').expect("a size like 1920x1080");
    let origin = format!("http://127.0.0.1:{}", stack.0);
    let mut launch = Launch::new()
        .viewport(Viewport::new(
            "tour",
            wide.parse().expect("a width"),
            high.parse().expect("a height"),
        ))
        .lang(&asked("BAYLEE_TOUR_LANG", "en"))
        .setting("gateways", json!([origin]))
        .env("BAYLEE_DEV_SCALE", &asked("BAYLEE_TOUR_SCALE", "1"))
        .env("BAYLEE_GATEWAY", &origin)
        .env("BAYLEE_DEV_WORLD_GATEWAY", &origin)
        .env("BAYLEE_CENTRAL_DEV_ENDPOINT", "http://127.0.0.1:9")
        .env("BAYLEE_KEY_STORE", "off");
    // Card pictures of an earlier walk, so that this one does not wait for them.
    if let Ok(cache) = std::env::var("BAYLEE_TOUR_CACHE") {
        launch = launch.env("XDG_CACHE_HOME", &cache);
    }
    e2e::run_with(launch, |client| {
        client.devctl().post("pointer/draw", &json!({"on": true}))?;
        let mut walk = Walk {
            client,
            began: Instant::now(),
            pictures: std::env::var_os("BAYLEE_TOUR_PICTURES").is_some(),
        };
        come_in(&walk, words)?;
        look_around(&mut walk)?;
        the_tables(&mut walk)?;
        the_waiting_room(&mut walk, words)?;
        if walk.pictures {
            back_to_the_home(&walk)?;
            the_panels(&mut walk)?;
        }
        against_the_house(&mut walk, words)?;
        back_to_the_home(&walk)?;
        walk.aside(0.5, 0.35)?;
        rest(8.0);
        walk.stop("home-again")?;
        Ok(())
    });
    drop(guests);
}

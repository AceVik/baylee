//! What a finger has to hit and an eye has to read, measured in points on the
//! glass: every place of the lobby and of the table on a phone, a tablet and
//! a desktop, each with a picture. The canvas a phone draws in is larger than
//! its glass, so a length in the interface's own units proves nothing here.
//!
//! `BAYLEE_E2E_SIZES=report` writes what is too small beside the pictures and
//! lets the test pass, for a look before a change.
use anyhow::Context as _;
use baylee_client_e2e::prelude::*;
use serde_json::{Value, json};
use std::{fmt::Write as _, time::Duration};

/// A phone as the design tools size it, a longer one, and the floor and a
/// common size of what is not a phone.
const PHONES: [Viewport; 2] = [Viewport::PHONE, Viewport::new("phone-long", 915, 412)];
const OTHERS: [Viewport; 2] = [Viewport::new("tablet", 1180, 820), Viewport::LAPTOP];

/// The least side of what a finger presses, in points.
const TARGET: f32 = 44.0;
/// The least size of letters, in points.
const LETTERS: f32 = 11.0;

/// What is too small on the screens seen so far.
#[derive(Default)]
struct Found(String);

/// Taps the step of the turn, which only a phone's bar has.
fn step(client: &mut Client) -> Result<()> {
    client.resize(PHONES[0])?;
    client.tap(text("Dein Zug"))?;
    Ok(())
}

impl Found {
    /// A picture of the place at every size, and what is too small on it.
    /// Only a phone is held to the sizes; the others are for the eye.
    fn look(&mut self, client: &mut Client, place: &str) -> Result<()> {
        let views: Vec<_> = PHONES.into_iter().chain(OTHERS).collect();
        self.look_at(client, place, &views)
    }

    fn look_at(&mut self, client: &mut Client, place: &str, views: &[Viewport]) -> Result<()> {
        for &view in views {
            if under_a_mouse() && PHONES.contains(&view) {
                continue;
            }
            client.resize(view)?;
            client.screenshot(&format!("{place}-{}", view.name))?;
            if PHONES.contains(&view) {
                self.measure(&client.screen()?, place, view);
            }
        }
        client.resize(between())?;
        Ok(())
    }

    fn measure(&mut self, screen: &Screen, place: &str, view: Viewport) {
        let mut seen = Vec::new();
        for (index, node) in screen.nodes().iter().enumerate() {
            let inside = screen.window().contains(&node.rect, 1.0);
            if node.hidden || node.rect.is_empty() || !inside {
                continue;
            }
            if screen.clipped_by(index).is_some() {
                continue;
            }
            let (Some(font), Some(text)) = (node.font, &node.text) else {
                continue;
            };
            if font < LETTERS - 0.05
                && text.chars().any(char::is_alphanumeric)
                && !a_portraits_initial(text)
                && !on_a_card(screen, index)
            {
                let text: String = text.chars().take(40).collect();
                seen.push(format!("letters {font:.1}: {text:?}"));
            }
        }
        for control in screen.controls() {
            let rect = control.rect;
            if rect.is_empty() || !screen.window().contains(&rect, 1.0) {
                continue;
            }
            // A scroll box that shows half of it can show the whole.
            let away = screen.nodes().iter().enumerate().any(|(index, node)| {
                node.rect == rect && (node.hidden || screen.clipped_by(index).is_some())
            });
            // A row's picture that does what its whole row does.
            let within = screen.controls().iter().any(|row| {
                row.press == control.press
                    && row.rect != rect
                    && row.rect.contains(&rect, 1.0)
                    && row.rect.w.min(row.rect.h) >= TARGET - 0.5
            });
            if !away && !within && rect.w.min(rect.h) < TARGET - 0.5 {
                seen.push(format!("target {rect}: {}", control.press));
            }
        }
        seen.sort();
        seen.dedup();
        for line in seen {
            let _ = writeln!(self.0, "{place} at {}: {line}", view.name);
        }
    }

    /// Everything found, in a file beside the pictures; a failure unless only
    /// a report was asked for.
    fn told(self, client: &Client) -> Result<()> {
        let file = client.dir().join("too-small.txt");
        std::fs::write(&file, &self.0)?;
        let count = self.0.lines().count();
        eprintln!("{count} too small: {}", file.display());
        let report = std::env::var("BAYLEE_E2E_SIZES").is_ok_and(|asked| asked == "report");
        ensure!(
            report || count == 0,
            "too small for a finger or an eye:\n{}",
            self.0
        );
        Ok(())
    }
}

/// Whether a node is part of a card's face: its letters are as large as the
/// card, and a card is read in the reader.
fn on_a_card(screen: &Screen, index: usize) -> bool {
    let mut at = screen.nodes()[index].parent;
    while let Some(parent) = at {
        let node = &screen.nodes()[parent];
        if node.rect.h > 0.0 && (node.rect.w / node.rect.h - 63.0 / 88.0).abs() < 0.02 {
            return true;
        }
        at = node.parent;
    }
    false
}

/// `BAYLEE_E2E_SIZES=mouse`: the same places at the desktop's sizes under a
/// mouse, for the eye alone, to be compared with another client's.
fn under_a_mouse() -> bool {
    std::env::var("BAYLEE_E2E_SIZES").is_ok_and(|v| v == "mouse")
}

/// The size a walk goes on at between its pictures.
fn between() -> Viewport {
    if under_a_mouse() {
        OTHERS[1]
    } else {
        PHONES[0]
    }
}

fn hands(client: &Client) -> Result<()> {
    let input = if under_a_mouse() { "pointer" } else { "touch" };
    stage(client, &json!({"input": input}))
}

/// One letter alone stands in a frame for a picture; the name is beside it.
fn a_portraits_initial(text: &str) -> bool {
    let mut letters = text.trim().chars();
    letters.next().is_some_and(char::is_alphabetic) && letters.next().is_none()
}

/// The cover's own words and its one button at a finger's sizes. The plates
/// of its line-up are smaller: a stage of eight seats is fitted whole.
fn cover_is_readable(screen: &Screen, words: &[&str]) -> Result<()> {
    for word in words {
        let node = screen
            .nodes()
            .iter()
            .find(|n| {
                n.text
                    .as_ref()
                    .is_some_and(|t| t.replace(' ', "").starts_with(word))
            })
            .with_context(|| format!("no {word:?} on the cover"))?;
        let font = node.font.context("a word without a size")?;
        ensure!(font >= LETTERS - 0.05, "{word:?} at {font:.1} points");
        if *word == "ZurLobby" {
            let button = node.parent.map(|at| screen.nodes()[at].rect);
            let button = button.context("the way back is no button")?;
            ensure!(button.h >= TARGET - 0.5, "the way back at {button}");
        }
    }
    Ok(())
}

fn stage(client: &Client, what: &Value) -> Result<()> {
    client.devctl().post("shell", what)?;
    client.settled()?;
    Ok(())
}

fn launch() -> Launch {
    Launch::new()
        .viewport(Viewport::PHONE)
        .lang("de")
        .preference("reduce_motion", true.into())
}

/// Presses a control by mouse, scrolled to where a sheet hides it, or the
/// first drawn where several do the same: these walks are about what stands
/// there, `mobile_touch` is about the finger.
fn go(client: &Client, action: &str) -> Result<()> {
    client.wait_until(action, |s| s.control(action).is_some())?;
    client.settled()?;
    if client.click(press(action)).is_err() {
        client.click_first(action)?;
    }
    // A finger leaves no pointer behind to open the next control's help.
    client.hover(at(2.0, 2.0))?;
    client.settled()?;
    Ok(())
}

#[test]
#[ignore = "photographs and measures the lobby's places without an account"]
fn offline_places() {
    e2e::run_with(launch(), |client| {
        let mut found = Found::default();
        hands(client)?;
        found.look(client, "door")?;
        go(client, "Front(PlayOffline)")?;
        client.wait_until("the offline lobby", |s| s.flag("/account/offline"))?;
        client.settled()?;
        found.look(client, "play")?;
        client.open_the_tables()?;
        go(client, "Play(CreateTable)")?;
        found.look(client, "create")?;
        go(client, "Play(Players(4))")?;
        go(client, "Play(Open)")?;
        client.wait_until("four chairs", |s| s.control("Room(Inspect(3))").is_some())?;
        client.settled()?;
        found.look(client, "room")?;
        // On its picture: under a phone's middle of a seat stands its life.
        let seat = client.locate(&press("Room(Inspect(1))"))?;
        client.click(at(seat.x + 24.0, seat.centre().1))?;
        client.wait_until("the seat's sheet", |s| {
            s.control("Room(CloseDetail)").is_some()
        })?;
        client.settled()?;
        found.look(client, "seat")?;
        go(client, "Room(CloseDetail)")?;
        go(client, "Room(Inspect(1))")?;
        found.look(client, "start")?;
        found.told(client)
    });
}

#[test]
#[ignore = "photographs and measures the deck editor"]
fn deck_places() {
    e2e::run_with(launch(), |client| {
        let mut found = Found::default();
        hands(client)?;
        go(client, "Front(PlayOffline)")?;
        client.wait_until("the offline lobby", |s| s.flag("/account/offline"))?;
        go(client, "Header(Nav(1))")?;
        client.wait_until("the decks", |s| s.control("Decks(NewDeck)").is_some())?;
        client.settled()?;
        found.look(client, "decks")?;
        go(client, "Decks(NewDeck)")?;
        let pool = client.wait_until("pictures of the pool", |s| {
            s.controls()
                .iter()
                .any(|c| c.press.starts_with("Build(Inspect("))
        })?;
        client.settled()?;
        found.look(client, "builder")?;
        if !under_a_mouse() {
            // The phone's own menu: a wider header has these side by side.
            client.resize(PHONES[0])?;
            go(client, "Build(ToggleMoreMenu)")?;
            client.screen()?.expect_shows("Importieren")?;
            found.look_at(client, "builder-menu", &PHONES)?;
            client.click(press("Build(CloseMenu)"))?;
        }
        let card = pool
            .controls()
            .iter()
            .filter(|c| c.press.starts_with("Build(Inspect("))
            // The list keeps rows ready below its foot; take one in sight.
            .filter(|c| pool.window().contains(&c.rect, 0.0))
            .map(|c| c.press.clone())
            .next()
            .context("no card in the pool")?;
        // The names of the player's language arrive while the pool stands,
        // and a list drawn anew under the finger takes the press with it.
        for _ in 0..3 {
            if !client.screen()?.shows("Ins Sideboard") {
                go(client, &card)?;
            }
        }
        client.screen()?.expect_shows("Ins Sideboard")?;
        found.look(client, "card")?;
        found.told(client)
    });
}

#[test]
#[ignore = "photographs and measures every page of the settings"]
fn settings_places() {
    e2e::run_with(launch(), |client| {
        let mut found = Found::default();
        hands(client)?;
        go(client, "Front(PlayOffline)")?;
        client.wait_until("the offline lobby", |s| s.flag("/account/offline"))?;
        go(client, "Settings(OpenSettings)")?;
        found.look(client, "settings")?;
        let sections: Vec<String> = client
            .screen()?
            .controls()
            .iter()
            .filter(|c| c.press.starts_with("Settings(Section("))
            .map(|c| c.press.clone())
            .collect();
        for section in sections {
            go(client, &section)?;
            let name = section
                .trim_start_matches("Settings(Section(")
                .trim_end_matches(')')
                .to_lowercase();
            found.look(client, &format!("settings-{name}"))?;
        }
        found.told(client)
    });
}

#[test]
#[ignore = "photographs and measures the places of an account, all of them made up"]
fn account_places() {
    let fixture = launch().env("BAYLEE_E2E_RANKED_FIXTURE", "1");
    e2e::run_with(fixture, |client| {
        let mut found = Found::default();
        hands(client)?;
        stage(client, &json!({"ranked_lobby": true}))?;
        found.look(client, "home")?;
        client
            .devctl()
            .post("seed", &json!({"arrival_preview": "ranked_1v1"}))?;
        // It never comes to rest.
        std::thread::sleep(Duration::from_millis(1200));
        client.screenshot(&format!("arrival-{}", between().name))?;
        if !under_a_mouse() {
            let screen = client.screen()?;
            for node in screen.nodes() {
                if let (Some(font), Some(text)) = (node.font, &node.text)
                    && font < LETTERS - 0.05
                {
                    eprintln!("the line-up: {font:.1} points {text:?}");
                }
            }
            cover_is_readable(&screen, &["ZurLobby", "EinTisch", "VS", "RANGLISTENSPIEL"])?;
        }
        client
            .devctl()
            .post("seed", &json!({"arrival_preview": "clear"}))?;
        client.settled()?;
        client.devctl().post("seed", &json!({"profile": "own"}))?;
        client.settled()?;
        found.look(client, "book")?;
        client.devctl().post("seed", &json!({"profile": "clear"}))?;
        stage(client, &json!({"hosted_room": "eight"}))?;
        found.look(client, "room-eight")?;
        stage(client, &json!({"hosted_room": "two"}))?;
        found.look(client, "room-two")?;
        stage(client, &json!({"ban_lists": true}))?;
        found.look(client, "bans")?;
        found.told(client)
    });
}

#[test]
#[ignore = "photographs and measures the chat of a made-up session"]
fn chat_places() {
    e2e::run_with(launch(), |client| {
        let mut found = Found::default();
        hands(client)?;
        go(client, "Front(PlayOffline)")?;
        client.wait_until("the offline lobby", |s| s.flag("/account/offline"))?;
        client
            .devctl()
            .post("seed", &json!({"chat_preview": true}))?;
        go(client, "Header(Chat)")?;
        client.wait_until("the first notice", |s| s.control("GotIt").is_some())?;
        found.look(client, "chat-notice")?;
        go(client, "GotIt")?;
        go(client, "Tab(Fixed(Global))")?;
        found.look(client, "chat")?;
        go(client, "Gear")?;
        found.look(client, "chat-channels")?;
        go(client, "FilterDone")?;
        go(client, "Header(Friends)")?;
        found.look(client, "friends")?;
        found.told(client)
    });
}

/// The cover as it stands on a real way to a table: the canvas under it can
/// change from the lobby's to the table's.
#[test]
#[ignore = "photographs and measures the cover over an opening table"]
fn on_the_way_to_a_table() {
    e2e::run_with(launch(), |client| {
        hands(client)?;
        go(client, "Front(PlayOffline)")?;
        client.wait_until("the offline lobby", |s| s.flag("/account/offline"))?;
        client.open_the_tables()?;
        go(client, "Play(CreateTable)")?;
        go(client, "Play(Open)")?;
        client.wait_until("the room", |s| s.control("Room(StartRoom(0))").is_some())?;
        client.settled()?;
        client.click(press("Room(StartRoom(0))"))?;
        client.wait_until("the table opening", |s| s.at("/phase") == "Opening")?;
        std::thread::sleep(Duration::from_millis(1200));
        client.screenshot("cover-phone")?;
        let screen = client.screen()?;
        ensure!(
            screen.at("/phase") == "Opening",
            "the table opened too soon"
        );
        // The table is drawn under it already, and measured on its own.
        cover_is_readable(&screen, &["ZurLobby", "EinTisch", "FFA"])
    });
}

#[test]
#[ignore = "photographs and measures a turn at the table"]
fn table_places() {
    let board = "0:Swamp;0:Swamp;0:Mountain;0:Mountain;0:Forest;0:Forest;0:Island;\
                 0:Wirewood Symbiote;0:Llanowar Elves;1:Llanowar Elves;1:Forest";
    let hand = "0:Dismember;0:Sprouting Thrinax;0:Lightning Bolt;0:Unsummon;0:Brainstorm;\
                0:Island;0:Forest";
    let launch = launch()
        .env("BAYLEE_DEV_SEED", "4242")
        .env("BAYLEE_DEV_SEAT_BOARD", board)
        .env("BAYLEE_DEV_SEAT_HAND", hand);
    e2e::run_with(launch, |client| {
        let mut found = Found::default();
        hands(client)?;
        go(client, "Front(PlayOffline)")?;
        client.wait_until("the offline lobby", |s| s.flag("/account/offline"))?;
        client.sit_down_with_the_house()?;
        found.look(client, "mulligan")?;
        client.press("K")?;
        client.wait_for("the first question", Duration::from_secs(60), |s| {
            s.at_rest() && !s.at("/interaction/pending/Priority").is_null()
        })?;
        client.settled()?;
        found.look(client, "priority")?;
        step(client)?;
        client.settled()?;
        found.look_at(client, "steps", &PHONES)?;
        step(client)?;
        client.settled()?;
        client.press("G")?;
        client.settled()?;
        found.look_at(client, "piles", &PHONES)?;
        // The first leaves the search, the second the sheet.
        client.press("Escape")?;
        client.press("Escape")?;
        client.settled()?;
        client.resize(PHONES[0])?;
        client.tap(press("ToggleLog"))?;
        client.settled()?;
        found.look_at(client, "log", &PHONES)?;
        client.resize(PHONES[0])?;
        client.tap(press("ToggleLog"))?;
        client.settled()?;
        client.tap(press("ToggleGameMenu"))?;
        client.settled()?;
        found.look(client, "menu")?;
        client.press("Escape")?;
        client.settled()?;
        client.press("Escape")?;
        client.settled()?;
        // The hand peeks: the first tap opens it, the next arms the card.
        client.tap(in_hand("Lightning Bolt"))?;
        client.settled()?;
        found.look(client, "hand")?;
        client.tap(in_hand("Lightning Bolt"))?;
        client.settled()?;
        found.look(client, "bolt")?;
        client.press("Escape")?;
        client.settled()?;
        go(client, "ToggleGameMenu")?;
        go(client, "Settings")?;
        found.look(client, "settings-over-table")?;
        client.press("Escape")?;
        client.settled()?;
        go(client, "ToggleGameMenu")?;
        go(client, "Report")?;
        found.look(client, "report-over-table")?;
        found.told(client)
    });
}

/// The table that breaks first: four players with twenty permanents each, on
/// a phone. Every state a turn goes through has its picture.
#[test]
#[ignore = "photographs and measures a full table of four"]
fn full_table_of_four() {
    let lands = ["Forest", "Island", "Mountain", "Swamp"];
    let others = [
        "Llanowar Elves",
        "Wirewood Symbiote",
        "Grizzly Bears",
        "Serra Angel",
        "Shivan Dragon",
        "Birds of Paradise",
        "Air Elemental",
        "Hill Giant",
        "Sol Ring",
        "Mind Stone",
        "Glorious Anthem",
        "Pearl Medallion",
    ];
    let mut board = Vec::new();
    for seat in 0..4 {
        for land in lands {
            board.push(format!("{seat}:{land}"));
            board.push(format!("{seat}:{land}"));
        }
        for other in others {
            board.push(format!("{seat}:{other}"));
        }
    }
    let hand = "0:Dismember;0:Sprouting Thrinax;0:Lightning Bolt;0:Unsummon;0:Brainstorm;\
                0:Island;0:Forest";
    let launch = launch()
        .env("BAYLEE_DEV_SEED", "4242")
        .env("BAYLEE_DEV_SEAT_BOARD", &board.join(";"))
        .env("BAYLEE_DEV_SEAT_HAND", hand);
    e2e::run_with(launch, |client| {
        let mut found = Found::default();
        hands(client)?;
        client.play_local_table(4)?;
        client.wait_for("the first question", Duration::from_secs(90), |s| {
            s.at_rest() && !s.at("/interaction/pending/Priority").is_null()
        })?;
        client.settled()?;
        found.look_at(client, "four-priority", &PHONES)?;
        step(client)?;
        client.settled()?;
        found.look_at(client, "four-steps", &PHONES)?;
        step(client)?;
        client.settled()?;
        client.tap(press("ToggleGameMenu"))?;
        client.settled()?;
        found.look_at(client, "four-menu", &PHONES)?;
        client.tap(press("ToggleGameMenu"))?;
        client.settled()?;
        client.tap(in_hand("Lightning Bolt"))?;
        client.settled()?;
        found.look_at(client, "four-hand", &PHONES)?;
        client.tap(in_hand("Lightning Bolt"))?;
        client.settled()?;
        found.look_at(client, "four-bolt", &PHONES)?;
        client.press("Escape")?;
        client.settled()?;
        // A name in the column shows its board, my own brings mine back.
        client.tap(text("Solide 1"))?;
        client.settled()?;
        found.look_at(client, "four-visit", &PHONES)?;
        client.tap(text("Du"))?;
        client.settled()?;
        // A spell of my own on the stack, over a full board.
        client.tap(in_hand("Brainstorm"))?;
        client.settled()?;
        client.tap(in_hand("Brainstorm"))?;
        client.settled()?;
        client.tap(text("Bezahlen"))?;
        client.settled()?;
        found.look_at(client, "four-stack", &PHONES)?;
        // Given up, and staying to watch the three that play on.
        client.tap(press("ToggleGameMenu"))?;
        client.settled()?;
        client.tap(press("Concede"))?;
        client.settled()?;
        client.tap(press("Concede"))?;
        client.wait_until("the invitation to watch", |s| {
            s.control("KeepWatching").is_some()
        })?;
        client.settled()?;
        found.look_at(client, "four-lost", &PHONES)?;
        client.tap(press("KeepWatching"))?;
        client.settled()?;
        found.look_at(client, "four-watching", &PHONES)?;
        found.told(client)
    });
}

//! What a finger has to hit and an eye has to read, measured in points on the
//! glass: every place of the lobby and of the table on a phone, a tablet and
//! a desktop, each with a picture. The canvas a phone draws in is larger than
//! its glass, so a length in the interface's own units proves nothing here.
//!
//! `BAYLEE_E2E_SIZES=report` writes what is too small beside the pictures and
//! lets the test pass, for a look before a change.
use anyhow::Context as _;
use baylee_client_e2e::{
    prelude::*,
    screen::{Node, Target},
};
use serde_json::{Value, json};
use std::{fmt::Write as _, time::Duration};

/// A phone as the design tools size it, a longer one, and the floor and a
/// common size of what is not a phone.
const PHONES: [Viewport; 2] = [Viewport::PHONE, Viewport::new("phone-long", 915, 412)];
const OTHERS: [Viewport; 2] = [Viewport::new("tablet", 1180, 820), Viewport::LAPTOP];
/// What a desk is compared at with another client.
const DESKS: [Viewport; 2] = [Viewport::LAPTOP, Viewport::FULL_HD];

/// What a finger takes across, in points, and the least it is left with
/// where controls stand close: a phone draws them smaller, and the area that
/// answers reaches beyond the drawing up to half way to the next one.
const TARGET: f32 = 44.0;
const LEAST: f32 = 36.0;
/// How high a phone draws a control with one line on it, at most. A second
/// number beside the touched one, so that it does not grow again: on glass
/// [`DRAWN_ON`] points high, for a larger phone draws its canvas larger.
const DRAWN: f32 = 40.0;
const DRAWN_ON: f32 = 390.0;
/// Past this a control is a picture or a panel, and not a button.
const BUTTON: f32 = 60.0;
/// The least size of letters, in points.
const LETTERS: f32 = 11.0;

/// What is too small on the screens seen so far, and how large the table's
/// cards were on them.
#[derive(Default)]
struct Found {
    small: String,
    cards: String,
}

/// Taps the step of the turn, which only a phone's bar has: the lowest of
/// the places that name it.
fn step(client: &mut Client) -> Result<()> {
    if under_a_mouse() {
        return Ok(());
    }
    client.resize(PHONES[0])?;
    let screen = client.screen()?;
    let named = screen.nodes().iter().filter(|node| {
        !node.hidden
            && !node.rect.is_empty()
            && screen.window().contains(&node.rect, 1.0)
            && node.text.as_deref() == Some("Haupt 1")
    });
    let lowest = named.max_by(|a, b| a.rect.y.total_cmp(&b.rect.y));
    let place = lowest.context("the step on the bar")?.rect;
    poke(client, at(place.x + place.w * 0.5, place.y + place.h * 0.5))?;
    Ok(())
}

/// How much of `rect` and round it a finger presses it by, along each axis:
/// its own length, or a finger's up to half the way to the next control.
fn touched(rect: Rect, others: &[Rect], window: Rect) -> (f32, f32) {
    let along = |(from, to): (f32, f32), across: (f32, f32), whole: (f32, f32), flat: bool| {
        let reach = ((TARGET - (to - from)) * 0.5).max(0.0);
        let mut before = reach.min(from - whole.0);
        let mut after = reach.min(whole.1 - to);
        for other in others {
            let (x, y) = ((other.x, other.x + other.w), (other.y, other.y + other.h));
            let (there, beside) = if flat { (x, y) } else { (y, x) };
            if beside.1 <= across.0 || beside.0 >= across.1 {
                continue;
            }
            if there.1 <= from + 0.5 {
                before = before.min((from - there.1).max(0.0) * 0.5);
            } else if there.0 >= to - 0.5 {
                after = after.min((there.0 - to).max(0.0) * 0.5);
            }
        }
        to - from + before.max(0.0) + after.max(0.0)
    };
    let (x, y) = ((rect.x, rect.x + rect.w), (rect.y, rect.y + rect.h));
    let (wide, high) = (
        (window.x, window.x + window.w),
        (window.y, window.y + window.h),
    );
    (along(x, y, wide, true), along(y, x, high, false))
}

impl Found {
    /// A picture of the place at every size, and what is too small on it.
    /// Only a phone is held to the sizes; the others are for the eye.
    fn look(&mut self, client: &mut Client, place: &str) -> Result<()> {
        let views: Vec<_> = PHONES.into_iter().chain(OTHERS).collect();
        self.look_at(client, place, &views)
    }

    fn look_at(&mut self, client: &mut Client, place: &str, views: &[Viewport]) -> Result<()> {
        let views = if under_a_mouse() { &DESKS } else { views };
        for &view in views {
            client.resize(view)?;
            client.screenshot(&format!("{place}-{}", view.name))?;
            if PHONES.contains(&view) {
                self.measure(&client.screen()?, place, view);
            }
        }
        client.resize(between())?;
        self.write(client)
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
        let rects: Vec<Rect> = screen.controls().iter().map(|c| c.rect).collect();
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
            if away || within {
                continue;
            }
            // The folded question fills the middle of the bar and no more.
            if control.press == "FoldDecision" {
                let over = |other: &&Rect| {
                    let wide = (rect.x + rect.w).min(other.x + other.w) - rect.x.max(other.x);
                    let high = (rect.y + rect.h).min(other.y + other.h) - rect.y.max(other.y);
                    **other != rect && wide > 1.0 && high > 1.0
                };
                if let Some(other) = rects.iter().find(over) {
                    seen.push(format!("the question {rect} lies over {other}"));
                }
            }
            let (wide, high) = touched(rect, &rects, screen.window());
            if wide.min(high) < LEAST - 0.5 {
                let press = &control.press;
                seen.push(format!(
                    "target {rect}, a finger's {wide:.0} x {high:.0}: {press}"
                ));
            }
            // Two lines in one of a row make all of the row higher.
            let row = Rect {
                x: 0.0,
                w: screen.window().w,
                ..rect
            };
            let lines = screen.nodes().iter().filter(|node| {
                !node.hidden && node.text.is_some() && row.contains(&node.rect, 1.0)
            });
            let lines: Vec<&Node> = lines.collect();
            let middle = |node: &Node| node.rect.y + node.rect.h * 0.5;
            let one = lines
                .iter()
                .all(|node| node.lines < 2 && (middle(node) - middle(lines[0])).abs() < 6.0);
            // The book's ways on are words: what is round them is not drawn.
            let written = matches!(place, "book" | "decks");
            let most = DRAWN * (screen.window().h / DRAWN_ON).max(1.0) + 1.0;
            if one && !written && rect.h > most && rect.h < BUTTON {
                seen.push(format!("drawn {rect}: {}", control.press));
            }
        }
        seen.sort();
        seen.dedup();
        for line in seen {
            let _ = writeln!(self.small, "{place} at {}: {line}", view.name);
        }
        let mut cards: Vec<Rect> = screen.cards_in("table").map(|card| card.rect).collect();
        cards.retain(|card| screen.window().contains(card, 1.0));
        cards.sort_by(|a, b| a.y.total_cmp(&b.y));
        let sizes: Vec<String> = cards
            .iter()
            .map(|card| format!("{:.0}x{:.0}@{:.0}", card.w, card.h, card.y))
            .collect();
        let _ = writeln!(self.cards, "{place} at {}: {}", view.name, sizes.join(" "));
    }

    /// Keeps what was found so far beside the pictures, whatever comes later.
    fn write(&self, client: &Client) -> Result<()> {
        std::fs::write(client.dir().join("too-small.txt"), &self.small)?;
        std::fs::write(client.dir().join("cards.txt"), &self.cards)?;
        Ok(())
    }

    /// Everything found, in a file beside the pictures; a failure unless only
    /// a report was asked for.
    fn told(self, client: &Client) -> Result<()> {
        let file = client.dir().join("too-small.txt");
        self.write(client)?;
        let count = self.small.lines().count();
        eprintln!("{count} too small: {}", file.display());
        let report = std::env::var("BAYLEE_E2E_SIZES").is_ok_and(|asked| asked == "report");
        ensure!(
            report || count == 0,
            "too small for a finger or an eye:\n{}",
            self.small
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

/// A tap, and under a mouse a click.
fn poke(client: &Client, target: impl Into<Target>) -> Result<()> {
    if under_a_mouse() {
        client.click(target)
    } else {
        client.tap(target)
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

/// The `name` whose middle is on the glass: every board of a larger table has
/// the same cards, and one of them is shown.
fn on_the_glass(screen: &Screen, name: &str) -> Result<Target> {
    let window = screen.window();
    let middle = |card: &Card| card.rect.centre();
    let place = screen
        .cards_in("table")
        .filter(|card| card.name == name)
        .map(middle)
        .find(|&(x, y)| x > 0.0 && x < window.w && y > 0.0 && y < window.h)
        .with_context(|| format!("{name} on the glass"))?;
    Ok(at(place.0, place.1))
}

/// Draws one finger `across` the middle of the board.
fn swipe(client: &mut Client, across: f32) -> Result<()> {
    if under_a_mouse() {
        return client.click(text("Solide 1"));
    }
    client.resize(PHONES[0])?;
    let window = client.screen()?.window();
    let (x, y) = (window.w * 0.5, window.h * 0.45);
    client.touch_start(1, x, y)?;
    for part in [0.3, 0.6, 1.0] {
        client.touch_move(1, x + across * part, y)?;
    }
    client.touch_end(1, x + across, y)
}

/// Whether the table asks me `what`.
fn asks_me(screen: &Screen, what: &str) -> bool {
    let question = screen.at(&format!("/interaction/pending/{what}"));
    question.get("player").is_some_and(|player| *player == 0)
}

/// Passes until `met` holds, at most `times`.
fn pass_until(
    client: &Client,
    times: usize,
    what: &str,
    met: impl Fn(&Screen) -> bool,
) -> Result<()> {
    let long = Duration::from_secs(60);
    for _ in 0..times {
        let before = client.wait_for(what, long, |s| met(s) || asks_me(s, "Priority"))?;
        if met(&before) {
            return Ok(());
        }
        client.press("Space")?;
        client.wait_for("the table going on", long, |s| {
            let places = ["/view/seq", "/view/step", "/view/turn"];
            met(s) || places.iter().any(|place| s.at(place) != before.at(place))
        })?;
    }
    bail!("never came to {what}")
}

/// A fight, declared and blocked with a finger, at a table of `seats`.
fn fight(seats: usize, name: &str) {
    let mine = [
        "Forest",
        "Forest",
        "Mountain",
        "Island",
        "Grizzly Bears",
        "Hill Giant",
        "Craw Wurm",
        "Llanowar Elves",
        "Air Elemental",
    ];
    let theirs = [
        "Mountain",
        "Mountain",
        "Plains",
        "Juggernaut",
        "Hill Giant",
        "Grizzly Bears",
    ];
    let mut board: Vec<String> = mine.iter().map(|card| format!("0:{card}")).collect();
    for seat in 1..seats {
        board.extend(theirs.iter().map(|card| format!("{seat}:{card}")));
    }
    let launch = launch()
        .env("BAYLEE_DEV_SEED", "4242")
        .env("BAYLEE_DEV_SEAT_BOARD", &board.join(";"))
        .env("BAYLEE_DEV_SEAT_HAND", "0:Island;0:Forest;0:Craw Wurm");
    e2e::run_with(launch, |client| {
        let mut found = Found::default();
        hands(client)?;
        client.play_local_table(seats)?;
        pass_until(client, 12, "my attack", |s| asks_me(s, "ChooseAttackers"))?;
        client.settled()?;
        found.look_at(client, &format!("{name}-attack"), &PHONES)?;
        client.resize(between())?;
        // The first at the one, and at a larger table the second at another.
        for (index, (creature, listed)) in [
            ("Craw Wurm", "Tatzelwurm"),
            ("Air Elemental", "Luftelementar"),
        ]
        .into_iter()
        .enumerate()
        {
            if index > 0 && seats > 2 && !under_a_mouse() {
                poke(client, text("Solide 2"))?;
                client.settled()?;
            }
            // A desk's list of attackers lies over the board.
            if under_a_mouse() {
                poke(client, text(listed))?;
            } else {
                poke(client, on_the_glass(&client.screen()?, creature)?)?;
            }
            client.settled()?;
        }
        found.look_at(client, &format!("{name}-attack-aimed"), &PHONES)?;
        client.press("Space")?;
        client.wait_for("the attack", Duration::from_secs(60), |s| {
            !s.at("/view/combat/attackers/0").is_null()
        })?;
        client.settled()?;
        found.look_at(client, &format!("{name}-attack-on"), &PHONES)?;
        pass_until(client, 60, "a block of mine", |s| {
            asks_me(s, "ChooseBlockers")
        })?;
        client.settled()?;
        found.look_at(client, &format!("{name}-block"), &PHONES)?;
        client.resize(between())?;
        client.settled()?;
        poke(client, on_the_glass(&client.screen()?, "Hill Giant")?)?;
        client.settled()?;
        found.look_at(client, &format!("{name}-blocked"), &PHONES)?;
        client.press("Space")?;
        client.wait_until("the block declared", |s| !asks_me(s, "ChooseBlockers"))?;
        client.settled()?;
        found.look_at(client, &format!("{name}-block-on"), &PHONES)?;
        found.told(client)
    });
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
        client.screenshot(&format!("cover-{}", between().name))?;
        let screen = client.screen()?;
        ensure!(
            screen.at("/phase") == "Opening",
            "the table opened too soon"
        );
        if under_a_mouse() {
            return Ok(());
        }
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
        // A phone's log stands behind its menu.
        client.resize(between())?;
        if !under_a_mouse() {
            poke(client, press("ToggleGameMenu"))?;
            client.settled()?;
        }
        poke(client, press("ToggleLog"))?;
        client.settled()?;
        found.look_at(client, "log", &PHONES)?;
        if under_a_mouse() {
            // Its own cross asks for the same as the door it came from.
            client.press("L")?;
        } else {
            poke(client, press("ToggleLog"))?;
        }
        client.settled()?;
        poke(client, press("ToggleGameMenu"))?;
        client.settled()?;
        found.look(client, "menu")?;
        client.press("Escape")?;
        client.settled()?;
        client.press("Escape")?;
        client.settled()?;
        // The hand peeks: the first tap opens it, the next arms the card.
        poke(client, in_hand("Lightning Bolt"))?;
        client.settled()?;
        found.look(client, "hand")?;
        // At a desk the hand is open and the first click armed it.
        if !under_a_mouse() {
            poke(client, in_hand("Lightning Bolt"))?;
            client.settled()?;
        }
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

/// The bolt cast, paid for, and aimed at a creature of a board that is not
/// shown.
fn a_bolt_at_another_board(client: &mut Client, found: &mut Found) -> Result<()> {
    poke(client, in_hand("Lightning Bolt"))?;
    client.settled()?;
    found.look_at(client, "four-hand", &PHONES)?;
    poke(client, in_hand("Lightning Bolt"))?;
    client.settled()?;
    found.look_at(client, "four-bolt", &PHONES)?;
    poke(client, text("Bezahlen"))?;
    client.wait_until("the bolt's target", |s| asks_me(s, "ChooseTargets"))?;
    client.settled()?;
    found.look_at(client, "four-bolt-asked", &PHONES)?;
    // "Any target" can be a card on a board that is not shown: the plate
    // shows it first, and a card there is chosen by a tap.
    poke(client, text("Solide 2"))?;
    client.settled()?;
    found.look_at(client, "four-bolt-board", &PHONES)?;
    poke(client, on_the_glass(&client.screen()?, "Hill Giant")?)?;
    client.settled()?;
    found.look_at(client, "four-bolt-target", &PHONES)?;
    if asks_me(&client.screen()?, "ChooseTargets") {
        client.press("Space")?;
    }
    pass_until(client, 6, "the bolt resolved", |s| {
        asks_me(s, "Priority") && s.at("/view/stack/0").is_null()
    })?;
    client.settled()?;
    Ok(())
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
        poke(client, press("ToggleGameMenu"))?;
        client.settled()?;
        found.look_at(client, "four-menu", &PHONES)?;
        poke(client, press("ToggleGameMenu"))?;
        client.settled()?;
        if under_a_mouse() {
            // A desk shows every board at once.
            return found.told(client);
        }
        a_bolt_at_another_board(client, &mut found)?;
        // A finger drawn across the board goes to the next player's; my own
        // plate brings mine back.
        poke(client, text("Du"))?;
        client.settled()?;
        swipe(client, -160.0)?;
        client.settled()?;
        found.look_at(client, "four-visit", &PHONES)?;
        poke(client, text("Du"))?;
        client.settled()?;
        // A spell of my own on the stack, over a full board.
        poke(client, in_hand("Brainstorm"))?;
        client.settled()?;
        poke(client, in_hand("Brainstorm"))?;
        client.settled()?;
        poke(client, text("Bezahlen"))?;
        client.settled()?;
        found.look_at(client, "four-stack", &PHONES)?;
        // Given up, and staying to watch the three that play on.
        poke(client, press("ToggleGameMenu"))?;
        client.settled()?;
        poke(client, press("Concede"))?;
        client.settled()?;
        poke(client, press("Concede"))?;
        client.wait_until("the invitation to watch", |s| {
            s.control("KeepWatching").is_some()
        })?;
        client.settled()?;
        found.look_at(client, "four-lost", &PHONES)?;
        poke(client, press("KeepWatching"))?;
        client.settled()?;
        found.look_at(client, "four-watching", &PHONES)?;
        found.told(client)
    });
}

#[test]
#[ignore = "photographs and measures a fight without an account"]
fn a_fight_of_two() {
    fight(2, "duel");
}

#[test]
#[ignore = "photographs and measures a fight without an account"]
fn a_fight_at_a_table_of_four() {
    fight(4, "four");
}

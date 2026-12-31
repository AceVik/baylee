//! The signed-out ladder uses the public Central API. The loopback fixture
//! publishes synthetic standings only; its address lives for this test.
use baylee_client_e2e::prelude::*;
use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};
use std::time::Duration;

struct PublicLadder {
    origin: String,
    result: Arc<AtomicBool>,
    stop: Arc<AtomicBool>,
    task: Option<std::thread::JoinHandle<()>>,
}

#[test]
#[ignore = "opens a client window: cargo dev e2e"]
fn ranked_result_separates_player_and_deck_notices() {
    let launch = Launch::new()
        .preference("reduce_motion", false.into())
        .env("BAYLEE_E2E_RANKED_FIXTURE", "1")
        .env("BAYLEE_E2E_RANKED_RESULT", "1");
    e2e::run_with(launch, |client| {
        client.play_local_table(2)?;
        client.concede()?;
        client.hover(at(80., 100.))?;
        let result = client.wait_until("both confirmed ratings on the verdict", |s| {
            s.at("/phase") == "Finished"
                && s.shows("-12 · 1810 Elo")
                && s.shows("-11 · 1845 Elo")
                && s.shows("Division demotion")
        })?;
        result.expect_not_shown("League demotion")?;
        capture_change(
            client,
            "Division demotion",
            "player-division",
            ["Gold I", "Gold II"],
            2450,
        )?;
        client.click(press("End(Leave)"))?;
        let lobby = client.wait_until("only the deck change in the lobby", |s| {
            s.at("/phase") == "Closed" && s.shows("League demotion")
        })?;
        lobby.expect_not_shown("Division demotion")?;
        capture_change(
            client,
            "League demotion",
            "deck-league",
            ["Platinum IV", "Gold I"],
            2760,
        )?;
        Ok(())
    });
}

// The time spent capturing a frame must not shift the next capture.
fn capture_change(
    client: &mut Client,
    heading: &str,
    name: &str,
    ranks: [&str; 2],
    after: u64,
) -> Result<()> {
    let start = std::time::Instant::now();
    let clip = std::env::var_os("BAYLEE_E2E_VIDEO")
        .map(|_| client.start_clip(3500))
        .transpose()?;
    std::thread::sleep(Duration::from_millis(450).saturating_sub(start.elapsed()));
    let screen = client.screen()?;
    let bounds = screen.locate(&text(heading))?;
    // A min-content flex regression wrapped these captions one glyph per line.
    anyhow::ensure!(
        bounds.w >= 160. && bounds.h > 0. && bounds.h < 70.,
        "{heading} should fit in two lines, got {bounds}"
    );
    for rank in ranks {
        anyhow::ensure!(presented(&screen, rank), "the notice must retain {rank}");
    }
    for (ms, suffix) in [(550, "old"), (1570, "transition"), (after, "new")] {
        std::thread::sleep(Duration::from_millis(ms).saturating_sub(start.elapsed()));
        capture(client, &format!("{name}-{suffix}"))?;
    }
    if let Some(id) = clip {
        client.finish_clip(&id, name, || Ok(()))?;
    }
    Ok(())
}

impl PublicLadder {
    fn new() -> Self {
        Self::start(false)
    }

    fn start(own_profile: bool) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").expect("loopback fixture");
        let addr = listener.local_addr().unwrap();
        let stop = Arc::new(AtomicBool::new(false));
        let stopping = stop.clone();
        let result = Arc::new(AtomicBool::new(false));
        let published = result.clone();
        let task = std::thread::spawn(move || {
            while let Ok((stream, _)) = listener.accept() {
                if stopping.load(Ordering::Acquire) {
                    break;
                }
                let _ = respond(stream, published.load(Ordering::Acquire), own_profile);
            }
        });
        Self {
            origin: format!("http://{addr}"),
            result,
            stop,
            task: Some(task),
        }
    }
}
impl Drop for PublicLadder {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
        let _ = TcpStream::connect(self.origin.trim_start_matches("http://"));
        if let Some(task) = self.task.take() {
            let _ = task.join();
        }
    }
}

fn read_request(stream: &TcpStream) -> std::io::Result<Value> {
    stream.set_read_timeout(Some(Duration::from_secs(2)))?;
    let mut body = Vec::new();
    {
        let mut reader = BufReader::new(stream).take(65536);
        let mut len = 0;
        loop {
            let mut line = String::new();
            if reader.read_line(&mut line)? == 0 || line == "\r\n" {
                break;
            }
            if let Some((name, v)) = line.split_once(':')
                && name.eq_ignore_ascii_case("content-length")
            {
                len = v.trim().parse::<usize>().unwrap_or_default().min(16_384);
            }
        }
        body.resize(len, 0);
        reader.read_exact(&mut body)?;
    }
    Ok(serde_json::from_slice(&body).unwrap_or(Value::Null))
}

/// The account sits between two players from neighbouring divisions. A
/// division-filtered request hides both of them, as it would at Central.
fn gold_row(division: u8, result: bool) -> Value {
    let query = json!({"format":"standard","track":"player","league":"gold","division":division});
    let mut row = standing(&query, division);
    row["standing"]["elo"] = json!(1840 - i32::from(division) * 40);
    match division {
        1 if result => {
            row["name"] = json!("Saffron-01");
            row["account"] = json!(vec![73u8; 16]);
        }
        2 => {
            row["name"] = json!("Laurel");
            row["tag"] = json!(1);
        }
        3 => row["name"] = json!("Cinder-03"),
        _ => {}
    }
    row
}

fn respond(mut stream: TcpStream, result: bool, own_profile: bool) -> std::io::Result<()> {
    let request = read_request(&stream)?;
    let current = json!({"id":vec![1u8;16],"name":"Solstice","starts":1_782_864_000,"ends":null});
    let past =
        json!({"id":vec![2u8;16],"name":"Equinox","starts":1_767_225_600,"ends":1_782_864_000});
    let reply = if request.pointer("/request/seasons").is_some() {
        json!({"seasons":{"items":[current,past],"next":null}})
    } else if own_profile
        && request.pointer("/request/profile/target/handle") == Some(&json!("Laurel#0001"))
    {
        let player = gold_row(2, false);
        json!({"profile":{"season":current,"account":player["account"],"name":player["name"],
            "tag":player["tag"],"formats":[player["standing"]],"awards":[]}})
    } else if own_profile
        && let Some(query) = request.pointer("/request/board")
        && query["league"] == "gold"
    {
        let entries: Vec<_> = (1..=3)
            .filter(|division| query["division"].is_null() || query["division"] == *division)
            .map(|division| gold_row(division, result))
            .collect();
        json!({"board":{"season":current,"entries":entries,"next":null}})
    } else if request.pointer("/request/profile/target/handle") == Some(&json!("Juniper#1000")) {
        let player = gold_row(1, false);
        json!({"profile":{"season":current,"account":player["account"],"name":"Juniper",
            "tag":4096,"formats":[player["standing"]],"awards":[]}})
    } else if request.pointer("/request/profile/target/handle") == Some(&json!("Mistral-01#0001")) {
        let player = standing(
            &json!({"format":"standard","track":"player","league":"champion","division":null}),
            1,
        );
        let deck = standing(
            &json!({"format":"commander","track":"deck","league":"gold","division":2}),
            1,
        );
        let commander = standing(
            &json!({"format":"commander","track":"player","league":"platinum","division":4}),
            1,
        );
        let award = json!({"kind":"peak","format":"standard","track":"player","season":current["id"],"rank":player["standing"]["rank"]});
        json!({"profile":{"season":current,"account":player["account"],"name":player["name"],
            "tag":player["tag"],"formats":[player["standing"],commander["standing"],deck["standing"]],"awards":[award]}})
    } else if let Some(handle) = request
        .pointer("/request/profile/target/handle")
        .and_then(Value::as_str)
        .filter(|handle| handle.starts_with("KI-Spieler-"))
    {
        // An AI player's public profile wears its badge (protocol 3).
        let n: u8 = handle.get(11..13).and_then(|n| n.parse().ok()).unwrap_or(4);
        let query =
            json!({"format":"standard","track":"player","league":"champion","division":null});
        let player = standing(&query, n);
        json!({"profile":{"season":current,"account":player["account"],"name":player["name"],
            "tag":player["tag"],"formats":[player["standing"]],"awards":[],"ai":player["ai"]}})
    } else if let Some(query) = request.pointer("/request/board") {
        let first = query["after"].is_null();
        let limit = if query["format"] == "highlander" && query["league"] == "champion" {
            20
        } else {
            40
        };
        let range = if first {
            1u8..=limit.min(30)
        } else {
            31..=limit
        };
        // Whom the board lists (protocol 3): an absent `players` is everyone.
        let players = query["players"].as_str().unwrap_or("everyone");
        let entries: Vec<_> = range
            .map(|n| standing(query, n))
            .filter(|row| match players {
                "ai" => row.get("ai").is_some(),
                "people" => row.get("ai").is_none(),
                _ => true,
            })
            .collect();
        let next = (first && limit > 30).then(|| {
            let last = entries.last().expect("first page has 30 entries");
            json!({"elo":last["standing"]["elo"],"account":last["account"],"deck":last["standing"]["deck"]})
        });
        let season = if query["season"] == past["id"] {
            past
        } else {
            current
        };
        json!({"board":{"season":season,"entries":entries,"next":next}})
    } else {
        stream.write_all(
            b"HTTP/1.1 400 Bad Request\r\nConnection: close\r\nContent-Length: 0\r\n\r\n",
        )?;
        return Ok(());
    };
    let response = json!({"result":"ranked","response":reply});
    let bytes = serde_json::to_vec(&response)?;
    write!(
        stream,
        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        bytes.len()
    )?;
    stream.write_all(&bytes)
}

fn author_book(size: Viewport) {
    let fixture = PublicLadder::new();
    let launch = Launch::new()
        .viewport(size)
        .env("BAYLEE_CENTRAL_DEV_ENDPOINT", &fixture.origin);
    e2e::run_with(launch, |client| {
        if size == Viewport::PHONE {
            client.devctl().post("shell", &json!({"input":"touch"}))?;
        }
        client.open_chat_album()?;
        let chat = client.wait_until("Juniper spoke", |s| {
            s.control("Author(Juniper#1000)").is_some()
        })?;
        let author = chat
            .controls()
            .iter()
            .rev()
            .find(|c| c.press == "Author(Juniper#1000)" && chat.window().contains(&c.rect, 0.))
            .ok_or_else(|| anyhow::anyhow!("no visible author"))?;
        let (x, y) = author.rect.centre();
        let book = "Book(Juniper#1000)";
        client.hover(at(x, y))?;
        client.steady_control(book)?;
        client.screenshot("author-card")?;
        // The card opened by a pointer keeps that pointer until the link
        // is pressed, including in the compact layout.
        client.click(press(book))?;
        let is_book = |s: &Screen| {
            s.shows("Juniper")
                && s.shows("THIS SEASON")
                && s.shows("IN NUMBERS")
                && s.shows("1,800")
                && s.shows("650")
        };
        client.wait_until("the author's public book", is_book)?;
        client.screenshot("author-book")?;
        Ok(())
    });
}

#[test]
#[ignore = "opens a client window: cargo dev e2e"]
fn chat_author_card_opens_the_book_at_a_desk() {
    author_book(Viewport::new("desk", 1366, 768));
}

#[test]
#[ignore = "opens a client window: cargo dev e2e"]
fn chat_author_card_opens_the_book_on_a_phone() {
    author_book(Viewport::PHONE);
}

fn standing(query: &Value, n: u8) -> Value {
    let placed = query["league"] != "unranked";
    let deck = (query["track"] == "deck").then(|| vec![n; 32]);
    let (elo, games, wins, losses, draws, career) = if query["league"] == "champion" {
        (
            3030 - i32::from(n),
            1340,
            901,
            426,
            13,
            json!({"games":3540,"wins":2394,"losses":1114,"draws":32}),
        )
    } else if query["league"] == "platinum" {
        (
            1852,
            500,
            312,
            182,
            6,
            json!({"games":950,"wins":602,"losses":339,"draws":9}),
        )
    } else if placed {
        (
            1775,
            310,
            188,
            118,
            4,
            json!({"games":650,"wins":388,"losses":255,"draws":7}),
        )
    } else {
        (
            1516 - i32::from(n),
            7,
            4,
            3,
            0,
            json!({"games":7,"wins":4,"losses":3,"draws":0}),
        )
    };
    let offset = match query["format"].as_str() {
        Some("commander") => 40,
        Some("highlander") => 80,
        _ => 0,
    };
    let names = if !placed {
        ["Brook", "Aster", "Hazel", "Finch", "Mica"]
    } else if offset == 0 {
        ["Linden", "Mistral", "Ember", "Willow", "Sable"]
    } else {
        ["Laurel", "Reed", "Iris", "Birch", "Rowan"]
    };
    // Two rows in seven are AI players, named with Central's reserved
    // prefix and labelled by their badge.
    let ai = match n % 7 {
        4 => Some(json!({"kind":"house","label":"Haus-KI · Expert"})),
        6 => Some(json!({"kind":"model","label":"Claude Haiku · Hoch"})),
        _ => None,
    };
    let name = if ai.is_some() {
        format!("KI-Spieler-{n:02}")
    } else {
        format!("{}-{n:02}", names[usize::from(n) % names.len()])
    };
    let place = (query["league"] == "champion").then_some(n + offset);
    let mut account = [n; 16];
    account[0] = offset;
    account[1] = u8::from(placed);
    let mut row = json!({
        "account":account,"name":name,"tag":u32::from(n),
        "standing":{
            "format":query["format"],"track":query["track"],"deck":deck,
            "elo":elo,"games":games,"wins":wins,"losses":losses,"draws":draws,
            "placement_games":if placed{10}else{7},"career":career,
            "rank":{"league":query["league"],"division":query["division"],"champion_place":place}
        }
    });
    if let Some(ai) = ai {
        row["ai"] = ai;
    }
    row
}

fn presented(screen: &Screen, text: &str) -> bool {
    screen.nodes().iter().enumerate().any(|(index, node)| {
        !node.hidden
            && node.text.as_deref() == Some(text)
            && screen.window().contains(&node.rect, 1.0)
            && screen.clipped_by(index).is_none()
    })
}

/// An isolated Metal window can hand the renderer a cleared drawable during
/// screenshot attachment. Accept a frame only after the UI has reached the
/// pixel buffer. This also fails if a regression permanently renders black.
fn capture(client: &mut Client, name: &str) -> Result<()> {
    for _ in 0..4 {
        let path = client.screenshot(name)?;
        let image = image::open(&path)?.into_rgb8();
        let mut dark = 0;
        let mut light = 0;
        for pixel in image.pixels().step_by(283) {
            dark += usize::from(pixel.0.iter().all(|&channel| channel < 48));
            light += usize::from(pixel.0.iter().any(|&channel| channel > 142));
        }
        // Play's retained tree may already exist during the rendered entrance
        // passage. The bright portal still lacks the dark Play header.
        let has_header = !name.starts_with("ranked-play-") || {
            let width = image.width() as usize;
            image
                .rows()
                .nth((image.height() / 60) as usize)
                .is_some_and(|row| {
                    row.skip(width / 3)
                        .take(width / 4)
                        .step_by(7)
                        .filter(|pixel| pixel.0.iter().all(|&channel| channel < 100))
                        .count()
                        >= width / 50
                })
        };
        if dark >= 32 && light >= 32 && has_header {
            return Ok(());
        }
        std::fs::remove_file(path)?;
    }
    anyhow::bail!("no rendered pixels in four captures of {name}")
}

/// Whom the ladder lists: the AI players alone, with their badges, and back;
/// the ladder's head (`ladder`, its Refresh) stays where it was.
fn ai_players_on_the_ladder(client: &mut Client, ladder: Rect) -> Result<()> {
    client.click(press("Ranked(Players(Ai))"))?;
    let ai = client.wait_until("only AI players on the ladder", |s| {
        s.shows("Haus-KI · Expert") && !s.shows("Reed-01")
    })?;
    anyhow::ensure!(
        ai.locate(&press("Ranked(Refresh)"))? == ladder,
        "the ladder's head moved with its filter"
    );
    capture(client, "ranked-board-ai")?;
    client.click(press("Ranked(Players(Everyone))"))?;
    client.wait_until("everyone again", |s| s.shows("Reed-01"))?;
    Ok(())
}

/// The desk's one switch stands on "people only" until it is turned; with it
/// off the search starts at once, the fill-in countdown comes into its own
/// room, and one click to people only takes it away and turns the switch
/// back on, with Leave standing still throughout.
fn the_switch_counts_down_and_goes_to_people(client: &mut Client, ladder: Rect) -> Result<()> {
    client.wait_until("the switch, on people only", |s| {
        s.shows("Nur gegen menschliche Spieler") && s.control("Ranked(Opponents(Any))").is_some()
    })?;
    client.click(press("Ranked(Opponents(Any))"))?;
    client.wait_until("the switch off: AIs may fill the search", |s| {
        s.control("Ranked(Opponents(People))").is_some()
    })?;
    capture(client, "ranked-opponents-switch")?;
    client.click(press("Ranked(Join)"))?;
    let waiting = client.wait_until("the waiting queue beside the ladder", |s| {
        s.shows("Suche · Highlander") && s.shows("Sternenmeer") && s.shows("Reed-01")
    })?;
    anyhow::ensure!(
        waiting.locate(&press("Ranked(Refresh)"))? == ladder,
        "the ladder moved while the desk searched"
    );
    let leave = waiting.locate(&press("Ranked(Cancel)"))?;
    capture(client, "ranked-page-waiting")?;
    let counting = client.wait_until("the fill-in countdown", |s| {
        s.shows("KI-Gegner in") && s.shows("Alle KIs") && s.control("Ranked(PeopleOnly)").is_some()
    })?;
    anyhow::ensure!(
        counting.locate(&press("Ranked(Cancel)"))? == leave,
        "Leave moved when the countdown came"
    );
    capture(client, "ranked-page-countdown")?;
    client.click(press("Ranked(PeopleOnly)"))?;
    let people = client.wait_until("a search for people only", |s| {
        !s.shows("KI-Gegner in") && s.control("Ranked(Opponents(Any))").is_some()
    })?;
    anyhow::ensure!(
        people.locate(&press("Ranked(Cancel)"))? == leave,
        "Leave moved when the countdown went"
    );
    Ok(())
}

fn narrow_queue_remains_playable(client: &mut Client) -> Result<()> {
    client.resize(Viewport::NARROW)?;
    let opened = client.wait_until("the desk stacked over the ladder", |s| {
        s.is_at(Viewport::NARROW) && s.control("Ranked(Join)").is_some()
    })?;
    capture(client, "ranked-page-narrow")?;
    // A narrow window scrolls the whole page; the desk stands first, so its
    // search is reached by scrolling the page as a player would, if at all.
    let (x, y) = opened.locate(&press("Ranked(Back)"))?.centre();
    for _ in 0..15 {
        if presented(&client.screen()?, "Gegner suchen") {
            break;
        }
        client.scroll(at(x, y + 120.0), 1.0)?;
    }
    client.wait_until("search reachable on the narrow page", |s| {
        presented(s, "Gegner suchen")
    })?;
    client.click(press("Ranked(Join)"))?;
    client.wait_until("compact queue confirmation", |s| {
        s.shows("Suche · Highlander") && s.shows("Sternenmeer")
    })?;
    client.resize(Viewport::LAPTOP)?;
    client.click(press("Ranked(Cancel)"))?;
    client.wait_until("compact search cancelled", |s| s.shows("Sternenmeer"))?;
    Ok(())
}

#[test]
#[ignore = "opens a client window: cargo dev e2e"]
fn ranked_public_board_filters_and_scrolls_without_an_account() {
    let fixture = PublicLadder::new();
    let launch = Launch::new()
        .viewport(Viewport::LAPTOP)
        .lang("en")
        .env("BAYLEE_CENTRAL_DEV_ENDPOINT", &fixture.origin);
    e2e::run_with(launch, |client| {
        client.click(press("Ranked(Open)"))?;
        let board = client.wait_until("the public Champion ladder", |s| s.shows("Mistral-01"))?;
        board.expect_not_shown("Sign in with Baylee Central")?;
        board.expect_not_shown("Find opponent")?;
        capture(client, "ranked-champion")?;
        client.click(text("Mistral-01#0001"))?;
        client.wait_until("the named player's public profile", |s| {
            s.shows("Close the book")
                && s.shows("Mistral-01")
                && s.shows("THIS SEASON")
                && s.shows("IN NUMBERS")
        })?;
        capture(client, "ranked-profile")?;
        client.press(Key::named("Escape"))?;
        client.wait_until("return from the profile to its ladder", |s| {
            !s.shows("Close the book") && s.shows("Mistral-01")
        })?;
        // The pointer still rests on the first row, whose hover card names
        // the player too: the wheel turns over the row itself.
        let ladder = client.screen()?;
        let (row, _) = first_text(&ladder, "Mistral-01#0001").expect("the first row");
        let (x, y) = row.centre();
        client.scroll(at(x, y), 12.0)?;
        client.wait_until("first player scrolls above the standings viewport", |s| {
            s.nodes().iter().enumerate().any(|(index, node)| {
                node.text.as_deref() == Some("Mistral-01#0001") && s.scrolled_away(index)
            })
        })?;
        client.click(press("Ranked(Page(true))"))?;
        client.wait_until("second page", |s| {
            s.shows("Page 2") && s.shows("Mistral-31")
        })?;
        client.click(press("Ranked(Page(false))"))?;
        client.wait_until("first page restored", |s| {
            s.shows("Page 1") && s.shows("Mistral-01")
        })?;
        // The board offers Paper to Champion only (01.12.2026): a player
        // still in placements stands on no public ladder.
        client.click(press("Ranked(Track(Deck))"))?;
        client.wait_until("deck-version identifier", |s| s.shows("01010101"))?;
        // The season picker left the board on 01.12.2026 (a7532255e): the
        // narrow window keeps the deck ladder it showed.
        let narrow = client.resize(Viewport::NARROW)?;
        narrow.expect_shows("01010101")?;
        client.click(press("Ranked(Back)"))?;
        client.wait_until("returned to the original sign-in screen", |s| {
            s.control("Front(WithoutAccount)").is_some()
        })?;
        Ok(())
    });
}

#[test]
#[ignore = "opens a passive client window: cargo dev e2e"]
fn ranked_own_book_turns_and_opens_its_sheets() {
    let fixture = PublicLadder::start(true);
    let launch = Launch::new()
        .viewport(Viewport::LAPTOP)
        .lang("de")
        .env("BAYLEE_CENTRAL_DEV_ENDPOINT", &fixture.origin)
        .env("BAYLEE_E2E_RANKED_FIXTURE", "1");
    e2e::run_with(launch, |client| {
        let reply = client
            .devctl()
            .post("shell", &json!({"ranked_lobby": true}))?;
        anyhow::ensure!(reply["ranked_lobby"] == true);
        client.wait_until("the book on the table", |s| {
            s.control("Hub(Book(Open))").is_some()
                && s.at_rest()
                && !s.flag("/account/entrance_active")
                && !s.flag("/account/journey_active")
        })?;
        client.click(press("Hub(Book(Open))"))?;
        client.wait_until("the overview with the season's rank", |s| {
            s.shows("Aussehen") && s.shows("IN ZAHLEN") && s.shows("Gold II")
        })?;
        capture(client, "own-book-overview")?;
        // The digits are the bookmarks here, not the lobby's own pages.
        client.press(Key::named("Digit3"))?;
        client.wait_until("the decks", |s| {
            s.shows("Waldwache") && !s.shows("IN ZAHLEN")
        })?;
        client.press(Key::named("Digit4"))?;
        client.wait_until("the awards", |s| {
            s.shows("RANGLISTE") && !s.shows("Waldwache")
        })?;
        client.press(Key::named("Digit5"))?;
        client.wait_until("the games", |s| {
            s.shows("PARTIEN") && s.shows("Archiviert") && !s.shows("RANGLISTE")
        })?;
        capture(client, "own-book-games")?;
        client.press(Key::named("Escape"))?;
        client.wait_until("the table again", |s| {
            !s.shows("Aussehen") && s.control("Hub(Book(Open))").is_some()
        })?;
        Ok(())
    });
}

#[test]
#[ignore = "opens a passive client window: cargo dev e2e"]
fn ranked_updates_the_first_open_board_without_a_tab_switch() {
    let fixture = PublicLadder::start(true);
    let launch = Launch::new()
        .viewport(Viewport::LAPTOP)
        .lang("de")
        .env("BAYLEE_CENTRAL_DEV_ENDPOINT", &fixture.origin)
        .env("BAYLEE_E2E_RANKED_FIXTURE", "1");
    e2e::run_with(launch, |client| {
        let reply = client
            .devctl()
            .post("shell", &json!({"ranked_lobby": true}))?;
        anyhow::ensure!(reply["ranked_lobby"] == true);
        client.wait_until("the ranked tile", |s| {
            s.control("Ranked(Open)").is_some()
                && s.at_rest()
                && !s.flag("/account/entrance_active")
                && !s.flag("/account/journey_active")
        })?;
        client.click(press("Ranked(Open)"))?;
        client.wait_until("first deck and all divisions on entry", |s| {
            s.shows("Morgenrot")
                && s.shows("Mistral-01")
                && s.shows("Laurel#0001")
                && s.shows("Cinder-03")
        })?;
        let first = client.steady_control("Ranked(Refresh)")?;
        let header = first.locate(&press("Ranked(Refresh)"))?;
        client.screenshot("on-entry")?;
        fixture.result.store(true, Ordering::Release);
        let blank = std::cell::Cell::new(false);
        let updated = client.wait_for(
            "a new leader without any input",
            Duration::from_secs(30),
            |s| {
                let new = s.shows("Saffron-01");
                if !new && !s.shows("Mistral-01") {
                    blank.set(true);
                }
                new
            },
        )?;
        anyhow::ensure!(
            !blank.get(),
            "the current ladder vanished during the background read"
        );
        updated.expect_not_shown("Mistral-01")?;
        updated.expect_shows("Cinder-03")?;
        updated.expect_shows("Morgenrot")?;
        anyhow::ensure!(updated.locate(&press("Ranked(Refresh)"))? == header);
        client.screenshot("after-result")?;
        client.click(press("Ranked(Division(Some(2)))"))?;
        client.wait_until("only Gold II after selecting the division", |s| {
            s.shows("Laurel#0001") && !s.shows("Cinder-03") && !s.shows("Saffron-01")
        })?;
        client.click(press("Ranked(League(Gold))"))?;
        client.wait_until("the same league tab restores all divisions", |s| {
            s.shows("Saffron-01") && s.shows("Cinder-03")
        })?;
        Ok(())
    });
}

#[test]
#[ignore = "opens a passive client window: cargo dev e2e"]
fn ranked_page_searches_and_cancels_beside_the_public_ladder() {
    let fixture = PublicLadder::new();
    let launch = Launch::new()
        .preference("reduce_motion", false.into())
        .viewport(Viewport::LAPTOP)
        .lang("de")
        .env("BAYLEE_CENTRAL_DEV_ENDPOINT", &fixture.origin)
        .env("BAYLEE_E2E_RANKED_FIXTURE", "1");
    e2e::run_with(launch, |client| {
        let seeded = client
            .devctl()
            .post("shell", &json!({ "ranked_lobby": true }))?;
        anyhow::ensure!(seeded["ranked_lobby"] == true, "fixture scene was refused");
        // No Tower tile: it stands only where Central delegates a Tower (owner,
        // 27.11.2026), and the fixture's Central delegates none.
        let lobby = client.wait_until("the home and its Ranked place", |s| {
            s.control("Ranked(Open)").is_some()
                && s.at_rest()
                && !s.flag("/account/entrance_active")
                && !s.flag("/account/journey_active")
        })?;
        let opener = "Ranked(Open)";
        let tracks = lobby.locate(&press(opener))?;
        let play = lobby.locate(&press("Hub(Tab(Tables))"))?;
        anyhow::ensure!(lobby.window().contains(&tracks, 1.0) && tracks.right() <= play.right());
        anyhow::ensure!(
            lobby.control("Ranked(Join)").is_none(),
            "the queue stands on the Ranked page, not in the lobby"
        );
        capture(client, "ranked-play-lobby")?;
        client.click(press(opener))?;
        let page = client.wait_until("the desk beside the public ladder", |s| {
            s.control("Ranked(Format(Standard))").is_some()
                && s.shows("Morgenrot")
                && s.shows("Mistral-01")
        })?;
        let ladder = page.locate(&press("Ranked(Refresh)"))?;
        client.click(press("Ranked(ToggleDecks)"))?;
        client.click(text("Waldwache"))?;
        client.wait_until("chosen deck", |s| {
            s.shows("Waldwache") && !s.shows("Morgenrot")
        })?;
        client.click(press("Ranked(Format(Highlander))"))?;
        client.wait_until("only the Highlander deck is offered", |s| {
            s.shows("Sternenmeer")
        })?;
        capture(client, "ranked-page")?;
        ai_players_on_the_ladder(client, ladder)?;
        the_switch_counts_down_and_goes_to_people(client, ladder)?;
        client.click(press("Ranked(Cancel)"))?;
        client.wait_until("back in the same format after cancelling", |s| {
            s.shows("Sternenmeer") && s.control("Ranked(Join)").is_some()
        })?;
        narrow_queue_remains_playable(client)?;
        // The page's one format choice moves the ladder and the desk together.
        client.click(press("Ranked(Format(Commander))"))?;
        client.wait_until("Commander deck and ladder", |s| s.shows("Solstice"))?;
        client.click(press("Ranked(Join)"))?;
        client.wait_until("player division promotion", |s| {
            presented(s, "Commander · Spieler") && presented(s, "Gold II") && presented(s, "Gold I")
        })?;
        client.wait_until("the result names its AI opponent with its badge", |s| {
            s.shows("Gegen") && s.shows("KI-Haus-Expert") && s.shows("Haus-KI · Expert")
        })?;
        capture_change(
            client,
            "Divisionsaufstieg",
            "ranked-division-fixture",
            ["Gold II", "Gold I"],
            2450,
        )?;
        client.wait_until("deck league promotion", |s| {
            presented(s, "Commander · Deck") && presented(s, "Gold I") && presented(s, "Platin IV")
        })?;
        capture_change(
            client,
            "Ligaaufstieg",
            "ranked-league-fixture",
            ["Gold I", "Platin IV"],
            2760,
        )?;
        client.click(press("Ranked(Back)"))?;
        client.wait_until("Ranked back on the home table", |s| {
            s.at_rest() && s.control("Ranked(Open)").is_some()
        })?;
        client.open_the_tables()?.expect_shows("Abendrunde")?;
        Ok(())
    });
}

/// No Central URL: the isolated desk answers with a known deck rating.
/// Inspect the real rendered text before opening the picker, after choosing
/// another deck, while waiting and when switching from an estimate to a
/// recorded deck with the same score. No step presses a rating control.
#[test]
#[ignore = "opens a passive client window: cargo dev e2e"]
fn ranked_keeps_the_selected_deck_and_rating_visible_without_an_extra_click() {
    let launch = Launch::new()
        .viewport(Viewport::LAPTOP)
        .lang("de")
        .env("BAYLEE_E2E_RANKED_FIXTURE", "1");
    e2e::run_with(launch, |client| {
        let reply = client
            .devctl()
            .post("shell", &json!({ "ranked_lobby": true }))?;
        anyhow::ensure!(reply["ranked_lobby"] == true, "isolated lobby unavailable");
        client.wait_until("the desk is reachable", |s| {
            s.control("Ranked(Open)").is_some()
                && s.at_rest()
                && !s.flag("/account/entrance_active")
                && !s.flag("/account/journey_active")
        })?;
        capture(client, "ranked-play-tables")?;
        client.click(press("Ranked(Open)"))?;
        client.wait_until("the first deck already has an estimated rating", |s| {
            s.shows("Morgenrot") && s.shows("Deck (Schätzung) · 1463 Elo · Gold II")
        })?;
        client.settled()?;
        capture(client, "initial-rating")?;
        client.click(press("Ranked(ToggleDecks)"))?;
        client.wait_until("only the two Standard decks", |s| {
            s.shows("Morgenrot")
                && s.shows("Waldwache")
                && !s.shows("Sternenmeer")
                && !s.shows("Solstice")
        })?;
        client.settled()?;
        capture(client, "standard-picker")?;
        check_mana_keys(client)?;
        client.click(text("Waldwache"))?;
        client.wait_until("the new selection and its rating", |s| {
            !s.shows("Morgenrot") && s.shows("Waldwache") && s.shows("1463 Elo")
        })?;
        client.click(press("Ranked(Join)"))?;
        let waiting = client.wait_until("the registered deck, rating and cancel action", |s| {
            s.control("Ranked(Cancel)").is_some() && s.shows("Waldwache") && s.shows("1463 Elo")
        })?;
        let cancel = waiting.locate(&press("Ranked(Cancel)"))?;
        anyhow::ensure!(waiting.window().contains(&cancel, 1.0));
        client.settled()?;
        capture(client, "waiting-with-deck")?;
        client.click(press("Ranked(Cancel)"))?;
        client.wait_until("the selection survives cancellation", |s| {
            s.control("Ranked(Join)").is_some() && s.shows("Waldwache") && s.shows("1463 Elo")
        })?;
        // The score alone cannot detect a stale Standard preview.
        client.click(press("Ranked(Format(Highlander))"))?;
        let rated = client.wait_until("the saved Highlander deck rating", |s| {
            s.shows("Sternenmeer")
                && s.shows("Deck-Wertung · 1463 Elo · Gold II")
                && s.shows("Diese exakte Deckversion behält ihre gespeicherte Wertung.")
        })?;
        rated.expect_not_shown("Deck (Schätzung)")?;
        rated.expect_not_shown("Waldwache")?;
        client.settled()?;
        capture(client, "highlander-recorded")?;
        client.click(press("Ranked(ToggleDecks)"))?;
        client.wait_until("the recorded rating in the Highlander picker", |s| {
            s.shows("Sternenmeer") && s.shows("Gold II · 1463 Elo")
        })?;
        client.settled()?;
        capture(client, "highlander-recorded-picker")?;
        recorded_deck_across_views(client)
    });
}

fn recorded_deck_across_views(client: &mut Client) -> Result<()> {
    client.press("Escape")?;
    client.wait_until("the ranked picker closed", |s| {
        s.control("DeckPicker(ToggleColor(1))").is_none() && s.control("Ranked(Back)").is_some()
    })?;
    client.click(press("Ranked(Back)"))?;
    client.wait_until("Play", |s| s.control("Ranked(Open)").is_some())?;
    client.click(press("Header(Nav(1))"))?;
    client.wait_until("the library with the recorded deck", |s| {
        s.control("Decks(NewDeck)").is_some() && s.shows("Sternenmeer")
    })?;
    capture_listed_deck(client, "league-book")?;

    client.click(press("Header(Nav(0))"))?;
    client.wait_until("Play", |s| s.control("Ranked(Open)").is_some())?;
    let reply = client
        .devctl()
        .post("shell", &json!({"hosted_room":"two"}))?;
    anyhow::ensure!(reply["hosted_room"] == true, "isolated room unavailable");
    client.wait_until("the host's deck slot", |s| {
        s.control("Room(RoomDeckPicker(0))").is_some()
    })?;
    client.click(press("Room(RoomDeckPicker(0))"))?;
    client.wait_until("the seat's deck picker", |s| {
        s.control("DeckPicker(ToggleColor(2))").is_some()
    })?;
    client.click(press("DeckPicker(ToggleColor(2))"))?;
    client.wait_until("the blue deck in the room", |s| {
        s.shows("Sternenmeer") && !s.shows("Waldwache")
    })?;
    client.hover(text("Sternenmeer"))?;
    capture_rated_tile(client, "Room(RoomDeck(", "league-room-picker")
}

// The book draws the league as a crest without words, so what can be read of
// the recorded rating is its score: in the deck's own row, and on the facing
// page once the row is pointed at.
fn capture_listed_deck(client: &mut Client, name: &str) -> Result<()> {
    client.hover(at(4., 4.))?;
    let list = client.settled()?;
    // The deck pointed at is named on the facing page too: the list is on the
    // left.
    let title = list
        .nodes()
        .iter()
        .filter(|n| !n.hidden && n.text.as_deref() == Some("Sternenmeer"))
        .map(|n| n.rect)
        .min_by(|a, b| a.x.total_cmp(&b.x))
        .ok_or_else(|| anyhow::anyhow!("{name}: Sternenmeer is not listed"))?;
    let (x, y) = title.centre();
    let middle = list.window().centre().0;
    let pencil = list
        .controls()
        .iter()
        .find(|c| {
            c.press.starts_with("Decks(Edit(")
                && c.rect.centre().0 < middle
                && c.rect.y <= y
                && y <= c.rect.bottom()
        })
        .ok_or_else(|| anyhow::anyhow!("{name}: no way to edit the deck beside {title}"))?
        .press
        .clone();
    let pointed = |s: &Screen| {
        s.controls()
            .iter()
            .any(|c| c.press == pencil && c.rect.contains(&title, 1.))
    };
    // A second click on a pointed row would open the editor.
    if !pointed(&list) {
        client.click(at(x, y))?;
        client.wait_until("the deck on the facing page", pointed)?;
    }
    client.hover(at(4., 4.))?;
    let screen = client.settled()?;
    let row = screen
        .controls()
        .iter()
        .find(|c| c.press == pencil && c.rect.contains(&title, 1.))
        .ok_or_else(|| anyhow::anyhow!("{name}: the pointed row opens nothing"))?;
    let scored = |inside: bool| {
        screen.nodes().iter().enumerate().any(|(i, node)| {
            !node.hidden
                && node.text.as_deref().is_some_and(|t| t.contains("1.463"))
                && if inside {
                    row.rect.contains(&node.rect, 1.)
                } else {
                    node.rect.x >= row.rect.right()
                }
                && screen.window().contains(&node.rect, 1.)
                && screen.clipped_by(i).is_none()
        })
    };
    anyhow::ensure!(scored(true), "{name}: no score inside the row {}", row.rect);
    anyhow::ensure!(scored(false), "{name}: no score on the facing page");
    capture(client, name)
}

// A badge in a tooltip, on another deck or outside the scroll viewport
// cannot stand in for the one beside the deck's own title.
fn capture_rated_tile(client: &mut Client, action: &str, name: &str) -> Result<()> {
    client.hover(at(4., 4.))?;
    let screen = client.settled()?;
    let title = screen.locate(&text("Sternenmeer"))?;
    let tile = screen
        .controls()
        .iter()
        .find(|c| c.press.starts_with(action) && c.rect.contains(&title, 1.))
        .ok_or_else(|| anyhow::anyhow!("{name}: missing deck tile around {title}"))?;
    anyhow::ensure!(
        screen.nodes().iter().enumerate().any(|(i, node)| {
            !node.hidden
                && matches!(node.text.as_deref(), Some("Gold II" | "Gold II · 1463 Elo"))
                && tile.rect.contains(&node.rect, 1.)
                && screen.window().contains(&node.rect, 1.)
                && screen.clipped_by(i).is_none()
        }),
        "{name}: Sternenmeer must show Gold II inside {}",
        tile.rect
    );
    capture(client, name)
}

fn check_mana_keys(client: &mut Client) -> Result<()> {
    let key = |bit| press(format!("DeckPicker(ToggleColor({bit}))"));
    let initial = client.settled()?;
    let mut previous_right = 0.;
    for bit in [1, 2, 4, 8, 16, 32] {
        let rect = initial.locate(&key(bit))?;
        anyhow::ensure!(rect.x >= previous_right && rect.w >= 24. && rect.h >= 24.);
        previous_right = rect.x + rect.w;
    }
    client.click(key(8))?;
    client.wait_until("red leaves only Morgenrot", |s| {
        !s.shows("Waldwache") && s.shows("Morgenrot")
    })?;
    client.hover(at(4., 4.))?;
    client.settled()?;
    capture(client, "mana-filter")?;
    client.click(key(32))?;
    client.wait_until("neither Standard deck is colourless", |s| {
        s.control("DeckPicker(ToggleColor(32))").is_some()
            && !s
                .controls()
                .iter()
                .any(|c| c.press.starts_with("Ranked(Deck("))
    })?;
    client.click(key(16))?;
    client.wait_until("green replaces the colourless filter", |s| {
        s.shows("Waldwache")
    })?;
    client.click(key(16))?;
    client.settled()?;
    Ok(())
}

/// Records `duration_ms` of real frames while `act` runs, waits for the
/// recording to finish and returns its directory, for `baylee-tools
/// recording encode --diff` to compare neighbouring frames.
fn recorded(
    client: &mut Client,
    duration_ms: u32,
    fps: u32,
    act: impl FnOnce(&mut Client) -> Result<()>,
) -> Result<String> {
    client.devctl().post(
        "recording/start",
        &json!({"duration_ms": duration_ms, "fps": fps}),
    )?;
    act(client)?;
    let deadline =
        std::time::Instant::now() + Duration::from_millis(u64::from(duration_ms) + 20_000);
    loop {
        let status = client
            .devctl()
            .get("recording/status", Duration::from_secs(5))?;
        let summary = status.get("recording").unwrap_or(&status);
        match summary["phase"].as_str() {
            Some("complete") => {
                return Ok(summary["directory"].as_str().unwrap_or_default().to_owned());
            }
            Some("failed" | "cancelled") => anyhow::bail!("recording ended: {status}"),
            _ if std::time::Instant::now() > deadline => {
                anyhow::bail!("recording did not finish: {status}")
            }
            _ => std::thread::sleep(Duration::from_millis(200)),
        }
    }
}

/// The first text node that reads `words`, and whether a scroll hides it.
fn first_text(screen: &Screen, words: &str) -> Option<(Rect, bool)> {
    screen
        .nodes()
        .iter()
        .enumerate()
        .find(|(_, node)| !node.hidden && node.text.as_deref() == Some(words))
        .map(|(index, node)| (node.rect, screen.scrolled_away(index)))
}

/// The AI players' pieces, held still and photographed: the ladder filtered
/// to AIs from deep in a long list, an AI's profile, the countdown fading in,
/// the one click to people only, and the match found when the fixture seats
/// an AI. The recordings' directories are written beside the screenshots.
#[test]
#[ignore = "opens a passive client window: cargo dev e2e"]
fn ranked_ai_players_hold_still_on_the_page() {
    let fixture = PublicLadder::new();
    let launch = Launch::new()
        .viewport(Viewport::LAPTOP)
        .lang("de")
        .env("BAYLEE_CENTRAL_DEV_ENDPOINT", &fixture.origin)
        .env("BAYLEE_E2E_RANKED_FIXTURE", "1");
    e2e::run_with(launch, |client| {
        let seeded = client
            .devctl()
            .post("shell", &json!({ "ranked_lobby": true }))?;
        anyhow::ensure!(seeded["ranked_lobby"] == true, "fixture scene was refused");
        client.wait_until("the lobby at rest", |s| {
            s.control("Ranked(Open)").is_some()
                && s.at_rest()
                && !s.flag("/account/entrance_active")
                && !s.flag("/account/journey_active")
        })?;
        client.click(press("Ranked(Open)"))?;
        client.wait_until("the Standard ladder", |s| {
            s.shows("Mistral-01") && s.control("Ranked(Join)").is_some()
        })?;
        let mut notes = Vec::new();
        // Deep in the long list, then the short list of AIs: its rows show.
        client.scroll(text("Mistral-01#0001"), 24.0)?;
        client.wait_until("the first player scrolled away", |s| {
            first_text(s, "Mistral-01#0001").is_some_and(|(_, away)| away)
        })?;
        let filter = recorded(client, 2500, 12, |client| {
            client.click(press("Ranked(Players(Ai))"))?;
            client.wait_until("only AIs, in view", |s| {
                !s.shows("Mistral-02")
                    && s.shows("Haus-KI · Expert")
                    && first_text(s, "KI-Spieler-04").is_some_and(|(_, away)| !away)
            })?;
            Ok(())
        })?;
        notes.push(format!("filter: {filter}"));
        capture(client, "ranked-board-ai-from-deep")?;
        // An AI's profile says what it is.
        let screen = client.screen()?;
        let (row, _) = first_text(&screen, "KI-Spieler-04").expect("an AI row, by its name");
        let (x, y) = row.centre();
        client.click(at(x, y))?;
        client.wait_until("the AI's profile, its name with its badge", |s| {
            s.shows("Ein KI-Spieler. Er spielt aus seiner eigenen Sicht")
                && s.shows("KI-Spieler-04")
                && s.shows("Haus-KI · Expert")
        })?;
        capture(client, "ranked-profile-ai")?;
        client.press(Key::named("Escape"))?;
        client.wait_until("back on the ladder", |s| !s.shows("Ein KI-Spieler."))?;
        // The first search: the switch off, then the countdown fading in.
        client.click(press("Ranked(Opponents(Any))"))?;
        client.wait_until("the switch off", |s| {
            s.control("Ranked(Opponents(People))").is_some()
        })?;
        capture(client, "ranked-opponents-switch-off")?;
        let fade = recorded(client, 6000, 12, |client| {
            client.click(press("Ranked(Join)"))?;
            client.wait_for("the countdown", Duration::from_secs(10), |s| {
                s.shows("KI-Gegner in")
            })?;
            Ok(())
        })?;
        notes.push(format!("fade-in: {fade}"));
        capture(client, "ranked-countdown")?;
        let people = recorded(client, 2000, 12, |client| {
            client.click(press("Ranked(PeopleOnly)"))?;
            client.wait_until("people only", |s| !s.shows("KI-Gegner in"))?;
            Ok(())
        })?;
        notes.push(format!("people-only: {people}"));
        capture(client, "ranked-people-only")?;
        // The switch off again: the search takes every AI, the fixture seats
        // a language model after the countdown, and the match found names it
        // with its badge.
        client.click(press("Ranked(Opponents(Any))"))?;
        client.wait_for("the match found", Duration::from_secs(30), |s| {
            s.shows("Gegner für Standard gefunden")
                && s.shows("KI-Haiku-Hoch")
                && s.shows("Claude Haiku · Hoch")
        })?;
        capture(client, "ranked-match-found")?;
        let dir = client.dir().join("recordings.txt");
        std::fs::write(&dir, notes.join("\n"))?;
        Ok(())
    });
}

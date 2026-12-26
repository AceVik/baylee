//! What a client's profile is made from: the scenes a person spends time in,
//! on this machine's window and GPU, through the harness (`dev-control`).
//!
//! The weight lies where it stutters: the deck builder on a list of five hundred
//! cards, long friend and chat lists, a huge stack, and whole games. Lobby,
//! settings, a full board and a replay go with them, so that the profile covers
//! the client and not a corner of it.
//!
//! Every scene is fixed: a seed for the game, generated data for the lists. A
//! step that cannot be taken fails the scene, and a failed scene stops the
//! build: a profile of half the client is not what the training promises. A
//! scene ends by the client closing itself, which is what writes its counts.

use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
    thread::sleep,
    time::{Duration, Instant},
};

use anyhow::{Context as _, Result, bail};
use baylee_client_e2e::prelude::*;
use serde_json::{Value, json};

/// The seed of every game, so that a scene plays the same game again.
pub(super) const SEED: &str = "424242";
/// Seconds without a request after which a client closes itself. Longer than
/// any pause in a scene, or the scene loses its client.
const IDLE_EXIT_SECS: &str = "12";
/// How long a closing client may take.
const CLOSING: Duration = Duration::from_secs(60);

/// How many pixels the scenes draw and the time they give a game, by the
/// renderer this machine draws with ([`Pace::of`]).
///
/// A software rasteriser draws a few frames a second where a GPU draws sixty
/// (lavapipe in a Linux VM; WARP on Windows on Arm took about ten seconds a
/// harness step at 1440 × 900, 04.12.2026), and every click, scroll and
/// reading of the harness waits for a frame. The scenes take the same steps
/// there and lay out the same 1440 × 900 window, in logical pixels; it is
/// drawn at scale 0.5, a quarter of the pixels (`BAYLEE_DEV_SCALE`, which the
/// layout never reads), and a game gets more time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Pace {
    /// The window's scale factor (`BAYLEE_DEV_SCALE`): physical pixels per
    /// logical one.
    pub scale: &'static str,
    /// A game that shows nothing new for this long has a question the scene
    /// cannot answer.
    pub stuck: Duration,
    /// The longest a whole game may take before the scene gives up on it.
    pub game: Duration,
}

impl Pace {
    /// On a GPU: a whole game takes two to five minutes, an instrumented
    /// client is slower.
    pub const GPU: Self = Self {
        scale: "1",
        stuck: Duration::from_secs(45),
        game: Duration::from_secs(600),
    };
    /// On a CPU adapter.
    pub const SOFTWARE: Self = Self {
        scale: "0.5",
        stuck: Duration::from_mins(3),
        game: Duration::from_mins(60),
    };

    /// The pace for the adapter a client's `/health` names: [`Self::SOFTWARE`]
    /// where it says the adapter rasterises on the CPU, else [`Self::GPU`].
    pub fn of(health: &Value) -> Self {
        if health["adapter"]["software"] == Value::Bool(true) {
            Self::SOFTWARE
        } else {
            Self::GPU
        }
    }

    /// The pace of the running `client`'s adapter.
    pub fn asked(client: &Client) -> Result<Self> {
        Ok(Self::of(
            &client.devctl().get("health", Duration::from_secs(10))?,
        ))
    }
}

type Scene = fn(&Client, &Path, Pace) -> Result<()>;

const SCENES: [(&str, Scene); 5] = [
    ("the lobby and the settings", lobby_and_settings),
    ("the deck builder", deck_builder),
    ("long lists", long_lists),
    ("a whole game, a huge stack and a replay", whole_game),
    ("a full board", full_board),
];

/// Plays the scene at `only`, or every scene, each in a client of its own, into
/// `raw`.
pub fn scenes(
    root: &Path,
    client: &Path,
    raw: &Path,
    work: &Path,
    only: Option<usize>,
) -> Result<()> {
    let pace = warm_up(client, work)?;
    for (at, (name, scene)) in SCENES.iter().enumerate() {
        if only.is_some_and(|only| only != at) {
            continue;
        }
        println!("training on {name}");
        let dir = work.join(at.to_string());
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("config/baylee"))?;
        if *name == "the deck builder" {
            fs::write(
                dir.join("config/baylee/offline-decks.json"),
                big_list(root)?,
            )?;
        }
        let mut launch = Launch::new()
            .env("BAYLEE_DEV_SCALE", pace.scale)
            .env(
                "LLVM_PROFILE_FILE",
                &raw.join("%m_%p.profraw").to_string_lossy(),
            )
            .env("BAYLEE_DEV_IDLE_EXIT", IDLE_EXIT_SECS)
            .env("BAYLEE_DEV_SEED", SEED);
        if *name == "a full board" {
            launch = launch.env("BAYLEE_DEV_SEAT_BOARD", &board(root)?);
        }
        let running = Client::start(client, &launch, &dir)?;
        scene(&running, root, pace).with_context(|| format!("{name}: {}", last_state(&running)))?;
        running.finish(CLOSING)?;
    }
    Ok(())
}

/// Frames a warming client draws before its shaders count as compiled.
const WARM_FRAMES: u64 = 240;
/// How long a fresh build may take to draw them.
const WARMING: Duration = Duration::from_secs(300);

/// Starts the fresh build once without a scene and waits until it draws
/// steadily, then stops it. A new binary's first window compiles its shaders,
/// and on a busy machine that held its first frames past the ten seconds the
/// harness waits for an answer, so the first scene stopped before it began
/// (27.11.2026); the scenes then find the shaders cached. Its counts are not
/// kept: it is stopped, not closed, and writes them nowhere the merge reads.
///
/// It lays out the scenes' window and draws it at [`Pace::SOFTWARE`]'s
/// scale: the number of pixels compiles no other shader, and on a software
/// rasteriser more of them only draw the frames slower. What it answers is
/// the scenes' [`Pace`], from the adapter its `/health` names.
fn warm_up(client: &Path, work: &Path) -> Result<Pace> {
    let dir = work.join("warm-up");
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir)?;
    let port = std::net::TcpListener::bind("127.0.0.1:0")?
        .local_addr()?
        .port();
    let mut child = std::process::Command::new(client)
        .env("XDG_CONFIG_HOME", dir.join("config"))
        .env("XDG_CACHE_HOME", dir.join("cache"))
        .env("XDG_DATA_HOME", dir.join("data"))
        .env("LLVM_PROFILE_FILE", dir.join("%m_%p.profraw"))
        .env("BAYLEE_DEV_CONTROL", port.to_string())
        .env("BAYLEE_DEV_PASSIVE", "1")
        .env("BAYLEE_DEV_SOUND", "")
        .env("BAYLEE_DEV_IDLE_EXIT", "60")
        .env("BAYLEE_DEV_SCALE", Pace::SOFTWARE.scale)
        .env("BAYLEE_DEV_WINDOW", Launch::new().opens_at().spelled())
        .env("BAYLEE_GATEWAY", "http://127.0.0.1:9")
        .env("BAYLEE_UPDATE_API", "http://127.0.0.1:9/updates-disabled")
        .stdin(std::process::Stdio::null())
        .stdout(fs::File::create(dir.join("client.stdout.log"))?)
        .stderr(fs::File::create(dir.join("client.stderr.log"))?)
        .spawn()
        .with_context(|| format!("starting {}", client.display()))?;
    let harness = baylee_client_e2e::Devctl::new(port);
    let started = Instant::now();
    let warm = loop {
        let health = harness.get("health", Duration::from_secs(2)).ok();
        let frame = health.as_ref().and_then(|health| health["frame"].as_u64());
        if let Some(health) = health.filter(|_| frame.is_some_and(|frame| frame >= WARM_FRAMES)) {
            break Ok(health);
        }
        if let Ok(Some(status)) = child.try_wait() {
            break Err(anyhow::anyhow!(
                "the client exited while warming ({status})"
            ));
        }
        if started.elapsed() > WARMING {
            break Err(anyhow::anyhow!(
                "the client drew no {WARM_FRAMES} frames within {WARMING:?}"
            ));
        }
        linger(1.0);
    };
    let _ = child.kill();
    let _ = child.wait();
    let health = warm?;
    let pace = Pace::of(&health);
    println!(
        "warmed up in {:.0} s on {}: scenes drawn at scale {}, a game may stand {:?} \
         and last {:?}",
        started.elapsed().as_secs_f32(),
        health["adapter"]["name"]
            .as_str()
            .unwrap_or("an unnamed adapter"),
        pace.scale,
        pace.stuck,
        pace.game,
    );
    Ok(pace)
}

/// What the client stood at, for a scene's failure.
fn last_state(client: &Client) -> String {
    client.screen().map_or_else(
        |why| format!("no state: {why}"),
        |screen| {
            let names: Vec<&str> = screen
                .controls()
                .iter()
                .take(30)
                .map(|control| control.press.as_str())
                .collect();
            format!(
                "phase {}, question {}, controls {names:?}",
                screen.at("/phase"),
                question(&screen)
            )
        },
    )
}

fn linger(seconds: f32) {
    sleep(Duration::from_secs_f32(seconds));
}

/// Moves over the window's middle, which is what a person's hand does.
fn stir(client: &Client) -> Result<()> {
    let window = client.screen()?.window();
    let (x, y) = window.centre();
    for step in 0_u8..12 {
        client.hover(at(x + f32::from(step) * 9.0, y - f32::from(step) * 5.0))?;
        linger(0.1);
    }
    Ok(())
}

/// The deck list, a chapter of the profile book, among the header's ways.
const DECKS: &str = "Header(Nav(1))";

/// Goes to the lobby's home, where the header names every page. A page under
/// it (the house's, the guest book, the decks) draws one plate back in their
/// place, so the way home is that plate, as often as it takes.
fn home(client: &Client) -> Result<Screen> {
    let home = |s: &Screen| s.at_rest() && s.control(DECKS).is_some();
    let back = |s: &Screen| {
        ["Play(Step)", "Header(Nav(0))", "Hub(Book(Open))"]
            .into_iter()
            .find(|plate| s.control(plate).is_some())
    };
    for _ in 0..6 {
        let here = client.wait_until("the lobby or a way back to it", |s| {
            home(s) || (s.at_rest() && back(s).is_some())
        })?;
        if home(&here) {
            return Ok(here);
        }
        let plate = back(&here).context("no way back to the lobby")?;
        client.click(press(plate))?;
        linger(1.0);
    }
    bail!("the lobby's home was not reached")
}

/// Opens the page of one of the header's pills from the lobby's home.
fn open_page(client: &Client, pill: &str) -> Result<()> {
    home(client)?;
    client.click(press(pill))
}

fn open_the_decks(client: &Client) -> Result<()> {
    open_page(client, DECKS)?;
    client.wait_until("the decks", |s| s.control("Decks(NewDeck)").is_some())?;
    Ok(())
}

fn lobby_and_settings(client: &Client, _root: &Path, _pace: Pace) -> Result<()> {
    stir(client)?;
    client.play_offline()?;
    stir(client)?;
    let lobby = home(client)?;
    stir(client)?;
    // The pills beside Play and Decks: as many as this build's header has (the
    // replays on a desktop), not a count that a header's polish can outdate.
    let mut further: Vec<String> = lobby
        .controls()
        .iter()
        .map(|control| control.press.clone())
        .filter(|press| {
            press.starts_with("Header(Nav(") && !["Header(Nav(0))", DECKS].contains(&press.as_str())
        })
        .collect();
    further.sort_unstable();
    further.dedup();
    open_the_decks(client)?;
    client.click(press("Decks(Tab(House))"))?;
    linger(1.5);
    client.click(press("Decks(Tab(Mine))"))?;
    linger(1.0);
    // The decks are a chapter of the profile book: every leaf it has turns once,
    // by the digits its bookmarks answer. A guest's book has fewer than six, and
    // a digit past its last one turns nothing.
    for bookmark in 1..=6 {
        client.press(bookmark.to_string().as_str())?;
        linger(1.5);
    }
    for pill in further {
        open_page(client, &pill)?;
        linger(2.0);
    }
    home(client)?;
    linger(1.5);
    client.click(press("Settings(OpenSettings)"))?;
    client.wait_until("the settings", |s| {
        s.control("Settings(CloseSettings)").is_some()
    })?;
    let (x, y) = client.screen()?.window().centre();
    for _ in 0..12 {
        client.scroll(at(x, y), 3.0)?;
        linger(0.2);
    }
    client.click(press("Settings(CloseSettings)"))?;
    linger(1.0);
    Ok(())
}

/// A list of four hundred cards with a sideboard of a hundred, taken at even
/// steps through the pool.
fn big_list(root: &Path) -> Result<String> {
    let pool = fs::read_to_string(root.join("data/card-pool.txt")).context("the card pool")?;
    let names: Vec<&str> = pool
        .lines()
        .filter(|line| !line.starts_with('#') && !line.trim().is_empty())
        .collect();
    let spread = |count: usize, shift: usize| -> Vec<String> {
        (0..count)
            .map(|n| {
                format!(
                    "1 {}",
                    names[(n * names.len() / count + shift) % names.len()]
                )
            })
            .collect()
    };
    let deck = json!({"decks": [{
        "id": "01a1b26d-05a2-7725-981c-481ce41a0ffe",
        "account_id": "offline",
        "name": "Big list",
        "cards": spread(400, 0),
        "sideboard": spread(100, 7),
        "commanders": [],
        "format": "commander",
        "sleeve": null,
        "playmat": null,
        "updated_at": 1_793_995_191,
    }]});
    Ok(deck.to_string())
}

fn deck_builder(client: &Client, _root: &Path, _pace: Pace) -> Result<()> {
    client.play_offline()?;
    open_the_decks(client)?;
    let list = client
        .screen()?
        .controls()
        .iter()
        .find(|control| control.press.starts_with("Decks(Edit("))
        .map(|control| control.press.clone())
        .context("no list to edit")?;
    client.click_first(&list)?;
    client.wait_until("the builder", |s| {
        s.control("Build(CloseBuilder)").is_some()
    })?;
    linger(3.0);
    for round in 0..3 {
        client.click(press("Build(FocusBuild(Search))"))?;
        for word in ["sol", "drag", "t:elf"] {
            client.type_text(word)?;
            linger(0.5);
            for _ in 0..word.len() {
                client.press("Backspace")?;
                linger(0.1);
            }
        }
        client.press("Escape")?;
        for colour in ["W", "U", "B", "R", "G"] {
            let toggle = format!("Build(ToggleColor('{colour}'))");
            client.click(press(toggle.as_str()))?;
            linger(0.4);
            client.click(press(toggle.as_str()))?;
            linger(0.2);
        }
        for tab in ["Side", "Stats", "Main"] {
            client.click(press(format!("Build(SetTab({tab}))")))?;
            linger(0.6);
        }
        client.click(press("Build(CycleSort)"))?;
        linger(0.5);
        for view in ["Grid", "Compact", "List"] {
            client.click(press(format!("Build(SetPoolView({view}))")))?;
            linger(0.6);
        }
        let window = client.screen()?.window();
        for side in [0.25, 0.75] {
            for step in 0_u8..30 {
                let y = window.h * (0.3 + 0.015 * f32::from(step));
                client.hover(at(window.w * side, y))?;
                client.scroll(at(window.w * side, y), if round == 1 { -1.0 } else { 1.0 })?;
            }
            linger(0.5);
        }
        add_and_take_away(client)?;
    }
    client.hover(at(1.0, 1.0))?;
    linger(1.0);
    Ok(())
}

fn add_and_take_away(client: &Client) -> Result<()> {
    // Each add is chosen from the screen as it stands after the one before:
    // an add can raise a notice over the pool and move its rows, and a list
    // read once beforehand then named a row no longer drawn (0.3.3-beta.o1's
    // training stopped at "Build(AddFromPool(…)) is not on screen").
    let mut pressed: Vec<String> = Vec::new();
    for _ in 0..4 {
        let screen = client.screen()?;
        if let Some(cross) = screen.notice_cross() {
            client.click(press(cross.press.clone()))?;
            linger(0.3);
            continue;
        }
        let Some(add) = screen
            .controls()
            .iter()
            .map(|control| control.press.clone())
            .find(|press| press.starts_with("Build(AddFromPool(") && !pressed.contains(press))
        else {
            break;
        };
        client.click(press(add.clone()))?;
        pressed.push(add);
        linger(0.5);
    }
    // The rows drawn now, not fixed ones: the list scrolls, and since the
    // builder fits 1280 × 720 (e5642b8a7) the scrolling above leaves its
    // first rows out of sight, where row 3 stopped 0.2.4-beta.o1's training.
    let (first, second) = two_rows_drawn(&client.screen()?)?;
    for edit in [
        format!("Build(AddRow({first}))"),
        format!("Build(RemoveRow({first}))"),
        format!("Build(RemoveRow({second}))"),
    ] {
        client.click(press(edit))?;
        linger(0.5);
    }
    Ok(())
}

/// The two lowest deck rows with both their buttons on screen.
fn two_rows_drawn(screen: &Screen) -> Result<(u32, u32)> {
    let row = |prefix: &str, press: &str| -> Option<u32> {
        press.strip_prefix(prefix)?.strip_suffix("))")?.parse().ok()
    };
    let controls = screen.controls();
    let removable: std::collections::BTreeSet<u32> = controls
        .iter()
        .filter_map(|control| row("Build(RemoveRow(", &control.press))
        .collect();
    let mut rows = controls
        .iter()
        .filter_map(|control| row("Build(AddRow(", &control.press))
        .filter(|at| removable.contains(at))
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter();
    match (rows.next(), rows.next()) {
        (Some(first), Some(second)) => Ok((first, second)),
        _ => bail!("fewer than two deck rows with their buttons on screen"),
    }
}

fn long_lists(client: &Client, _root: &Path, _pace: Pace) -> Result<()> {
    client.play_offline()?;
    // Offline, the seed stands up the harness's own social session first.
    seed(client, &json!({"friends": 500, "lines": 450}))?;
    client.wait_until("the contacts in the header", |s| {
        s.control("Header(Friends)").is_some()
    })?;
    client.click(press("Header(Friends)"))?;
    linger(1.5);
    if client.screen()?.control("GotIt").is_some() {
        client.click(press("GotIt"))?;
        linger(0.5);
    }
    let window = client.screen()?.window();
    let (x, y) = (window.w - 170.0, window.h * 0.6);
    for _ in 0..2 {
        for direction in [1.0, -1.0] {
            for _ in 0..80 {
                client.scroll(at(x, y), direction * 2.0)?;
            }
            linger(0.5);
        }
    }
    client.click(press("Find"))?;
    linger(0.3);
    for word in ["Friend 1", "Friend 42"] {
        client.type_text(word)?;
        linger(0.5);
        for _ in 0..word.len() {
            client.press("Backspace")?;
            linger(0.1);
        }
    }
    client.press("Escape")?;
    client.click(press("Header(Friends)"))?;
    linger(1.0);
    Ok(())
}

fn seed(client: &Client, what: &Value) -> Result<()> {
    let answer = client.devctl().post("seed", what)?;
    if answer.get("ok") != Some(&Value::Bool(true)) {
        bail!("the seed was refused: {answer}");
    }
    Ok(())
}

/// The kind of question on the table: the first key of `interaction.pending`.
fn question(screen: &Screen) -> String {
    let pending = screen.at("/interaction/pending");
    pending
        .as_object()
        .and_then(|fields| fields.keys().next().cloned())
        .or_else(|| pending.as_str().map(str::to_owned))
        .unwrap_or_default()
}

/// Plays until the game is over: lands and spells where it can, every attacker
/// and a block, and an answer to whatever is asked. The moves need not be good;
/// they have to go through the code a player's moves go through.
///
/// What `along` does between two answers is the scene's own (a seeded stack,
/// the chat read tab by tab) and holds the game still on purpose, so its time
/// counts neither towards [`Pace::stuck`] nor towards [`Pace::game`]. It used
/// to: on lavapipe reading the chat at turn 6 took longer than the 45 s by
/// itself, and the game "stood still at turn 6" every run; on WARP it took
/// the rest of the 600 s, and the game ended there without an end screen
/// (04.12.2026).
pub(super) fn play(
    client: &Client,
    pace: Pace,
    mut along: impl FnMut(&Screen) -> Result<()>,
) -> Result<()> {
    let mut started = Instant::now();
    let mut tried: Vec<u64> = Vec::new();
    let mut spells = 0;
    let mut turn = 0;
    let mut asked = BTreeMap::new();
    let mut moved = (Value::Null, Instant::now());
    while started.elapsed() < pace.game {
        let screen = client.screen()?;
        if screen.at("/view/seq") != &moved.0 {
            moved = (screen.at("/view/seq").clone(), Instant::now());
        } else if moved.1.elapsed() > pace.stuck {
            bail!(
                "the game stands still at turn {turn}: {asked:?}, {}, browser {}, armed {}, \
                 mana run {}, outbox {}, error {}, arrangement {}, buttons {}",
                screen.at("/interaction/pending"),
                screen.at("/browser"),
                screen.at("/armed"),
                screen.at("/mana_run"),
                screen.at("/outbox"),
                screen.at("/last_error"),
                screen.at("/arrangement"),
                screen.at("/buttons")
            );
        }
        if screen.at("/phase") != "Playing" {
            println!("  played to turn {turn}, {spells} spells tried: {asked:?}");
            return Ok(());
        }
        *asked.entry(question(&screen)).or_insert(0_u32) += 1;
        if screen.at("/view/turn").as_u64() != Some(turn) {
            turn = screen.at("/view/turn").as_u64().unwrap_or(0);
            spells += tried.len();
            tried.clear();
        }
        let own = Instant::now();
        along(&screen)?;
        let own = own.elapsed();
        moved.1 += own;
        started += own;
        let tries = asked.get(&question(&screen)).copied().unwrap_or(0);
        if moved.1.elapsed() > Duration::from_secs(8) {
            client.press("Escape")?;
        }
        answer(client, &screen, &mut tried, tries)?;
        linger(0.2);
    }
    println!("  stopped at turn {turn}: {asked:?}");
    Ok(())
}

fn answer(client: &Client, screen: &Screen, tried: &mut Vec<u64>, tries: u32) -> Result<()> {
    let mine = screen.at("/view/active") == &screen.at("/view/seat").clone();
    match question(screen).as_str() {
        "" => {}
        "Mulligan" => client.press("K")?,
        // A chooser the client opens itself, before the engine asks anything.
        "Priority" if dialog_row(screen, 0).is_some() => pick_something(client, screen, tries)?,
        "Priority" => {
            let legal = screen.at("/interaction/pending/Priority/legal");
            let main = screen.at("/view/step") == "Main" && mine;
            let empty = screen
                .at("/view/stack")
                .as_array()
                .is_some_and(Vec::is_empty);
            let land = legal["lands"][0].as_u64();
            let hand: Vec<_> = screen.cards_in("hand").collect();
            let spell = hand.iter().find(|card| !tried.contains(&card.object));
            match (main && empty, land, spell) {
                (true, Some(land), _) => {
                    let card = hand.iter().find(|card| card.object == land);
                    if let Some(card) = card {
                        let (x, y) = card.rect.centre();
                        client.click(at(x, y))?;
                    } else {
                        client.press("Space")?;
                    }
                }
                (true, None, Some(card)) if screen.at("/reachable").as_u64().unwrap_or(0) > 0 => {
                    tried.push(card.object);
                    let (x, y) = card.rect.centre();
                    client.click(at(x, y))?;
                }
                _ => client.press("Space")?,
            }
        }
        "ChooseAttackers" => {
            for card in own_side(screen).take(4) {
                let (x, y) = card.rect.centre();
                client.click(at(x, y))?;
            }
            client.press("Space")?;
            linger(0.2);
            if question(&client.screen()?) == "ChooseAttackers" {
                client.press("O")?;
            }
        }
        "ChooseBlockers" => {
            let attacker = screen
                .cards_in("table")
                .find(|card| card.rect.y < screen.window().h * 0.5);
            if let (Some(blocker), Some(attacker)) = (own_side(screen).next(), attacker) {
                let (x, y) = blocker.rect.centre();
                client.click(at(x, y))?;
                let (x, y) = attacker.rect.centre();
                client.click(at(x, y))?;
                client.press("Space")?;
            }
            linger(0.2);
            if question(&client.screen()?) == "ChooseBlockers" {
                client.press("O")?;
            }
        }
        "YesNo" => client.press("N")?,
        "DiscardChoice" => discard(client, screen)?,
        _ => pick_something(client, screen, tries)?,
    }
    Ok(())
}

/// Chooses as many cards as the question asks for, and confirms. It counts what
/// stands chosen after each click: a click on a chosen card takes it back, so
/// the first card again and again never reaches two.
fn discard(client: &Client, screen: &Screen) -> Result<()> {
    let asked = screen
        .at("/interaction/pending/DiscardChoice/count")
        .as_u64()
        .unwrap_or(1);
    for card in screen.cards_in("hand") {
        let chosen = client.screen()?.at("/interaction/selected").as_u64();
        if chosen.unwrap_or(0) >= asked {
            break;
        }
        let (x, y) = card.rect.centre();
        client.click(at(x, y))?;
        linger(0.2);
    }
    client.press("Space")
}

/// The row of a dialog to press on this try. The same row twice running, since a
/// row that casts arms first and sends on the second press; then the next, since
/// a row may offer what cannot be paid.
fn dialog_row(screen: &Screen, tries: u32) -> Option<(f32, f32)> {
    let buttons = screen.at("/buttons").as_array()?;
    let rows: Vec<&Value> = buttons
        .iter()
        .filter(|button| button["kind"] == "choice")
        .collect();
    let row = rows.get(usize::try_from(tries / 2).ok()? % rows.len().max(1))?;
    Some((row["at_x"].as_f64()? as f32, row["at_y"].as_f64()? as f32))
}

/// Answers a question this scene has no rule for, the way a person tries a dialog:
/// press a row where it draws rows, or take it as it stands, then pick with the
/// card cursor, then by number.
fn pick_something(client: &Client, screen: &Screen, tries: u32) -> Result<()> {
    if let Some((x, y)) = dialog_row(screen, tries) {
        client.click(at(x, y))?;
        linger(0.2);
        if client.screen()?.control("Confirm").is_some() {
            return client.click(press("Confirm"));
        }
        return Ok(());
    }
    let asked = &screen.at("/interaction/pending")[question(screen)];
    let least = asked["min"].as_u64().unwrap_or(1);
    let offered = asked["options"].as_array().map_or(&[][..], Vec::as_slice);
    let cards: Vec<&Card> = offered
        .iter()
        .filter_map(Value::as_u64)
        .filter_map(|object| screen.cards().iter().find(|card| card.object == object))
        .take(usize::try_from(least).unwrap_or(1))
        .collect();
    if tries.is_multiple_of(2) && !cards.is_empty() {
        for card in cards {
            let (x, y) = card.rect.centre();
            client.click(at(x, y))?;
        }
        linger(0.2);
        if client.screen()?.control("Confirm").is_some() {
            return client.click(press("Confirm"));
        }
        return client.press("Space");
    }
    match tries % 4 {
        0 if screen.control("Confirm").is_some() => client.click(press("Confirm"))?,
        0 => client.press("Space")?,
        1 => {
            client.press("E")?;
            client.press("Space")?;
        }
        2 => {
            client.press("D")?;
            client.press("E")?;
            client.press("Space")?;
        }
        _ => {
            client.press("Digit1")?;
            client.press("Space")?;
        }
    }
    Ok(())
}

/// This seat's permanents: the near half of the table.
fn own_side(screen: &Screen) -> impl Iterator<Item = &Card> {
    let middle = screen.window().h * 0.5;
    screen
        .cards_in("table")
        .filter(move |card| card.rect.y > middle)
}

fn whole_game(client: &Client, _root: &Path, pace: Pace) -> Result<()> {
    client.play_offline()?;
    seed(client, &json!({"lines": 450}))?;
    client.click(press("Play(PlayHouse)"))?;
    client.wait_for("the table", Duration::from_secs(90), |s| {
        s.in_duel() && s.at_rest() && s.cards_in("hand").next().is_some()
    })?;
    let mut stood = false;
    play(client, pace, |screen| {
        if stood || screen.at("/view/turn").as_u64().unwrap_or(0) < 6 {
            return Ok(());
        }
        if question(screen) != "Priority" {
            return Ok(());
        }
        stood = true;
        seed(client, &json!({"stack": 80}))?;
        linger(1.5);
        let window = screen.window();
        for _ in 0..30 {
            client.scroll(at(window.w * 0.82, window.h * 0.4), 2.0)?;
        }
        read_the_chat(client)
    })?;
    println!("  ended on {}", last_state(client));
    if client.screen()?.at("/phase") == "Playing" {
        bail!(
            "the game did not end within {:?}, the scene's own steps not counted, so there \
             is no end screen to replay from",
            pace.game
        );
    }
    // The end screen shows the whole log (the log's own panel is not opened
    // during the game: open, it held the game still).
    let shown = open_the_replay(client, pace)?;
    println!("  replay {}", shown.at("/replay"));
    // It opens paused on its first step; played, it draws the game again.
    client.press("Space")?;
    client.wait_for("the replay to play", pace.stuck, |s| {
        s.flag("/replay/playing")
    })?;
    for _ in 0..8 {
        linger(3.0);
        stir(client)?;
    }
    Ok(())
}

/// Presses the end screen's replay until the replay is on the table, and
/// answers the screen that shows it.
///
/// The press is repeated because the end screen answers none at first: its
/// ways out stand hidden while the last seat's burst crosses the board and
/// the sheet settles, and a press then is dropped
/// (`elimination::Bursts::waiting`, `return_trip::Exit::blocked`), while the
/// harness lists them from the first finished frame, where they have not yet
/// moved up to their place. The scene pressed once, at once, and then waited
/// for a replay that never began (19.12.2026). So each try reads the button
/// where it stands now, and the replay's own state says when it has begun:
/// the absence of the button says only that the end screen is gone.
///
/// Its time is [`Pace::stuck`]: the burst runs on frames, and a software
/// rasteriser draws few of them.
fn open_the_replay(client: &Client, pace: Pace) -> Result<Screen> {
    let deadline = Instant::now() + pace.stuck;
    let mut presses = 0_u32;
    loop {
        let screen = client.screen()?;
        if replay_shown(&screen) {
            return Ok(screen);
        }
        if Instant::now() >= deadline {
            bail!(
                "the replay was not on the table {:?} after the game ended, {presses} presses \
                 of its button: replay {}",
                pace.stuck,
                screen.at("/replay")
            );
        }
        // Only on the end screen: once it has gone, the same place is the
        // replay's table. The shell puts its buttons in the sheet a frame
        // after the sheet, so a reading without one waits for the next.
        if screen.at("/phase") == "Finished"
            && let Some((x, y)) = replay_button(&screen)
        {
            client.click(at(x, y))?;
            presses += 1;
        }
        linger(1.0);
    }
}

/// Where the end screen's own replay button stands: the one row of `/exits`
/// (the harness also lists it among the table's buttons, at the same place),
/// with a size, inside the window.
fn replay_button(screen: &Screen) -> Option<(f32, f32)> {
    let window = screen.window();
    screen
        .at("/exits")
        .as_array()?
        .iter()
        .filter(|row| row["press"] == "End(Replay)" && row["duel_exit"] == Value::Bool(true))
        .map(|row| {
            let number = |key: &str| row[key].as_f64().unwrap_or(0.0) as f32;
            Rect::around(number("at_x"), number("at_y"), number("w"), number("h"))
        })
        .find(|rect| !rect.is_empty() && window.contains(rect, 1.0))
        .map(|rect| rect.centre())
}

/// Whether a replay is on the table: loaded, with steps, and the table past
/// its opening.
fn replay_shown(screen: &Screen) -> bool {
    screen.at("/phase") == "Playing"
        && screen.at("/replay/steps").as_u64().unwrap_or(0) > 0
        && screen.at("/replay/loading").is_null()
}

/// Opens the chat over the table, reads every tab it draws, the lobby's long
/// one first, and shuts it.
fn read_the_chat(client: &Client) -> Result<()> {
    client.click(press("ToggleChat"))?;
    linger(1.0);
    if client.screen()?.control("GotIt").is_some() {
        client.click(press("GotIt"))?;
        linger(0.5);
    }
    let screen = client.screen()?;
    let window = screen.window();
    let drawn: BTreeSet<String> = screen
        .controls()
        .iter()
        .map(|control| control.press.clone())
        .filter(|press| press.starts_with("Tab("))
        .collect();
    if !drawn.contains("Tab(Fixed(Global))") {
        bail!("the chat draws no lobby tab: {drawn:?}");
    }
    let mut tabs: Vec<String> = drawn.into_iter().collect();
    tabs.sort_by_key(|tab| tab != "Tab(Fixed(Global))");
    for tab in tabs {
        client.click(press(tab))?;
        linger(0.8);
        for _ in 0..25 {
            client.scroll(at(window.w * 0.5, window.h * 0.5), 2.0)?;
        }
    }
    client.click(press("ToggleChat"))?;
    linger(0.8);
    Ok(())
}

/// The names of the acceptance decks, which every build can deal.
pub(super) fn board(root: &Path) -> Result<String> {
    let decks = fs::read_to_string(root.join("data/acceptance-decks.txt")).context("the decks")?;
    let mut names: Vec<&str> = decks
        .lines()
        .filter_map(|line| line.split_once(' '))
        .filter(|(count, _)| count.parse::<u32>().is_ok())
        .map(|(_, name)| name.trim())
        .collect();
    names.sort_unstable();
    names.dedup();
    let seated: Vec<String> = names
        .iter()
        .take(44)
        .map(|name| format!("0:{name}"))
        .collect();
    Ok(seated.join(";"))
}

fn full_board(client: &Client, _root: &Path, pace: Pace) -> Result<()> {
    client.play_offline()?;
    client.click(press("Play(PlayHouse)"))?;
    client.wait_for("the table", Duration::from_secs(90), |s| {
        s.in_duel() && s.at_rest() && s.cards_in("hand").next().is_some()
    })?;
    client.press("K")?;
    linger(2.0);
    let screen = client.screen()?;
    for card in screen.cards_in("table").step_by(3).take(12) {
        let (x, y) = card.rect.centre();
        client.hover(at(x, y))?;
        linger(0.7);
    }
    play(client, pace, |_| Ok(()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pace_follows_the_adapter_the_client_names() {
        let health = |adapter: Value| json!({"ok": true, "frame": 240, "adapter": adapter});
        let lavapipe = json!({
            "name": "llvmpipe (LLVM 20.1.2, 128 bits)",
            "backend": "Vulkan",
            "device_type": "Cpu",
            "software": true,
        });
        let gpu = json!({
            "name": "Apple M1 Max",
            "backend": "Metal",
            "device_type": "IntegratedGpu",
            "software": false,
        });
        assert_eq!(Pace::of(&health(lavapipe)), Pace::SOFTWARE);
        assert_eq!(Pace::of(&health(gpu)), Pace::GPU);
        // A client from before `/health` named its adapter, or one whose
        // renderer is not up yet: the pace the scenes always had.
        assert_eq!(Pace::of(&health(Value::Null)), Pace::GPU);
        assert_eq!(Pace::of(&json!({"ok": true, "frame": 240})), Pace::GPU);
    }

    /// The rows a client at 1440 × 900 answered on its first finished frame
    /// (19.12.2026): the sheet's own two ways out, which the harness also
    /// lists among the table's buttons.
    fn finished(exits: Value) -> Screen {
        let mut state = json!({
            "phase": "Finished",
            "replay": null,
            "buttons": [
                {"label": "End(Leave)", "at_x": 963.3, "at_y": 798.0, "w": 518.0, "h": 40.0},
                {"label": "End(Replay)", "at_x": 476.7, "at_y": 798.0, "w": 518.0, "h": 40.0},
            ],
        });
        state["exits"] = exits;
        Screen::new(state, (1440.0, 900.0))
    }

    #[test]
    fn the_replay_is_pressed_on_the_end_screens_own_button_where_it_stands() {
        let screen = finished(json!([
            {"press": "End(Leave)", "duel_exit": true, "at_x": 963.3, "at_y": 798.0, "w": 518.0, "h": 40.0},
            {"press": "End(Replay)", "duel_exit": true, "at_x": 476.7, "at_y": 798.0, "w": 518.0, "h": 40.0},
        ]));
        let (x, y) = replay_button(&screen).expect("the replay button");
        assert!(
            (x - 476.7).abs() < 0.01 && (y - 798.0).abs() < 0.01,
            "{x}, {y}"
        );
        // Not one the shell did not put on the sheet, nor one with no size
        // or outside the window.
        for row in [
            json!({"press": "End(Replay)", "duel_exit": false, "at_x": 476.7, "at_y": 798.0, "w": 518.0, "h": 40.0}),
            json!({"press": "End(Replay)", "duel_exit": true, "at_x": 476.7, "at_y": 798.0, "w": 0.0, "h": 0.0}),
            json!({"press": "End(Replay)", "duel_exit": true, "at_x": 476.7, "at_y": 990.0, "w": 518.0, "h": 40.0}),
        ] {
            assert_eq!(replay_button(&finished(json!([row]))), None);
        }
    }

    #[test]
    fn a_replay_is_shown_by_its_own_state_not_by_a_missing_button() {
        let replay = |phase: &str, steps: u64, loading: Value| {
            let state = json!({
                "phase": phase,
                "exits": null,
                "replay": {"step": 0, "steps": steps, "playing": false, "loading": loading},
            });
            replay_shown(&Screen::new(state, (1440.0, 900.0)))
        };
        assert!(replay("Playing", 8, Value::Null));
        // The table's opening, a record still loading, or one with nothing
        // in it: not yet.
        assert!(!replay("Opening", 8, Value::Null));
        assert!(!replay("Playing", 8, json!("Fetching")));
        assert!(!replay("Playing", 0, Value::Null));
        // The end screen gone with no replay after it (the lobby): no
        // button, and no replay either.
        let lobby = json!({"phase": "Closed", "exits": null, "replay": null});
        assert!(!replay_shown(&Screen::new(lobby, (1440.0, 900.0))));
        // The end screen still standing is not a replay.
        assert!(!replay_shown(&finished(json!([]))));
    }

    #[test]
    fn a_software_rasteriser_draws_fewer_pixels_and_gets_more_time() {
        let (gpu, software) = (Pace::GPU, Pace::SOFTWARE);
        let scale = |pace: Pace| pace.scale.parse::<f32>().expect("a number");
        // The client's own range for `BAYLEE_DEV_SCALE` (`devctl::window_scale`),
        // or it would ignore the override and draw every pixel.
        for pace in [gpu, software] {
            assert!((0.5..=4.0).contains(&scale(pace)), "{pace:?}");
        }
        assert!(scale(software) < scale(gpu));
        // The layout is the logical window, the same in both: the profile
        // trains the layout a desktop player sees.
        assert_eq!(Launch::new().opens_at(), Viewport::LAPTOP);
        assert!(software.stuck > gpu.stuck);
        assert!(software.game > gpu.game);
        assert!(software.stuck < software.game && gpu.stuck < gpu.game);
    }
}

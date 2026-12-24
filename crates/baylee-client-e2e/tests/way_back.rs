//! After a game between two people, one of them asks for the next one, and
//! the other, already in the lobby, goes back to the table by every way.
//!
//! These need the local guest stack of `tests/lost_connection.rs`
//! (`docs/dev/e2e.md` §"The way back to the table"):
//!
//! ```bash
//! BAYLEE_E2E_STACK_PORT=28776 cargo dev e2e way_back
//! ```
use anyhow::Context as _;
use baylee_client_e2e::{prelude::*, stack};
use std::time::Duration;

const LONG: Duration = Duration::from_secs(120);
const RETURN: &str = "Header(Return)";

/// How the other player goes back.
#[derive(Clone, Copy, Debug)]
enum Way {
    /// The brass tab in the head of the page.
    Tab,
    /// The painted table of the lobby's first page.
    Table,
    /// The key, from the deck library.
    Key,
    /// The brass tab of a client that was closed and opened meanwhile.
    Reopened,
    /// The gold pill of a phone, over an open header menu.
    Pill,
}

/// A game is on show. The last view of a game outlives it.
fn at_a_table(screen: &Screen) -> bool {
    screen.at("/phase") != "Closed"
}

/// The opening hand of a game, kept.
fn sit(client: &Client) -> Result<()> {
    client.wait_for("the opening hand", LONG, |s| {
        s.in_duel() && s.at_rest() && s.control("Keep").is_some()
    })?;
    client.press("K")?;
    Ok(())
}

/// The result, once its verdict has settled and its buttons listen.
fn result(client: &Client) -> Result<()> {
    client.wait_for("the result", LONG, |s| s.control("End(Leave)").is_some())?;
    std::thread::sleep(Duration::from_secs(4));
    client.settled()?;
    Ok(())
}

/// A guest on Play's step, with a deck of the house's.
fn come_in(client: &Client, name: &str) -> Result<()> {
    // On a busy machine the first press can meet the lobby still arriving.
    if client.enter_as_a_guest(name).is_err() {
        client.open_the_tables()?;
    }
    client.click(press("Play(House)"))?;
    let offered = |s: &Screen| s.control("Decks(AddAndUse(1))").is_some();
    client.wait_until("the house's decks", offered)?;
    client.settled()?;
    client.click(press("Decks(AddAndUse(1))"))?;
    client.wait_until("the chosen deck", |s| !offered(s))?;
    client.press(Key::named("Escape"))?;
    client.wait_until("Play's step again", |s| {
        s.at_rest() && s.control("Play(CreateTable)").is_some()
    })?;
    client.settled()?;
    Ok(())
}

/// Two guests at one table, playing.
fn play_together(host: &Client, other: &Client) -> Result<()> {
    come_in(host, "Arven")?;
    host.click(press("Play(CreateTable)"))?;
    host.click(press("Play(Players(2))"))?;
    host.click(press("Play(Open)"))?;
    host.wait_until("the host's room", |s| {
        s.control("Room(StartRoom(0))").is_some()
    })?;
    come_in(other, "Imke")?;
    other.wait_until("the host's table", |s| s.control("Play(Join(0))").is_some())?;
    other.click(press("Play(Join(0))"))?;
    let ready = "Room(Ready(0, true))";
    // Not the whole room: a deck's picture may take its time.
    other.steady_control(ready)?;
    other.click(press(ready))?;
    other.wait_until("the word to be given", |s| s.control(ready).is_none())?;
    host.steady_control("Room(StartRoom(0))")?;
    host.click(press("Room(StartRoom(0))"))?;
    Ok(())
}

/// The host gives up and asks for another game; the other one, who left, is
/// kept a chair at it.
fn ask_for_the_next(host: &Client, other: &Client) -> Result<()> {
    for client in [host, other] {
        sit(client)?;
    }
    // The table is still being laid while the hands are kept, and may miss
    // the first press on its menu.
    if host.concede().is_err() {
        host.concede()?;
    }
    result(other)?;
    other.click(press("End(Leave)"))?;
    other.wait_until("the lobby", |s| s.at_rest() && !at_a_table(s))?;
    result(host)?;
    host.click(press("End(PlayAgain)"))?;
    host.wait_until("the host's next room", |s| s.at_rest() && !at_a_table(s))?;
    Ok(())
}

fn go_back(other: &mut Client, launch: &Launch, way: Way) -> Result<()> {
    if matches!(way, Way::Reopened) {
        other.restart(launch)?;
        other.enter_as_the_kept_guest()?;
    }
    if matches!(way, Way::Pill) {
        other.resize(Viewport::PHONE)?;
    }
    other.wait_until("a way back", |s| s.control(RETURN).is_some())?;
    match way {
        Way::Tab | Way::Reopened => {}
        Way::Table => other.click(press("Header(Nav(0))"))?,
        Way::Key => other.click(press("Header(Nav(1))"))?,
        Way::Pill => other.click(press("Header(Bell)"))?,
    }
    other.settled()?;
    other.screenshot(&format!("before-{way:?}"))?;
    if matches!(way, Way::Key) {
        other.press("R")?;
    } else {
        let page = other.screen()?;
        let mut drawn: Vec<_> = page
            .controls()
            .iter()
            .filter(|c| c.press == RETURN)
            .collect();
        // The table is the biggest of them, and the tab stands at the top.
        drawn.sort_by(|a, b| match way {
            Way::Table => (b.rect.w * b.rect.h).total_cmp(&(a.rect.w * a.rect.h)),
            _ => a.rect.y.total_cmp(&b.rect.y),
        });
        let (x, y) = drawn.first().context("no way back is drawn")?.rect.centre();
        other.click(at(x, y))?;
    }
    Ok(())
}

#[test]
#[ignore = "opens two client windows: cargo dev e2e"]
fn way_back_to_the_chair_kept_for_the_next_game() {
    let Some(port) = stack::port() else { return };
    let launch = stack::launch(&format!("http://127.0.0.1:{port}"))
        .viewport(Viewport::LAPTOP)
        .preference("reduce_motion", true.into());
    e2e::run_with(launch.clone(), |host| {
        let mut other = host.beside("other", &launch)?;
        play_together(host, &other)?;
        let mut dead = Vec::new();
        let mut waits = false;
        for way in [Way::Tab, Way::Table, Way::Key, Way::Reopened, Way::Pill] {
            // A way that led nowhere leaves the chair waiting for the next.
            if !waits {
                ask_for_the_next(host, &other)?;
            }
            go_back(&mut other, &launch, way)?;
            // The host already asked, so the next game starts at once.
            waits = other
                .wait_for("the next game", Duration::from_secs(40), at_a_table)
                .is_err();
            other.screenshot(&format!("after-{way:?}"))?;
            if waits {
                dead.push(way);
            }
        }
        anyhow::ensure!(dead.is_empty(), "no way back by {dead:?}");
        other.close()
    });
}

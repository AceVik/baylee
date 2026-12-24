//! After a game between two people, one of them asks for the next one, and
//! the other, already in the lobby, goes back to the table by every way.
//!
//! These need the local guest stack of `tests/lost_connection.rs`
//! (`docs/dev/e2e.md` §"The way back to the table"):
//!
//! ```bash
//! BAYLEE_E2E_STACK_PORT=28776 cargo dev e2e way_back
//! ```
use baylee_client_e2e::{prelude::*, stack};
use std::time::Duration;

const LONG: Duration = Duration::from_secs(120);
const RETURN: &str = "Header(Return)";

/// How the other player goes back.
#[derive(Clone, Copy, Debug)]
enum Way {
    /// The strip under the header, from the lobby's first page.
    Strip,
    /// The key, from the deck library.
    Key,
    /// The strip of a client that was closed and opened meanwhile.
    Reopened,
    /// The gold pill of a phone, over an open header menu.
    Pill,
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

/// Two guests at one table, playing.
fn play_together(host: &Client, other: &Client) -> Result<()> {
    host.enter_as_a_guest("Arven")?;
    host.click(press("Play(CreateTable)"))?;
    host.click(press("Play(Open)"))?;
    host.wait_until("the host's room", |s| {
        s.control("Room(StartRoom(0))").is_some()
    })?;
    other.enter_as_a_guest("Imke")?;
    other.wait_until("the host's table", |s| s.control("Play(Join(0))").is_some())?;
    other.click(press("Play(Join(0))"))?;
    let ready = "Room(Ready(0, true))";
    other.wait_until("a chair there", |s| s.control(ready).is_some())?;
    other.settled()?;
    other.click(press(ready))?;
    other.wait_until("the word to be given", |s| s.control(ready).is_none())?;
    host.settled()?;
    host.click(press("Room(StartRoom(0))"))?;
    Ok(())
}

/// The host gives up and asks for another game; the other one, who left, is
/// kept a chair at it.
fn ask_for_the_next(host: &Client, other: &Client) -> Result<()> {
    for client in [host, other] {
        sit(client)?;
    }
    host.concede()?;
    result(other)?;
    other.click(press("End(Leave)"))?;
    other.wait_until("the lobby", |s| s.at_rest() && !s.in_duel())?;
    result(host)?;
    host.click(press("End(PlayAgain)"))?;
    host.wait_until("the host's next room", |s| s.at_rest() && !s.in_duel())?;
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
        Way::Strip | Way::Reopened => {}
        Way::Key => other.click(press("Header(Nav(1))"))?,
        Way::Pill => other.click(press("Header(Bell)"))?,
    }
    other.settled()?;
    other.screenshot(&format!("before-{way:?}"))?;
    if matches!(way, Way::Key) {
        other.press("R")?;
    } else {
        other.click(press(RETURN))?;
    }
    Ok(())
}

#[test]
#[ignore = "opens two client windows: cargo dev e2e"]
fn way_back_to_the_chair_kept_for_the_next_game() {
    let Some(port) = stack::port() else { return };
    let launch = stack::launch(&format!("http://127.0.0.1:{port}")).viewport(Viewport::LAPTOP);
    e2e::run_with(launch.clone(), |host| {
        let mut other = host.beside("other", &launch)?;
        play_together(host, &other)?;
        let mut dead = Vec::new();
        for way in [Way::Strip, Way::Key, Way::Reopened, Way::Pill] {
            ask_for_the_next(host, &other)?;
            go_back(&mut other, &launch, way)?;
            // The host already asked, so the next game starts at once.
            let sat = other.wait_for("the next game", Duration::from_secs(40), Screen::in_duel);
            other.screenshot(&format!("after-{way:?}"))?;
            if sat.is_err() {
                dead.push(way);
                // What is left to go on with: the way every client has.
                other.resize(Viewport::LAPTOP)?;
                other.click(press("Hub(Tab(Tables))"))?;
                other.wait_until("the table's own row", |s| {
                    s.control("Play(PlayAgain(0))").is_some()
                })?;
                other.click(press("Play(PlayAgain(0))"))?;
            }
        }
        anyhow::ensure!(dead.is_empty(), "no way back by {dead:?}");
        other.close()
    });
}

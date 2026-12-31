//! A LAN party on one machine: a host, a guest who comes in with the address
//! and the code, and a game both sit at. A client under test keeps its party
//! on 127.0.0.1, so nothing here reaches a network.
use baylee_client_e2e::prelude::*;
use std::{sync::Mutex, time::Duration};

const LONG: Duration = Duration::from_secs(90);

// Both hosts advertise on the same loopback port, even under --jobs.
static PARTY: Mutex<()> = Mutex::new(());

fn still() -> Launch {
    let small = Launch::new().viewport(Viewport::LAPTOP);
    small.preference("reduce_motion", true.into())
}

/// From the front door to the LAN party's sheet, with a name typed on it.
fn to_the_sheet(client: &mut Client, name: &str) -> Result<()> {
    client.click(press("Front(PlayOffline)"))?;
    client.wait_until("the offline lobby", |s| {
        s.flag("/account/offline") && s.at_rest()
    })?;
    // Play's step has the way there; so has the account's menu.
    let home = client.settled()?;
    if let Some(play) = home.control("Hub(Tab(Tables))") {
        let (x, y) = play.rect.centre();
        client.click(at(x, y))?;
    }
    client.wait_until("the way to a LAN party", |s| {
        s.at_rest() && s.control("Lan(Show)").is_some()
    })?;
    client.settled()?;
    client.screenshot("way")?;
    client.click(press("Lan(Show)"))?;
    write(client, "Name", name)
}

fn write(client: &Client, field: &str, words: &str) -> Result<()> {
    let field = format!("Lan(Type({field}))");
    client.wait_until(&field, |s| s.control(&field).is_some())?;
    client.click(press(field))?;
    client.type_text(words)
}

/// The six digits on the host's sheet.
fn code(screen: &Screen) -> Option<String> {
    let mut texts = screen
        .texts()
        .map(|text| text.split_whitespace().collect::<String>());
    texts.find(|text| text.len() == 6 && text.bytes().all(|b| b.is_ascii_digit()))
}

fn hand(client: &Client) -> Result<Screen> {
    client.wait_for("the opening hand", LONG, |s| {
        s.in_duel() && s.at_rest() && s.control("Keep").is_some()
    })
}

/// Opens a party, and reads its code off the sheet as its host would.
fn open_a_party(host: &mut Client) -> Result<String> {
    to_the_sheet(host, "Mira")?;
    host.settled()?.expect_layout_ok()?;
    host.screenshot("before")?;
    host.click(press("Lan(Open)"))?;
    let open = host.wait_for("the code", LONG, |s| code(s).is_some())?;
    // Not `expect_layout_ok`: it counts the space a wrapped line ends with.
    host.settled()?;
    host.screenshot("host")?;
    code(&open).ok_or_else(|| anyhow::anyhow!("no code on the sheet"))
}

/// Comes in with the address and the code.
fn come_in(guest: &mut Client, code: &str) -> Result<()> {
    to_the_sheet(guest, "Jonas")?;
    write(guest, "Address", "127.0.0.1")?;
    guest.click(press("Lan(Look)"))?;
    write(guest, "Code", code)?;
    guest.settled()?;
    guest.screenshot("door")?;
    guest.click(press("Lan(ComeIn)"))?;
    guest.wait_for("a chair to take", LONG, |s| {
        s.control("Lan(Sit(1))").is_some()
    })?;
    guest.settled()?;
    guest.screenshot("inside")?;
    Ok(())
}

#[test]
#[ignore = "opens two client windows: cargo dev e2e"]
fn lan_party_with_a_host_and_a_guest_is_played() {
    let _party = PARTY
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let guest = still().lang("de");
    e2e::run_with(still(), |host| {
        let code = open_a_party(host)?;
        let mut guest = host.beside("guest", &guest)?;
        come_in(&mut guest, &code)?;
        guest.click(press("Lan(Sit(1))"))?;
        guest.wait_until("the guest's room", |s| {
            s.control("Room(Ready(0, true))").is_some()
        })?;
        guest.settled()?;
        guest.click(press("Room(Ready(0, true))"))?;
        guest.wait_until("the guest is ready", |s| {
            s.control("Room(Ready(0, false))").is_some()
        })?;
        guest.settled()?;
        guest.screenshot("room")?;

        host.wait_until("both on the host's sheet", |s| s.shows("Jonas"))?;
        host.settled()?;
        host.screenshot("both")?;
        // The host's own table lies under the sheet.
        host.press(Key::named("Escape"))?;
        // The host's Start is their word, so there is nothing else to press.
        host.wait_until("a table that can start", |s| {
            s.control("Lan(Close)").is_none()
                && s.control("Room(StartRoom(0))").is_some()
                && !s.shows("not every chair is settled yet")
        })?;
        host.settled()?;
        host.screenshot("room")?;
        host.click(press("Room(StartRoom(0))"))?;
        for client in [&mut *host, &mut guest] {
            hand(client)?;
            client.screenshot("hand")?;
        }
        for client in [&mut *host, &mut guest] {
            client.press("K")?;
        }
        for client in [&mut *host, &mut guest] {
            client.wait_for("the first turn", LONG, |s| s.at("/phase") == "Playing")?;
            client.screenshot("game")?;
        }
        guest.close()
    });
}

#[test]
#[ignore = "opens two client windows: cargo dev e2e"]
fn lan_party_tells_a_guest_when_the_host_is_gone() {
    let _party = PARTY
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    e2e::run_with(still(), |guest| {
        let mut host = guest.beside("host", &still())?;
        let code = open_a_party(&mut host)?;
        come_in(guest, &code)?;
        host.close()?;
        guest.wait_for("a word about it", LONG, |s| {
            s.shows("The host has ended the party.")
        })?;
        guest.settled()?;
        guest.screenshot("gone")?;
        // Nobody is held at a party that is not there.
        guest.click(press("Lan(Leave)"))?;
        guest.wait_until("the sheet as it was before", |s| {
            s.control("Lan(Look)").is_some()
        })?;
        Ok(())
    });
}

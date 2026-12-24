//! Plays one hosted game through the real client at a loopback gateway the
//! caller started with a training key, so that the game's record and its
//! mana stream can be exported as the Mana-AI's fixture (#574,
//! `docs/protocol.md` §"Mana payments for training").
//!
//! The gateway is a `dev-table` build with a known board and hand for the
//! guest's seat (`docs/dev/environment.md`):
//!
//! ```bash
//! cargo build -p baylee-client -p baylee-engine-local --features dev-control
//! cargo build -p baylee-gateway --features dev-table
//! # the gateway with a training key, guests, no terms and
//! #   BAYLEE_DEV_SEAT_BOARD="0:Forest; 0:Forest; 0:Swamp; 0:Mountain; 0:City of Brass"
//! #   BAYLEE_DEV_SEAT_HAND="0:Sprouting Thrinax; 0:Grizzly Bears; 0:Putrefy"
//! # and an agent beside it, then:
//! BAYLEE_FIXTURE_GATEWAY=http://127.0.0.1:28866 \
//!     cargo run -p baylee-client-e2e --example mana_fixture -- play
//! ```
//!
//! `play` signs in as a guest at that gateway and nowhere else, takes a
//! house deck, seats the house at a duel table and starts it. In its first
//! main phase it casts Sprouting Thrinax with one land of the suggestion
//! struck (a corrected payment), then Grizzly Bears as suggested (a payment
//! taken whole), and concedes: a record that ends, and a stream with both
//! kinds of payment.
//!
//! `explore PRESS…` clicks the presses given in turn (`key:NAME` presses a
//! key, `text:WORDS` types, `wait:SECONDS` waits, `dump` prints `/state`)
//! and prints what the screen then offers: how the flow was found.
use baylee_client_e2e::prelude::*;
use std::time::Duration;

fn show(screen: &Screen) {
    for control in screen.controls() {
        println!("control {}", control.press);
    }
    for words in screen.texts().take(80) {
        println!("text {words}");
    }
    println!("view {}", screen.at("/view").is_object());
}

fn explore(client: &Client, presses: &[String]) -> Result<()> {
    show(&client.settled()?);
    for name in presses {
        println!("--- {name}");
        if let Some(key) = name.strip_prefix("key:") {
            client.press(key)?;
        } else if let Some(words) = name.strip_prefix("text:") {
            client.type_text(words)?;
        } else if let Some(secs) = name.strip_prefix("wait:") {
            std::thread::sleep(Duration::from_secs(secs.parse()?));
        } else if name == "dump" {
            println!("{}", serde_json::to_string(&client.screen()?.recording())?);
        } else {
            client.click(press(name.as_str()))?;
        }
        std::thread::sleep(Duration::from_secs(3));
        show(&client.settled()?);
    }
    Ok(())
}

/// Clicks `name` once the screen offers it.
fn step(client: &Client, name: &str) -> Result<Screen> {
    client.wait_for(name, Duration::from_secs(30), |s| s.control(name).is_some())?;
    // A moment, then at rest: a press on a screen still coming in (the
    // lobby right after signing in) is lost.
    std::thread::sleep(Duration::from_secs(2));
    let screen = client.settled()?;
    client.click(press(name))?;
    Ok(screen)
}

/// From the front door to the started duel at the opening hand.
fn sit_down(client: &Client, gateway: &str) -> Result<()> {
    client.settled()?;
    step(client, "Front(WithoutAccount)")?;
    step(client, "Front(AddGateway)")?;
    // The one saved row, which has a bin: never the built-in one.
    let rows = client.wait_for("the saved gateway", Duration::from_secs(30), |s| {
        s.control("Front(ForgetGateway(0))").is_some() && s.shows(gateway)
    })?;
    ensure!(
        rows.control("Front(SelectGateway(1))").is_none(),
        "one gateway row only"
    );
    step(client, "Front(SelectGateway(0))")?;
    let face = step(client, "Front(GuestFace)")?;
    ensure!(face.shows(gateway), "the guest face names {gateway}");
    step(client, "Shared(Focus(GuestName))")?;
    client.type_text("Fixture574")?;
    step(client, "Front(Submit)")?;
    // A house deck of its own: a guest starts with an empty shelf.
    step(client, "Header(Nav(1))")?;
    // An empty shelf offers the house's decks twice.
    client.click_first("Decks(Tab(House))")?;
    // The row's sign and, pointed at, the facing page both take it.
    client.wait_for("the house's decks", Duration::from_secs(30), |s| {
        s.control("Decks(AddAndUse(0))").is_some()
    })?;
    client.click_first("Decks(AddAndUse(0))")?;
    step(client, "Decks(Tab(Mine))")?;
    client.wait_for("the deck on the shelf", Duration::from_secs(30), |s| {
        s.control("Decks(Edit(0))").is_some()
    })?;
    step(client, "Header(Nav(0))")?;
    client.open_the_tables()?;
    step(client, "Play(CreateTable)")?;
    step(client, "Play(Template(Duel))")?;
    step(client, "Play(Open)")?;
    step(client, "Shared(OpenMenu(SeatAi(1)))")?;
    step(client, r#"Room(SeatAiOpen(0, 1, "casual"))"#)?;
    step(client, "Room(RoomDeckPicker(0))")?;
    step(client, "Room(RoomDeck(0, 0, 0))")?;
    step(client, "Room(StartRoom(0))")?;
    client.wait_for("the opening hand", Duration::from_secs(120), |s| {
        s.in_duel() && s.at_rest() && s.cards_in("hand").next().is_some()
    })?;
    Ok(())
}

/// The player's own main phase, with both creatures within the lands' reach.
fn mine(s: &Screen) -> bool {
    s.at("/view/active") == s.at("/view/seat")
        && s.at("/view/step") == "Main"
        && s.at("/reachable").as_u64().is_some_and(|n| n >= 2)
}

/// The player is asked anywhere but in their own main phase.
fn asked_elsewhere(s: &Screen) -> bool {
    s.at("/view/awaiting") == s.at("/view/seat")
        && (s.at("/view/active") != s.at("/view/seat") || s.at("/view/step") != "Main")
}

/// Keeps the hand and passes until the player's own main phase.
fn to_my_main_phase(client: &Client) -> Result<Screen> {
    client.press("K")?;
    for _ in 0..40 {
        let screen = client.wait_for(
            "the player's own main phase, or a stop elsewhere",
            Duration::from_secs(180),
            |s| s.at_rest() && (mine(s) || asked_elsewhere(s)),
        )?;
        if mine(&screen) {
            return Ok(screen);
        }
        let seq = screen.at("/view/seq").as_u64();
        client.press("Space")?;
        client.wait_for("the game moving on", Duration::from_secs(60), |s| {
            s.at("/view/seq").as_u64() != seq
        })?;
    }
    bail!("the player's own main phase never came")
}

/// The object slots a field of `/state.pay` names.
fn slots(screen: &Screen, field: &str) -> Vec<u64> {
    screen
        .at(&format!("/pay/{field}"))
        .as_array()
        .map_or_else(Vec::new, |ids| {
            ids.iter().filter_map(serde_json::Value::as_u64).collect()
        })
}

/// Where the card standing for `slot` is drawn on the table.
fn on_table(screen: &Screen, slot: u64) -> Result<Target> {
    let Some(card) = screen.cards_in("table").find(|c| c.object == slot) else {
        bail!("no card on the table stands for object {slot}");
    };
    let (x, y) = card.rect.centre();
    Ok(at(x, y))
}

/// Nothing on the stack.
fn stack_empty(s: &Screen) -> bool {
    s.at("/view/stack").as_array().is_none_or(Vec::is_empty)
}

/// Arms `name` from the hand, optionally strikes one land of the
/// suggestion, and pays on the row.
fn cast(client: &Client, name: &str, strike: Option<&str>) -> Result<()> {
    client.click(in_hand(name))?;
    let armed = client.wait_until(name, |s| {
        !s.at("/armed").is_null() && !s.at("/pay").is_null()
    })?;
    if let Some(land) = strike {
        let suggested = slots(&armed, "suggested");
        let Some(&slot) = suggested.iter().find(|slot| {
            armed
                .cards_in("table")
                .any(|c| c.object == **slot && c.name == land)
        }) else {
            bail!("no {land} in the suggestion {suggested:?}");
        };
        client.click(on_table(&armed, slot)?)?;
        client.wait_until("the land struck", |s| slots(s, "struck").contains(&slot))?;
    }
    client.press("Space")?;
    client.wait_for(&format!("{name} cast"), Duration::from_secs(30), |s| {
        s.at("/armed").is_null()
            && s.at("/pay").is_null()
            && s.cards_in("hand").all(|c| c.name != name)
    })?;
    // Priority passed until it resolves, and whatever the house put above it.
    for _ in 0..12 {
        let screen = client.wait_for("the table asking", Duration::from_secs(60), |s| {
            s.at_rest() && (stack_empty(s) || s.at("/view/awaiting") == s.at("/view/seat"))
        })?;
        if stack_empty(&screen) {
            return Ok(());
        }
        let seq = screen.at("/view/seq").as_u64();
        client.press("Space")?;
        client.wait_for("the game moving on", Duration::from_secs(60), |s| {
            s.at("/view/seq").as_u64() != seq
        })?;
    }
    bail!("the stack never emptied")
}

/// Concedes through the table's menu: the row, then its confirmation.
fn concede(client: &Client) -> Result<()> {
    step(client, "ToggleGameMenu")?;
    client.wait_until("the menu", |s| s.shows("Concede"))?;
    std::thread::sleep(Duration::from_secs(1));
    client.click(text("Concede"))?;
    client.wait_until("the confirmation", |s| s.shows("Concede? Press again"))?;
    client.click(text("Concede? Press again"))?;
    std::thread::sleep(Duration::from_secs(5));
    let after = client.settled()?;
    for words in after.texts().filter(|t| t.trim().len() > 2).take(40) {
        println!("after {words}");
    }
    Ok(())
}

fn play(client: &Client, gateway: &str) -> Result<()> {
    sit_down(client, gateway)?;
    to_my_main_phase(client)?;
    cast(client, "Sprouting Thrinax", Some("Forest"))?;
    let screen = client.settled()?;
    if screen.at("/reachable").as_u64().is_some_and(|n| n >= 1) {
        cast(client, "Grizzly Bears", None)?;
    }
    // The client sends its batch at once and again after each answer: a
    // few seconds let the last one land before the game ends.
    std::thread::sleep(Duration::from_secs(5));
    concede(client)?;
    std::thread::sleep(Duration::from_secs(5));
    Ok(())
}

fn main() {
    let gateway = std::env::var("BAYLEE_FIXTURE_GATEWAY")
        .expect("BAYLEE_FIXTURE_GATEWAY names the loopback gateway");
    assert!(
        gateway.starts_with("http://127.0.0.1:"),
        "a loopback gateway only: {gateway}"
    );
    let args: Vec<String> = std::env::args().skip(1).collect();
    let launch = Launch::new()
        .lang("en")
        .preference("reduce_motion", true.into())
        .env("BAYLEE_GATEWAY", &gateway);
    e2e::run_with(launch, |client| match args.first().map(String::as_str) {
        Some("explore") => explore(client, &args[1..]),
        Some("play") => play(client, &gateway),
        _ => bail!("`play` or `explore PRESS…`"),
    });
}

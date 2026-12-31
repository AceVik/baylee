//! A table from the questions that set it up to what each seat can do.
use baylee_client_e2e::prelude::*;
use serde_json::json;
use std::time::Duration;

const DESK: Viewport = Viewport::new("desk", 1366, 768);

fn play(size: Viewport, launch: Launch, check: fn(&mut Client) -> Result<()>) {
    let launch = launch
        .viewport(size)
        .preference("reduce_motion", true.into());
    e2e::run_with(launch, |client| {
        if size == Viewport::PHONE {
            client.devctl().post("shell", &json!({"input":"touch"}))?;
        }
        check(client)
    });
}

macro_rules! windows {
    ($name:ident, $launch:expr) => {
        mod $name {
            use super::*;
            #[test]
            #[ignore = "opens a client window: cargo dev e2e"]
            fn desk() {
                play(DESK, $launch, super::$name);
            }
            #[test]
            #[ignore = "opens a client window: cargo dev e2e"]
            fn phone() {
                play(Viewport::PHONE, $launch, super::$name);
            }
        }
    };
}

/// Two seats with both extras selected on the real creation page.
fn start(client: &Client) -> Result<Screen> {
    client.play_offline()?;
    for action in [
        "Play(CreateTable)",
        "Play(Players(2))",
        "Play(Mode(Planechase))",
        "Play(Mode(FiveLands))",
        "Play(Open)",
        "Room(StartRoom(0))",
    ] {
        client.wait_until(action, |s| s.control(action).is_some())?;
        client.activate(press(action))?;
    }
    client.wait_for(
        "both seats and the opening hand",
        Duration::from_secs(90),
        |s| s.at_rest() && s.control("Keep").is_some() && s.at("/arrangement/seats") == 2,
    )
}

windows!(two_extras, Launch::new().env("BAYLEE_DEV_SEED", "1234"));
fn two_extras(client: &mut Client) -> Result<()> {
    let hand = start(client)?;
    ensure!(hand.cards_in("hand").count() == 7);
    client.activate(press("Keep"))?;
    let table = client.wait_until("a plane and both sets of lands", |s| {
        s.control("TogglePlane").is_some() && s.control("Keep").is_none() && s.at_rest()
    })?;
    // Both seats' public permanents are in the view even when a phone
    // draws only the board the player is visiting.
    let board = table.at("/view/battlefield").as_array().unwrap();
    for seat in 0..2 {
        for name in ["Plains", "Island", "Swamp", "Mountain", "Forest"] {
            ensure!(
                board
                    .iter()
                    .any(|c| c["controller"] == seat && c["name"] == name),
                "seat {seat} has no {name}"
            );
        }
    }
    client.activate(press("TogglePlane"))?;
    client.wait_until("the face-up plane", |s| s.flag("/arrangement/plane_open"))?;
    client.screenshot("two-extras")?;
    Ok(())
}

windows!(planar_die, Launch::new().env("BAYLEE_DEV_SEED", "1234"));
fn planar_die(client: &mut Client) -> Result<()> {
    start(client)?;
    client.activate(press("Keep"))?;
    let roll = |s: &Screen, price: &str| {
        s.controls()
            .iter()
            .any(|c| c.press.starts_with("RollPlanarDie(") && c.press.ends_with(price))
    };
    let free = client.wait_until("first roll free", |s| roll(s, ", 0)"))?;
    client.activate(press_prefix("RollPlanarDie("))?;
    client.wait_until("the die rolled", |s| {
        s.at("/view/seq") != free.at("/view/seq")
    })?;
    // A planeswalk or chaos goes on the stack before another roll is legal.
    for _ in 0..8 {
        let next = client.wait_until("priority after the roll", |s| {
            roll(s, ", 1)")
                || (!s.at("/interaction/pending/Priority").is_null()
                    && s.at("/view/stack")
                        .as_array()
                        .is_some_and(|stack| !stack.is_empty()))
        })?;
        if roll(&next, ", 1)") {
            break;
        }
        client.activate(press("Confirm"))?;
        client.wait_until("the stack moves", |s| {
            s.at("/view/seq") != next.at("/view/seq")
        })?;
    }
    let paid = client.wait_until("the second roll costs one", |s| {
        s.at("/view/seq") != free.at("/view/seq") && roll(s, ", 1)")
    })?;
    ensure!(paid.at("/view/turn") == free.at("/view/turn") && !roll(&paid, ", 0)"));
    client.screenshot("rolled")?;
    Ok(())
}

// Four seats, seed 1 deals the player the Traitor. With no permanent to
// destroy, revealing is the only offer.
windows!(
    traitor_reveals,
    Launch::new()
        .env("BAYLEE_DEV_SEED", "1")
        .env("BAYLEE_DEV_GAME_TYPE", r#"{"Traitor":{"truce_rounds":0}}"#)
);
fn traitor_reveals(client: &mut Client) -> Result<()> {
    client.play_local_table(4)?;
    let before = client.wait_until("the Traitor's action", |s| {
        s.control("ToggleGrantedActions").is_some()
    })?;
    ensure!(before.at("/view/my_role") == "Traitor");
    ensure!(before.at("/view/table/roles/revealed").is_null());
    client.activate(press("ToggleGrantedActions"))?;
    client.activate(press_prefix("PickGranted("))?;
    client.activate(press("ConfirmGranted"))?;
    client.wait_until("the Traitor face up beside the Baron", |s| {
        s.at("/view/table/roles/revealed") == s.at("/view/seat")
            && s.flag("/view/table/roles/shared")
            && s.control("ToggleGrantedActions").is_none()
    })?;
    client.screenshot("revealed")?;
    Ok(())
}

windows!(
    compare_two_piles,
    Launch::new().env("BAYLEE_DEV_SEED", "4242")
);
fn compare_two_piles(client: &mut Client) -> Result<()> {
    client.play_local_table(2)?;
    client.press("G")?;
    let desk = client.viewport() == DESK;
    let prefix = if desk {
        "Tick(Command("
    } else {
        "Pile(Command("
    };
    let open = client.wait_until("both command zones", |s| {
        s.controls()
            .iter()
            .filter(|c| c.press.starts_with(prefix))
            .count()
            == 2
    })?;
    if desk {
        for tick in open
            .controls()
            .iter()
            .filter(|c| c.press.starts_with(prefix))
        {
            client.activate(press(&tick.press))?;
        }
    } else {
        // The narrow rail has no checkboxes. All combines both piles.
        client.activate(press("Pile(Command(PlayerId(0)))"))?;
        client.wait_until("one command zone", |s| {
            s.at("/browser/piles")
                .as_array()
                .is_some_and(|p| p.len() == 1)
        })?;
        client.activate(press("Pile(All)"))?;
    }
    let piles = client.wait_until("two piles selected", |s| {
        s.at("/browser/piles")
            .as_array()
            .is_some_and(|p| if desk { p.len() == 2 } else { p.is_empty() })
            && s.flag("/browser/side_by_side") == desk
            && s.at("/buttons").as_array().is_some_and(|buttons| {
                buttons
                    .iter()
                    .filter(|b| b["kind"] == "browser-card")
                    .count()
                    == 2
            })
    })?;
    ensure!(piles.control("Act(Sides)").is_some() == desk);
    client.activate(press("Act(Compare)"))?;
    let screen = client.settled()?;
    let mut ids = Vec::new();
    for seat in 0..2 {
        let id = screen.at(&format!("/view/seats/{seat}/commanders/0/object"));
        ensure!(id.is_number(), "missing commander in seat {seat}");
        ids.push(id.clone());
        client.activate(press(id.to_string()))?;
    }
    client.wait_until("both commanders compared in the order chosen", |s| {
        s.flag("/browser/comparing")
            && s.at("/browser/compared").as_array() == Some(&ids)
            && s.controls()
                .iter()
                .filter(|c| c.press.starts_with("Act(Remove("))
                .count()
                == 2
    })?;
    client.screenshot("comparison")?;
    Ok(())
}

fn unread(screen: &Screen, words: &str) -> Option<u64> {
    let conversation = screen
        .at("/chat/conversations")
        .as_array()?
        .iter()
        .find(|c| {
            c["lines"].as_array().is_some_and(|lines| {
                lines
                    .iter()
                    .any(|l| l.as_str().is_some_and(|line| line.contains(words)))
            })
        })?;
    conversation["unread"].as_u64()
}

windows!(table_messages, Launch::new());
fn table_messages(client: &mut Client) -> Result<()> {
    const TEAM: &str = "I can block the bear";
    const PRIVATE: &str = "How about tomorrow?";
    client.open_chat_album()?;
    client.activate(press_prefix("Tab(With(Dm"))?;
    client.wait_until("the old whispers read", |s| {
        unread(s, "Ich würde das neue Deck gern ausprobieren.") == Some(0)
    })?;
    client.activate(press("Close"))?;
    client.sit_down_with_the_house()?;
    client.devctl().post(
        "seed",
        &json!({
            "table":{"names":["Juniper","Laurel","Mistral"],"teams":true}
        }),
    )?;
    if client.viewport() == Viewport::PHONE {
        client.activate(press("ToggleGameMenu"))?;
    }
    client.steady_control("ToggleChat")?;
    client.activate(press("ToggleChat"))?;
    client.activate(press("Tab(Fixed(Table))"))?;
    client.devctl().post(
        "seed",
        &json!({"arrivals":[
            {"kind":"team","text":TEAM}, {"kind":"whisper","text":PRIVATE}
        ]}),
    )?;
    let table = client.wait_until("two unread conversations", |s| {
        unread(s, TEAM) == Some(1) && unread(s, PRIVATE) == Some(1)
    })?;
    // A notice can show the incoming words above the current conversation.
    ensure!(table.at("/chat/tab") == "table");
    client.activate(press("Tab(Fixed(Team))"))?;
    let team = client.wait_until("only the team message read", |s| {
        s.at("/chat/tab") == "team"
            && s.shows(TEAM)
            && unread(s, TEAM) == Some(0)
            && unread(s, PRIVATE) == Some(1)
    })?;
    ensure!(team.flag("/chat/active"));
    client.activate(press_prefix("Tab(With(Dm"))?;
    let dm = client.wait_until("the whisper read", |s| {
        s.shows(PRIVATE) && unread(s, PRIVATE) == Some(0) && unread(s, TEAM) == Some(0)
    })?;
    ensure!(dm.at("/chat/tab") != "team" && dm.flag("/chat/active"));
    client.screenshot("whisper")?;
    Ok(())
}

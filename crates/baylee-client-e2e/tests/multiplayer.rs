//! Start real local games using the visible seats, without touching a gateway.
use baylee_client_e2e::prelude::*;
use std::time::Duration;

fn check_named_players(client: &mut Client) -> Result<()> {
    let screen = client.settled()?;
    for (seat, name) in [(0, "Sonnenkatzen"), (1, "Nachtwölfe")] {
        let [left, top, width, height]: [f32; 4] =
            serde_json::from_value(screen.at(&format!("/chips/{seat}/rect")).clone())?;
        client.hover(at(left + width * 0.5, top + height * 0.5))?;
        client.wait_until("the team name on the player card", |s| s.shows(name))?;
        if seat == 0 {
            std::thread::sleep(Duration::from_millis(330));
            client.screenshot("player-detail")?;
        }
    }
    client.hover(at(735., 47.))?;
    Ok(())
}

fn local_table(teams: &[u8]) {
    e2e::run_with(
        Launch::new().lang("de").viewport(Viewport::LAPTOP),
        |client| {
            let count = teams.len();
            client.play_offline()?;
            client.click(press("Play(CreateTable)"))?;
            client.click(press(format!("Play(Players({count}))")))?;
            client.click(press("Play(Open)"))?;
            let last = format!("Room(Inspect({}))", count - 1);
            client.wait_until("all requested chairs", |s| s.control(&last).is_some())?;
            for (seat, team) in teams.iter().enumerate().filter(|(_, t)| **t != 0) {
                let target = format!("Room(TeamTarget({team}))");
                client.wait_until("drop zone", |s| s.control(&target).is_some())?;
                client.drag(press(format!("Room(Inspect({seat}))")), press(target))?;
                let room = client.settled()?;
                anyhow::ensure!(
                    room.control("Room(CloseDetail)").is_none(),
                    "drag activated seat"
                );
            }
            if count == 4 {
                for (id, name) in [(1, "Sonnenkatzen"), (2, "Nachtwölfe")] {
                    client.click(press(format!("Room(TeamTarget({id}))")))?;
                    client.click(press("Shared(Focus(TeamName))"))?;
                    client.type_text(name)?;
                    if id == 1 {
                        client.screenshot("rename")?;
                    }
                    client.click(press("Room(SaveTeamName)"))?;
                    client.wait_until("name on the team", |s| {
                        s.shows(name) && s.control("Room(SaveTeamName)").is_none()
                    })?;
                }
            }
            client.hover(at(748., 89.))?;
            client.settled()?.expect_layout_ok()?;
            client.screenshot("room")?;
            client.click(press("Room(StartRoom(0))"))?;
            if count == 4 {
                let ready =
                    client.wait_for("timed table lineup", Duration::from_secs(80), |s| {
                        s.at("/loading/lineup_seconds")
                            .as_f64()
                            .is_some_and(|age| age > 0.)
                            && s.at("/loading/destination") == "table"
                            && s.at("/loading/departure").as_f64().is_some()
                    })?;
                let start = ready.at("/loading/lineup_since").as_f64();
                let departure = ready.at("/loading/departure").as_f64();
                client.screenshot("lineup")?;
                anyhow::ensure!(
                    start
                        .zip(departure)
                        .is_some_and(|(a, b)| b + 1e-9 >= a + 5.),
                    "the table departed before five full seconds of reading time"
                );
            }
            client.wait_for("opening hand", Duration::from_secs(90), |s| {
                s.in_duel() && s.at_rest() && s.control("Keep").is_some()
            })?;
            client.screenshot("opening")?;
            client.press("K")?;
            client.wait_until("the first decision after keeping", |s| {
                s.in_duel() && s.control("Keep").is_none()
            })?;
            client.wait_for("camera after opening hand", Duration::from_secs(30), |s| {
                !s.flag("/arrangement/moving")
                    && s.at("/arrangement/seats").as_u64() == Some(count as u64)
            })?;
            client.screenshot("table")?;
            if count == 4 {
                check_named_players(client)?;
            }
            client.resize(Viewport::PHONE)?;
            client.press("H")?;
            client.wait_for("whole table after resize", Duration::from_secs(30), |s| {
                !s.flag("/arrangement/moving") && s.at("/arrangement/interest").is_null()
            })?;
            client.screenshot("landscape")?;
            Ok(())
        },
    );
}

#[test]
#[ignore = "opens a client window for the offline multiplayer sweep"]
fn table_3_individuals() {
    local_table(&[0; 3]);
}

#[test]
#[ignore = "opens a client window for the offline multiplayer sweep"]
fn table_4_alternating() {
    local_table(&[1, 2, 1, 2]);
}

#[test]
#[ignore = "opens a client window for the offline multiplayer sweep"]
fn table_5_unassigned() {
    local_table(&[1, 2, 0, 1, 2]);
}

#[test]
#[ignore = "opens a client window for the offline multiplayer sweep"]
fn table_6_pairs() {
    local_table(&[1, 2, 3, 1, 2, 3]);
}

#[test]
#[ignore = "opens a client window for the offline multiplayer sweep"]
fn table_7_uneven() {
    local_table(&[1, 2, 3, 1, 2, 3, 1]);
}

#[test]
#[ignore = "opens a client window for the offline multiplayer sweep"]
fn table_8_separate() {
    local_table(&[1, 2, 3, 4, 5, 6, 7, 8]);
}

#[test]
#[ignore = "opens a client window for the offline ranked lineup"]
fn ranked_loading_plates() {
    e2e::run_with(
        Launch::new().lang("de").viewport(Viewport::DESKTOP_FLOOR),
        |client| {
            client.play_offline()?;
            for size in [Viewport::DESKTOP_FLOOR, Viewport::FULL_HD] {
                client.resize(size)?;
                client
                    .devctl()
                    .post("seed", &serde_json::json!({"arrival_preview":"ranked_1v1"}))?;
                let lineup = client.wait_until("ranked plates have settled", |s| {
                    s.at("/loading/total").as_u64() == Some(2)
                        && s.at("/loading/lineup_seconds")
                            .as_f64()
                            .is_some_and(|age| age > 0.2)
                })?;
                let player = lineup.locate(&text("Diamant II"))?;
                let deck = lineup.locate(&text("Platin I"))?;
                anyhow::ensure!(
                    player.bottom() <= deck.y,
                    "deck rank must sit below the player"
                );
                lineup.expect_shows("Temur Cascade")?;
                lineup.expect_shows("2034 Elo")?;
                lineup.expect_not_shown("Deckdetails privat")?;
                client.screenshot(&format!("ranked-plates-{}", size.name))?;
                client
                    .devctl()
                    .post("seed", &serde_json::json!({"arrival_preview":"clear"}))?;
                client.wait_until("preview cleared", Screen::at_rest)?;
            }
            Ok(())
        },
    );
}

#[test]
#[ignore = "opens a client window for the offline multiplayer sweep"]
fn loading_lineups() {
    e2e::run_with(
        Launch::new().lang("de").viewport(Viewport::LAPTOP),
        |client| {
            client.play_offline()?;
            for size in [Viewport::LAPTOP, Viewport::PHONE] {
                client.resize(size)?;
                for seats in [
                    "000", "1212", "12012", "123123", "1231231", "12345678", "11111112",
                    "11223344", "12121212", "00000000",
                ] {
                    client.devctl().post("seed", &serde_json::json!({
                    "arrival_preview":format!("seats:{seats}"),
                    "arrival_names":["MaximilianVonMondschein#0123","Baylee","KöniginDerWintertaverne#4211","Samtpfote","Frühlingserwachen","Waldläufer","Funkensucher","Schneeflöckchen"],
                    "arrival_teams":["Sonnenkatzen","Nachtwölfe","Tavernenfreunde","Winterlichter","Flammen","Wald","Ozean","Sterne"]
                }))?;
                    client.wait_until("the selected roster", |s| {
                        s.at("/loading/total").as_u64() == Some(seats.len() as u64)
                            && s.at("/loading/lineup_seconds")
                                .as_f64()
                                .is_some_and(|age| age > 0.1)
                    })?;
                    client.screenshot(&format!("loading-{seats}"))?;
                    client
                        .devctl()
                        .post("seed", &serde_json::json!({"arrival_preview":"clear"}))?;
                    client.wait_until("preview cleared", Screen::at_rest)?;
                }
            }
            Ok(())
        },
    );
}

#[test]
#[ignore = "opens a client window for the offline social fixture"]
fn offline_chat() {
    e2e::run_with(
        Launch::new().lang("de").viewport(Viewport::LAPTOP),
        |client| {
            client.play_offline()?;
            client
                .devctl()
                .post("seed", &serde_json::json!({"chat_preview":true}))?;
            client.click(press("Header(Chat)"))?;
            client.wait_until("first-use encryption notice", |s| {
                s.control("GotIt").is_some()
            })?;
            client.click(press("GotIt"))?;
            client.wait_until("chat ready", |s| {
                s.control("GotIt").is_none() && s.control("Tab(Fixed(Global))").is_some()
            })?;
            client.settled()?;
            client.click(press("Tab(Fixed(Global))"))?;
            client.wait_until("global conversation", |s| {
                s.at("/chat/tab") == "global" && s.shows("Wer mischt?")
            })?;
            client.hover(at(732., 107.))?;
            client.settled()?;
            client.screenshot("chat")?;
            client.click(press("Search"))?;
            client.type_text("Tisch")?;
            client.wait_until("local search result", |s| {
                s.shows("Wer mischt?") && !s.shows("das blaue Deck")
            })?;
            client.screenshot("search")?;
            client.resize(Viewport::PHONE)?;
            client.screenshot("phone")?;
            Ok(())
        },
    );
}

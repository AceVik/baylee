//! Pictures of the live chat window, including the table's opening question.
use baylee_client_e2e::prelude::*;
use serde_json::json;
use std::time::Duration;

const DESK: Viewport = Viewport::new("desk", 1366, 768);

pub(super) fn album(client: &Client) -> Result<()> {
    client.play_offline()?;
    client.devctl().post("seed", &json!({"chat_album":true}))?;
    client.click(press("Header(Chat)"))?;
    client.wait_until("encryption", |s| s.control("GotIt").is_some())?;
    client.click(press("GotIt"))?;
    client.wait_until("open chat", |s| {
        s.control("GotIt").is_none() && s.control("Tab(Fixed(Global))").is_some()
    })?;
    client.settled()?;
    client.click(press("Tab(Fixed(Global))"))?;
    client.settled()?;
    Ok(())
}

fn event(client: &Client, name: &str) -> Result<()> {
    client.devctl().post("seed", &json!({"chat_film":name}))?;
    Ok(())
}

fn pause() {
    std::thread::sleep(Duration::from_millis(700));
}

fn clear_of_play(screen: &Screen) -> Result<()> {
    let controls = screen
        .at("/chat/controls")
        .as_array()
        .expect("chat controls");
    let edge = |key: &str, axis: &str, extent: &str| {
        let c = controls
            .iter()
            .find(|c| c["press"] == key)
            .expect("chat button");
        c[axis].as_f64().expect("centre") + c[extent].as_f64().expect("size") / 2.
    };
    let bottom = edge("Share", "y", "h");
    let right = edge("Close", "x", "w");
    let mut found = (false, false, false);
    for button in screen.at("/buttons").as_array().expect("buttons") {
        if button["kind"] == "prompt" {
            let top = button["at_y"].as_f64().unwrap() - button["h"].as_f64().unwrap() / 2.;
            ensure!(top > bottom, "question {top} under chat {bottom}");
            found.0 = true;
        }
        if button["kind"] == "stack" {
            let left = button["at_x"].as_f64().unwrap() - button["w"].as_f64().unwrap() / 2.;
            ensure!(left > right, "stack {left} under chat {right}");
            found.1 = true;
        }
    }
    for card in screen.at("/cards").as_array().expect("cards") {
        if card["zone"] == "hand" {
            let top = card["at_y"].as_f64().unwrap() - card["h"].as_f64().unwrap() / 2.;
            ensure!(top > bottom, "hand {top} under chat {bottom}");
            found.2 = true;
        }
    }
    ensure!(found.0 && found.2, "no opening question and hand");
    eprintln!("right {right}, bottom {bottom}, stack controls {}", found.1);
    Ok(())
}

fn plate(client: &mut Client, name: &str, size: Viewport) -> Result<()> {
    pause();
    let screen = client.screen()?;
    client.keep(name, &screen);
    if matches!(name, "hold-touch" | "release-touch") {
        let controls = screen
            .at("/chat/controls")
            .as_array()
            .expect("chat controls");
        for prefix in ["Reply(", "Copy("] {
            ensure!(
                controls.iter().any(|c| {
                    c["press"].as_str().is_some_and(|p| p.starts_with(prefix))
                        && ["w", "h"]
                            .iter()
                            .all(|&d| c[d].as_f64().is_some_and(|v| v >= 40.))
                }),
                "{prefix} missing or too small on {name}"
            );
        }
    }
    if name.starts_with("team-") || name.starts_with("table-") {
        clear_of_play(&screen)?;
    }
    std::fs::write(
        client.dir().join(format!("{name}.json")),
        serde_json::to_vec_pretty(&screen.at("/chat"))?,
    )?;
    let shot = client.screenshot(name)?;
    let (w, h) = image::image_dimensions(shot)?;
    ensure!((w, h) == (size.width, size.height), "{name} {w} × {h}");
    Ok(())
}

fn table(client: &mut Client) -> Result<()> {
    client.resize(DESK)?;
    client.settled()?;
    client.click(press("Close"))?;
    client.sit_down_with_the_house()?;
    let seeded = client.devctl().post("seed", &json!({
        "chat_album":true, "table":{"names":["Juniper","Laurel","Mistral"],"teams":true},
        "arrivals":[{"kind":"table","text":"Alle bereit?"},{"kind":"team","text":"Ich halte die Insel frei."}],
        "stack":2
    }))?;
    eprintln!("table {seeded}");
    client.wait_until("chat door", |s| s.control("ToggleChat").is_some())?;
    client.click(press("ToggleChat"))?;
    client.wait_until("team", |s| s.control("Tab(Fixed(Team))").is_some())?;
    client.settled()?;
    client.click(press("Tab(Fixed(Table))"))?;
    client.hover(at(740., 97.))?;
    plate(client, "table-desk", DESK)?;
    client.click(press("Tab(Fixed(Team))"))?;
    client.resize(Viewport::FULL_HD)?;
    plate(client, "team-full", Viewport::FULL_HD)?;
    client.resize(DESK)?;
    client.settled()?;
    plate(client, "team-desk", DESK)?;
    client.devctl().post("shell", &json!({"input":"touch"}))?;
    client.resize(Viewport::PHONE)?;
    client.settled()?;
    client.tap(press("Tab(Fixed(Table))"))?;
    plate(client, "table-touch", Viewport::PHONE)?;
    client.tap(press("Tab(Fixed(Team))"))?;
    plate(client, "team-touch", Viewport::PHONE)?;
    client.tap(press("Tab(Fixed(Log))"))?;
    plate(client, "log-touch", Viewport::PHONE)?;
    Ok(())
}

pub(super) fn pictures(lang: &str) {
    e2e::run_with(
        Launch::new()
            .lang(lang)
            .env("BAYLEE_DEV_SEAT_BOARD", "0:Forest")
            .env("BAYLEE_DEV_SEED", "1218"),
        |client| {
            album(client)?;
            client.resize(Viewport::FULL_HD)?;
            client.hover(at(740., 97.))?;
            event(client, "send")?;
            pause();
            event(client, "refused")?;
            event(client, "stop")?;
            plate(client, "lobby-full", Viewport::FULL_HD)?;
            client.scroll(at(282., 840.), -7.)?;
            client.hover(at(740., 97.))?;
            pause();
            event(client, "incoming")?;
            event(client, "stop")?;
            plate(client, "history-full", Viewport::FULL_HD)?;
            let wide = Viewport::new("wide", 1440, 900);
            client.resize(wide)?;
            client.settled()?;
            client.scroll(at(282., 676.), -80.)?;
            client.hover(at(740., 97.))?;
            plate(client, "words-wide", wide)?;
            client.scroll(at(282., 676.), 6.)?;
            client.hover(at(740., 97.))?;
            plate(client, "turns-wide", wide)?;
            client.resize(DESK)?;
            client.settled()?;
            client.click(press("Field"))?;
            for (query, label) in [("@J", "people-desk"), ("#Co", "cards-desk")] {
                client.type_text(query)?;
                client.hover(at(740., 97.))?;
                plate(client, label, DESK)?;
                for _ in query.chars() {
                    client.press("Backspace")?;
                }
            }
            client.click(press_prefix("Tab(With(Dm"))?;
            client.type_text(match lang {
                "ja" => "私も参加します！",
                "ru" => "Я тоже сыграю!",
                _ => "Ich bin dabei!",
            })?;
            client.hover(at(740., 97.))?;
            plate(client, "private-desk", DESK)?;
            client.hover(at(222., 490.))?;
            plate(client, "tools-desk", DESK)?;
            client.click(press("Search"))?;
            client.type_text("Deck")?;
            client.hover(at(740., 97.))?;
            plate(client, "search-desk", DESK)?;
            client.type_text(" xyz")?;
            plate(client, "empty-desk", DESK)?;
            client.press("Escape")?;
            client.devctl().post("shell", &json!({"input":"touch"}))?;
            client.resize(Viewport::PHONE)?;
            client.settled()?;
            client.tap(press_prefix("Tab(With(Group"))?;
            plate(client, "group-touch", Viewport::PHONE)?;
            client.touch_start(4, 192., 174.)?;
            std::thread::sleep(Duration::from_millis(950));
            plate(client, "hold-touch", Viewport::PHONE)?;
            client.touch_end(4, 192., 174.)?;
            plate(client, "release-touch", Viewport::PHONE)?;
            client.tap(at(707., 184.))?;
            client.tap(press("Tab(Fixed(Global))"))?;
            plate(client, "lobby-touch", Viewport::PHONE)?;
            client.devctl().post("shell", &json!({"input":"pointer"}))?;
            table(client)?;
            Ok(())
        },
    );
}

#[test]
#[ignore = "measures the gap left by a failed send"]
fn chat_remove() {
    e2e::run_with(Launch::new().lang("de"), |client| {
        album(client)?;
        client.resize(DESK)?;
        event(client, "send")?;
        pause();
        event(client, "refused")?;
        event(client, "stop")?;
        pause();
        let last = |s: &Screen| {
            s.nodes()
                .iter()
                .find(|n| {
                    n.text
                        .as_deref()
                        .is_some_and(|t| t.contains("Kannst du mischen?"))
                })
                .expect("line before the failed send")
                .rect
                .y
        };
        let before = last(&client.screen()?);
        client.screenshot("before")?;
        client.timescale(0.035)?;
        client.click(text("Entfernen"))?;
        let moving = client.wait_until("closing the gap", |s| last(s) > before + 1.)?;
        let between = last(&moving);
        client.screenshot("glide")?;
        client.timescale(1.)?;
        pause();
        let after = last(&client.screen()?);
        client.screenshot("after")?;
        eprintln!("previous line at {before}, {between}, {after}");
        ensure!(
            after > between + 1.,
            "the previous line jumped to its destination"
        );
        Ok(())
    });
}

#[test]
#[ignore = "photographs intermediate frames on the virtual clock"]
fn chat_motion() {
    e2e::run_with(Launch::new().lang("de"), |client| {
        album(client)?;
        client.resize(DESK)?;
        client.hover(at(746., 112.))?;
        pause();
        for (name, action) in [("arrival", "incoming"), ("outgoing", "send")] {
            if action == "send" {
                client.click(press("Field"))?;
                client.type_text("Ich komme gleich!")?;
                client.hover(at(746., 112.))?;
                pause();
            }
            client.timescale(0.018)?;
            client.screenshot(&format!("{name}-before"))?;
            event(client, action)?;
            for frame in 0..21 {
                if action == "send" && frame == 13 {
                    event(client, "accepted")?;
                }
                client.screenshot(&format!("{name}-{frame:02}"))?;
            }
            client.timescale(1.)?;
            pause();
            client.screenshot(&format!("{name}-after"))?;
            event(client, "stop")?;
        }
        Ok(())
    });
}

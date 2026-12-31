//! The chat's retained rows and plates, in a memory-only offline session.
use baylee_client_e2e::prelude::*;
use serde_json::{Value, json};
use std::time::{Duration, Instant};

fn open(client: &mut Client, lines: usize) -> Result<()> {
    client.play_offline()?;
    client
        .devctl()
        .post("seed", &json!({"chat_preview":true,"lines":lines}))?;
    client.click(press("Header(Chat)"))?;
    client.wait_until("encryption", |s| s.control("GotIt").is_some())?;
    client.click(press("GotIt"))?;
    client.wait_until("global tab", |s| {
        s.control("GotIt").is_none() && s.control("Tab(Fixed(Global))").is_some()
    })?;
    client.settled()?;
    client.click(press("Tab(Fixed(Global))"))?;
    client.wait_until("conversation", |s| s.shows("Wer mischt?"))?;
    client.hover(at(732., 107.))?;
    client.settled()?;
    Ok(())
}

// The head's four tools occupy x 515..643, y 469..501 on LAPTOP.
// Keep this independent of the reported geometry to catch a shifted head.
fn tools(client: &mut Client, name: &str) -> Result<image::RgbaImage> {
    let image = image::open(client.screenshot(name)?)?;
    Ok(image.crop_imm(515, 469, 128, 32).into_rgba8())
}

#[test]
#[ignore = "opens a client window: cargo dev e2e"]
fn chat_solid() {
    e2e::run_with(Launch::new().lang("de"), |client| {
        open(client, 190)?;
        let mark = |client: &Client, event: &str| {
            client.devctl().post("seed", &json!({"chat_film":event}))
        };
        let wait = |ms| std::thread::sleep(Duration::from_millis(ms));
        wait(700);
        let reference = tools(client, "tools")?;
        let start = Instant::now();
        mark(client, "start")?;
        wait(450);
        for (event, kind, n) in [
            ("arrival", "lobby", 1),
            ("whisper", "whisper", 1),
            ("group", "group", 1),
            ("burst", "lobby", 10),
        ] {
            mark(client, event)?;
            let lines = (0..n)
                .map(|i| json!({"kind":kind,"text":format!("Line {event} {i}")}))
                .collect::<Vec<_>>();
            client.devctl().post("seed", &json!({"arrivals":lines}))?;
            wait(650);
        }
        for event in ["offline", "online", "offline", "online", "portrait"] {
            mark(client, event)?;
            wait(300);
        }
        client
            .devctl()
            .post("seed", &json!({"portraits":{"1000":"still"}}))?;
        wait(800);
        mark(client, "request")?;
        client.devctl().post("seed",&json!({"friends":3,"requests":true,"arrivals":[{"kind":"group","text":"Line request"}]}))?;
        wait(550);
        mark(client, "send")?;
        wait(800);
        mark(client, "refused")?;
        wait(700);
        mark(client, "wheel")?;
        client.scroll(at(258., 740.), -18.)?;
        wait(600);
        mark(client, "reading")?;
        client.devctl().post(
            "seed",
            &json!({"arrivals":[{"kind":"lobby","text":"Line below the fold"}]}),
        )?;
        wait(650);
        mark(client, "resize")?;
        wait(500);
        let after = tools(client, "reading")?;
        let pixels = reference
            .pixels()
            .zip(after.pixels())
            .filter(|(a, b)| a != b)
            .count();
        client.resize(Viewport::new("desk", 1366, 768))?;
        wait(450);
        mark(client, "search")?;
        client.click(press("Search"))?;
        for letter in ["L", "i", "n", "e"] {
            client.type_text(letter)?;
            wait(300);
        }
        wait(500);
        mark(client, "rest")?;
        std::thread::sleep(Duration::from_secs(20).saturating_sub(start.elapsed()));
        let deadline = Instant::now() + Duration::from_secs(5);
        while mark(client, "drain")?["pending"] != 0 {
            ensure!(Instant::now() < deadline, "film readback stalled");
            wait(50);
        }
        let report = mark(client, "stop")?;
        std::fs::write(
            client.dir().join("film.json"),
            serde_json::to_vec_pretty(&report)?,
        )?;
        check_film(&report, pixels)
    });
}

fn check_film(report: &Value, pixels: usize) -> Result<()> {
    ensure!(
        report["ink"].as_u64().unwrap_or_default() > 0,
        "no visible paragraphs"
    );
    ensure!(
        report["anchor_px"].as_f64().is_some_and(|n| n <= 0.5),
        "the reader lost their line"
    );
    let faults = report["faults"].as_array().unwrap();
    let mut totals = std::collections::BTreeMap::new();
    for fault in faults {
        let item = fault[2].as_str().unwrap_or_default();
        let kind = if item.starts_with("line:") {
            "message"
        } else {
            item
        };
        let event = fault[1].as_str().unwrap_or_default();
        let reason = fault[3].as_str().unwrap_or_default();
        let (count, max) = totals.entry((event, kind, reason)).or_insert((0, 0_f64));
        *count += 1;
        *max = max.max(fault[4].as_f64().unwrap_or_default());
    }
    for ((event, kind, reason), (count, max)) in totals {
        eprintln!("{event} {kind} {reason} ×{count}  {max:.2} px");
    }
    eprintln!(
        "{} frames, {} samples, {} faults, maximum {} px",
        report["frames"],
        report["samples"],
        faults.len(),
        report["max_px"]
    );
    eprintln!(
        "{pixels} changed pixels in the four untouched tools, {} glides, {} px wheel travel",
        report["glides"], report["wheel_px"]
    );
    ensure!(
        report["wheel_px"].as_f64().unwrap_or_default() > 10.,
        "the wheel never left the foot"
    );
    eprintln!(
        "{} frame captures, {} changed pixels across the head",
        report["captures"], report["changed_pixels"]
    );
    ensure!(
        report["captures"].as_u64().unwrap_or_default() > 10,
        "too few frame captures"
    );
    ensure!(
        pixels == 0 && report["changed_pixels"] == 0,
        "the head flickered"
    );
    ensure!(
        report["samples"].as_u64().unwrap_or_default() > 1000 && faults.is_empty(),
        "first faults: {:?}",
        &faults[..faults.len().min(5)]
    );
    Ok(())
}

fn pictures(lang: &str) {
    e2e::run_with(Launch::new().lang(lang), |client| {
        open(client, 0)?;
        client.devctl().post("seed", &json!({"chat_preview":true,"arrivals":[
            {"kind":"whisper","text":"Hallo!"},{"kind":"group","text":"Kommst du?"},
            {"kind":"lobby","text":"Ich bringe Kekse mit."},{"kind":"lobby","text":"Bis gleich!"}
        ]}))?;
        client.devctl().post("seed", &json!({"chat_film":"send"}))?;
        client.devctl().post("seed", &json!({"chat_film":"stop"}))?;
        let mut overview = image::RgbaImage::new(864, 5 * 468);
        for (index, viewport) in [
            Viewport::FULL_HD,
            Viewport::LAPTOP,
            Viewport::new("desk", 1366, 768),
            Viewport::PHONE,
            Viewport::new("wide-phone", 915, 412),
        ]
        .into_iter()
        .enumerate()
        {
            if viewport == Viewport::PHONE {
                client.wait_for(
                    "the notices to leave the head",
                    Duration::from_secs(60),
                    |screen| screen.notice_cross().is_none(),
                )?;
                client.devctl().post("shell", &json!({"input":"touch"}))?;
            }
            if viewport == Viewport::LAPTOP {
                client.click(press("Field"))?;
                client.type_text(match lang {
                    "ja" => "私も参加します！",
                    "ru" => "Я тоже сыграю!",
                    _ => "Ich bin dabei!",
                })?;
                client.wait_until("the active send button", |s| s.control("Send").is_some())?;
            }
            client.resize(viewport)?;
            picture(client, viewport, &mut overview, index)?;
        }
        overview.save(client.dir().join("overview.png"))?;
        Ok(())
    });
}

fn retina(lang: &str) {
    e2e::run_with(
        Launch::new()
            .lang(lang)
            .viewport(Viewport::FULL_HD)
            .env("BAYLEE_DEV_SCALE", "2"),
        |client| {
            open(client, 0)?;
            let mut overview = image::RgbaImage::new(864, 468);
            picture(client, Viewport::UHD, &mut overview, 0)?;
            overview.save(client.dir().join("retina.png"))?;
            Ok(())
        },
    );
}

fn picture(
    client: &mut Client,
    viewport: Viewport,
    overview: &mut image::RgbaImage,
    index: usize,
) -> Result<()> {
    std::thread::sleep(Duration::from_millis(650));
    let screen = client.screen()?;
    let geometry: Vec<&Value> = ["controls", "links"]
        .iter()
        .map(|key| screen.at(&format!("/chat/{key}")))
        .collect();
    std::fs::write(
        client.dir().join(format!("{}.json", viewport.name)),
        serde_json::to_vec_pretty(&geometry)?,
    )?;
    client.keep(viewport.name, &screen);
    let path = client.screenshot(viewport.name)?;
    let shot = image::open(path)?;
    ensure!(
        shot.width() == viewport.width && shot.height() == viewport.height,
        "unexpected size {} x {}",
        shot.width(),
        shot.height()
    );
    let scale = if viewport == Viewport::UHD { 2 } else { 1 };
    let crop = shot.crop_imm(
        0,
        shot.height().saturating_sub(464 * scale),
        if shot.width() < 1024 {
            shot.width()
        } else {
            864 * scale
        },
        shot.height().min(464 * scale),
    );
    image::imageops::overlay(
        overview,
        &crop.thumbnail(864, 464),
        0,
        i64::try_from(index)? * 468,
    );
    Ok(())
}

#[test]
#[ignore = "photographs the offline chat"]
fn chat_plates_de() {
    pictures("de");
}
#[test]
#[ignore = "photographs the offline chat"]
fn chat_plates_ru() {
    pictures("ru");
}
#[test]
#[ignore = "photographs the offline chat"]
fn chat_plates_ja() {
    pictures("ja");
}

#[test]
#[ignore = "photographs the offline chat at scale two"]
fn chat_plates_uhd_de() {
    retina("de");
}
#[test]
#[ignore = "photographs the offline chat at scale two"]
fn chat_plates_uhd_ru() {
    retina("ru");
}
#[test]
#[ignore = "photographs the offline chat at scale two"]
fn chat_plates_uhd_ja() {
    retina("ja");
}

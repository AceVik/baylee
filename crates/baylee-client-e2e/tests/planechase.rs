//! Offline Planechase composition review. Supply a directory of numbered trial
//! posters and a directory for the original, unscaled captures.
use baylee_client_e2e::prelude::*;
use std::path::{Path, PathBuf};
use std::time::Duration;
use std::{env, fs};

#[test]
#[ignore = "needs the trial worlds and a display large enough for UHD"]
fn plane_tables() -> Result<()> {
    let binary = PathBuf::from(env::var("BAYLEE_E2E_CLIENT")?);
    let output = PathBuf::from(env::var("BAYLEE_PLANE_SHOTS")?);
    let worlds = env::var("BAYLEE_DEV_WORLDS")?;
    for (count, name) in DEALS {
        let dir = output.join(format!("{count}"));
        if dir.join("done").exists() {
            continue;
        }
        fs::create_dir_all(&dir)?;
        let board = (0..count)
            .map(|seat| format!("{seat}:Forest;{seat}:Mountain"))
            .collect::<Vec<_>>()
            .join(";");
        let launch = Launch::new()
            .lang("de")
            .viewport(Viewport::LAPTOP)
            .env("BAYLEE_DEV_WORLDS", &worlds)
            .env("BAYLEE_DEV_PLANE", name)
            .env("BAYLEE_DEV_PLANE_SEATS", &count.to_string())
            .env("BAYLEE_DEV_SEAT_BOARD", &board)
            .env("BAYLEE_DEV_SEED", "1234");
        eprintln!("Opening a table for {count} on {name}");
        let mut client = Client::start(&binary, &launch, &dir)?;
        let captured = capture(&mut client, count, &dir);
        client.close()?;
        captured?;
        fs::write(dir.join("done"), name)?;
    }
    Ok(())
}

fn capture(client: &mut Client, count: usize, dir: &Path) -> Result<()> {
    let wait = Duration::from_secs(120);
    let opening = client.wait_for("opening hand", wait, |s| {
        s.in_duel()
            && s.at_rest()
            && (s.control("Keep").is_some() || s.at("/arrangement/world").as_u64().is_some())
    })?;
    if opening.control("Keep").is_some() {
        client.press("K")?;
    }
    client.wait_for("the first world", wait, |s| {
        s.in_duel()
            && s.at_rest()
            && s.control("Keep").is_none()
            && s.at("/arrangement/world").as_u64().is_some()
    })?;
    for viewport in [Viewport::FULL_HD, Viewport::UHD, Viewport::PHONE] {
        client.resize(viewport)?;
        if viewport == Viewport::PHONE {
            client.touch_start(1, 1., 1.)?;
            client.touch_end(1, 1., 1.)?;
        }
        let state = client.settled()?;
        let offered: Vec<String> =
            serde_json::from_value(state.at("/arrangement/offered").clone())?;
        ensure!(!offered.is_empty(), "the table offers no arrangement");
        ensure!(state.at("/arrangement/seats") == count);
        eprintln!("{count} {viewport} {offered:?}");
        for (index, tag) in offered.iter().enumerate() {
            for mats in [false, true] {
                let name = format!("{}-{index:02}-{tag}-{}", viewport.name, u8::from(mats));
                let path = dir.join(format!("{name}.png"));
                if path.exists() {
                    continue;
                }
                let result = client.devctl().post(
                    "seed",
                    &serde_json::json!({
                        "plane_layout": tag, "plane_mats": mats, "plane_world": 0
                    }),
                )?;
                ensure!(result.get("error").is_none(), "{result}");
                client.wait_for("the chosen arrangement", wait, |s| {
                    s.at("/arrangement/game") == tag.as_str()
                        && !s.flag("/arrangement/moving")
                        && s.at("/arrangement/settled_frames").as_u64().unwrap_or(0) >= 3
                })?;
                client.settled()?;
                let shot = client.screenshot(&name)?;
                ensure!(image::image_dimensions(&shot)? == (viewport.width, viewport.height));
                fs::rename(shot, path)?;
                eprintln!("Saved {count} {name}");
            }
        }
        let detail = dir.join(format!("plate-{}.png", viewport.name));
        if count == 2 && !detail.exists() {
            client
                .devctl()
                .post("seed", &serde_json::json!({"plane_open": true}))?;
            client.wait_until("plane text", |s| s.flag("/arrangement/plane_open"))?;
            client.settled()?;
            fs::rename(client.screenshot("plate")?, detail)?;
            client
                .devctl()
                .post("seed", &serde_json::json!({"plane_open": false}))?;
            client.wait_until("back at the table", |s| !s.flag("/arrangement/plane_open"))?;
        }
    }
    Ok(())
}

const DEALS: [(usize, &str); 7] = [
    (2, "Fields of Summer"),
    (3, "Bant"),
    (4, "Grixis"),
    (5, "Eloren Wilds"),
    (6, "The Great Forest"),
    (7, "Izzet Steam Maze"),
    (8, "Academy at Tolaria West"),
];

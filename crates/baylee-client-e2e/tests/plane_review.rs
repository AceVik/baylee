//! Offline checks of the plane row, the sheet and real recorded planeswalks.
//! These use the same local pictures as the full arrangement review.
use baylee_client_e2e::prelude::*;
use serde_json::json;
use std::path::{Path, PathBuf};
use std::time::Duration;
use std::{env, fs};

#[path = "plane_review/signed.rs"]
mod signed;

fn run(launch: &Launch, dir: &Path, check: impl FnOnce(&mut Client) -> Result<()>) -> Result<()> {
    fs::create_dir_all(dir)?;
    let binary = PathBuf::from(env::var("BAYLEE_E2E_CLIENT")?);
    let mut client = Client::start(&binary, launch, dir)?;
    let checked = check(&mut client);
    client.close()?;
    checked
}

fn table(name: &str, seats: usize) -> Result<Launch> {
    let board = (0..seats)
        .map(|seat| format!("{seat}:Forest;{seat}:Mountain"))
        .collect::<Vec<_>>()
        .join(";");
    Ok(Launch::new()
        .lang("de")
        .viewport(Viewport::DESKTOP_FLOOR)
        .env("BAYLEE_DEV_WORLDS", &env::var("BAYLEE_DEV_WORLDS")?)
        .env("BAYLEE_DEV_PLANE", name)
        .env("BAYLEE_DEV_PLANE_SEATS", &seats.to_string())
        .env("BAYLEE_DEV_SEAT_BOARD", &board)
        .env("BAYLEE_DEV_SEED", "1234"))
}

fn start(client: &mut Client) -> Result<()> {
    let state = client.wait_for("opening hand", Duration::from_secs(120), |s| {
        s.in_duel()
            && s.at_rest()
            && (s.control("Keep").is_some() || s.control("TogglePlane").is_some())
    })?;
    if state.control("Keep").is_some() {
        client.press("K")?;
    }
    client.wait_for("the first world", Duration::from_secs(90), |s| {
        s.in_duel()
            && s.at_rest()
            && s.control("Keep").is_none()
            && s.at("/arrangement/world").as_u64().is_some()
            && s.control("TogglePlane").is_some()
    })?;
    client.resize(Viewport::FULL_HD)?;
    Ok(())
}

fn picture(client: &Client, dir: &Path, name: &str) -> Result<()> {
    let path = dir.join("pending.png");
    if path.exists() {
        fs::remove_file(&path)?;
    }
    let reply = client.devctl().post_within(
        "screenshot",
        &json!({"path": path}),
        Duration::from_secs(30),
    );
    if let Err(error) = reply {
        // A software renderer may still be encoding a UHD image after
        // the HTTP reply times out. Accept only a complete new PNG.
        if !error.to_string().contains("no answer within") {
            return Err(error);
        }
        eprintln!("{error}, waiting for the encoder");
        client.wait_for("encoded PNG", Duration::from_secs(30), |_| {
            image::open(&path).is_ok()
        })?;
    }
    fs::rename(path, dir.join(format!("{name}.png")))?;
    Ok(())
}

fn row(state: &Screen, phone: bool) -> Result<()> {
    let plate = state.locate(&press("TogglePlane"))?;
    let mut whole = plate;
    if let Some(die) = state
        .controls()
        .iter()
        .find(|c| c.press.starts_with("RollPlanarDie("))
    {
        ensure!((die.rect.h - plate.h).abs() <= 1. && (die.rect.y - plate.y).abs() <= 1.);
        ensure!(die.rect.x >= plate.right());
        whole.w = die.rect.right() - plate.x;
    }
    if phone {
        ensure!(
            whole.h >= 44. && whole.x > 110. && whole.right() < state.window().w - 50.,
            "{whole:?}"
        );
    } else {
        let pill = state.at("/arrangement/pill");
        let value = |key: &str| pill[key].as_f64().unwrap_or_default();
        // The entire HUD scales on UHD. The pill is 28 UI units high.
        let gap = value("h") * 6. / 28.;
        ensure!(
            (value("h") - f64::from(plate.h)).abs() <= 1.,
            "{pill} {plate:?}"
        );
        ensure!(
            (value("y") - f64::from(plate.y)).abs() <= 1.,
            "{pill} {plate:?}"
        );
        ensure!(
            (value("x") + value("w") + gap - f64::from(plate.x)).abs() <= 2.,
            "{pill} {plate:?}"
        );
    }
    for card in state.cards_in("table") {
        ensure!(
            whole.overlap(&card.rect).is_empty(),
            "{whole:?} over {card:?}"
        );
    }
    eprintln!("{} {whole:?}", state.at("/arrangement/current"));
    Ok(())
}

fn phone(client: &mut Client) -> Result<()> {
    client.resize(Viewport::PHONE)?;
    client.touch_start(1, 1., 1.)?;
    client.touch_end(1, 1., 1.)?;
    client.settled()?;
    Ok(())
}

#[test]
#[ignore = "opens a local table with the trial worlds"]
fn plane_glass_and_sheet() -> Result<()> {
    let Ok(output) = env::var("BAYLEE_PLANE_SHOTS") else {
        return Ok(());
    };
    for (number, name) in [
        (10, "Fields of Summer"),
        (15, "Grixis"),
        (27, "Naya"),
        (2, "The Aether Flues"),
        (19, "Izzet Steam Maze"),
        (35, "Skybreen"),
    ] {
        let dir = Path::new(&output).join(format!("world-{number:02}"));
        if dir.join("done").exists() {
            continue;
        }
        // Keep the poster on the glass to compare the same source frame.
        let launch = table(name, 2)?.preference("reduce_motion", true.into());
        run(&launch, &dir, |client| {
            start(client)?;
            let state = client.settled()?;
            ensure!(state.at("/arrangement/world") == number);
            ensure!(state.at("/arrangement/plane_remaining") == 0);
            picture(client, &dir, "glass")?;
            row(&state, false)?;
            if number == 10 {
                for size in [Viewport::FULL_HD, Viewport::UHD, Viewport::PHONE] {
                    if size == Viewport::PHONE {
                        phone(client)?;
                    } else {
                        client.resize(size)?;
                    }
                    client.devctl().post("seed", &json!({"plane_mats":true}))?;
                    let placed = client.settled()?;
                    picture(client, &dir, &format!("row-{}", size.name))?;
                    row(&placed, size == Viewport::PHONE)?;
                    if size == Viewport::PHONE {
                        client.tap(press("TogglePlane"))?;
                    } else {
                        client.click(press("TogglePlane"))?;
                    }
                    client.wait_until("plane sheet", |s| s.flag("/arrangement/plane_open"))?;
                    client.settled()?;
                    picture(client, &dir, &format!("sheet-{}", size.name))?;
                    if size == Viewport::PHONE {
                        client.tap(press("TogglePlane"))?;
                    } else {
                        client.click(press("TogglePlane"))?;
                    }
                    client.wait_until("closed sheet", |s| !s.flag("/arrangement/plane_open"))?;
                }
                client.tap(press_prefix("RollPlanarDie("))?;
                let state = client.wait_until("the first throw", |s| {
                    !s.controls()
                        .iter()
                        .any(|c| c.press.starts_with("RollPlanarDie(") && c.press.ends_with(", 0)"))
                })?;
                eprintln!("after throw {:?}", state.at("/arrangement/world"));
                client.settled()?;
                picture(client, &dir, "after-roll")?;
            }
            Ok(())
        })?;
        fs::write(dir.join("done"), name)?;
    }
    Ok(())
}

#[test]
#[ignore = "opens a local table with the trial worlds"]
fn plane_rows() -> Result<()> {
    let Ok(output) = env::var("BAYLEE_PLANE_SHOTS") else {
        return Ok(());
    };
    for seats in [7, 3, 4, 5, 6, 8, 2] {
        let dir = Path::new(&output).join(format!("rows-{seats}"));
        if dir.join("done").exists() {
            continue;
        }
        let world = if seats == 7 {
            "Izzet Steam Maze"
        } else {
            "Academy at Tolaria West"
        };
        run(&table(world, seats)?, &dir, |client| {
            start(client)?;
            for size in [Viewport::FULL_HD, Viewport::PHONE] {
                if size == Viewport::PHONE {
                    phone(client)?;
                }
                let state = client.settled()?;
                let offered: Vec<String> =
                    serde_json::from_value(state.at("/arrangement/offered").clone())?;
                ensure!(!offered.is_empty());
                for tag in offered {
                    let name = format!("{}-{tag}", size.name);
                    if dir.join(format!("{name}.png")).exists() {
                        continue;
                    }
                    client
                        .devctl()
                        .post("seed", &json!({"plane_layout":tag,"plane_mats":true}))?;
                    let placed = client.wait_for("arrangement", Duration::from_secs(60), |s| {
                        s.at("/arrangement/game") == tag.as_str()
                            && !s.flag("/arrangement/moving")
                            && s.at("/arrangement/settled_frames").as_u64().unwrap_or(0) >= 3
                    })?;
                    row(&placed, size == Viewport::PHONE)?;
                    picture(client, &dir, &name)?;
                }
            }
            Ok(())
        })?;
        fs::write(dir.join("done"), world)?;
    }
    Ok(())
}

const TIMES: [u16; 12] = [
    0, 140, 280, 420, 560, 700, 900, 1200, 1450, 1650, 1820, 2000,
];
const TWO_WALKS: [u16; 12] = [
    0, 160, 360, 640, 900, 1100, 1300, 1640, 2000, 2510, 2780, 3100,
];

fn seek(client: &Client, step: usize, world: usize) -> Result<()> {
    client
        .devctl()
        .post("replay", &json!({"command":"seek","step":step}))?;
    client.wait_for("replay seek", Duration::from_secs(60), |s| {
        !s.flag("/replay/playing")
            && s.at("/replay/step") == step
            && s.at("/arrangement/world") == world
    })?;
    client.devctl().post("seed", &json!({"plane_mats":true}))?;
    let state = client.settled()?;
    ensure!(state.at("/arrangement/plane_remaining") == 2);
    ensure!(state.at("/arrangement/plane_passage") == &json!([1., 0.]));
    Ok(())
}

fn advance(client: &Client, from: usize, to: usize, world: usize) -> Result<()> {
    for step in from + 1..=to {
        client
            .devctl()
            .post("replay", &json!({"command":"step","by":1}))?;
        client.wait_until("step", |s| s.at("/replay/step") == step)?;
    }
    let state = client.wait_until("new poster", |s| s.at("/arrangement/world") == world)?;
    ensure!(state.at("/arrangement/plane_remaining") == 2);
    eprintln!(
        "at {to} world {world}: {}",
        state.at("/arrangement/plane_passage")
    );
    Ok(())
}

fn strip(client: &mut Client, dir: &Path, mode: &str, steps: [(usize, usize); 3]) -> Result<()> {
    use std::fmt::Write as _;
    client.wait_for("replay", Duration::from_secs(90), |s| {
        s.at("/replay/steps").as_u64().unwrap_or_default() > 0 && s.at("/replay/loading").is_null()
    })?;
    client
        .devctl()
        .post("replay", &json!({"command":"pause"}))?;
    let rapid = mode == "rapid";
    let i = if rapid || steps[1].1 == 10 { 1 } else { 2 };
    let (walk, new) = steps[i];
    seek(client, walk - 1, steps[i - 1].1)?;
    client.pause(true)?;
    let mut last = 0;
    let mut log = String::from("ms\tworld\tradius\tmat_fade\tfilm\n");
    for ms in if rapid { TWO_WALKS } else { TIMES } {
        if ms > 0 {
            if last == 0 {
                advance(client, walk - 1, walk, new)?;
            }
            let seed = client
                .devctl()
                .post("seed", &json!({"plane_step_ms":ms-last}))?;
            ensure!(seed.get("error").is_none(), "{seed}");
            client.screen()?;
            if rapid && ms == 1100 {
                advance(client, walk, steps[2].0, steps[2].1)?;
            }
        }
        let state = client.screen()?;
        let passage = state.at("/arrangement/plane_passage");
        let film = state.at("/arrangement/plane_film");
        let world = state.at("/arrangement/world");
        writeln!(log, "{ms}\t{world}\t{}\t{}\t{film}", passage[0], passage[1])?;
        eprintln!("{mode} {ms} ms: {world} {passage} {film}");
        if mode == "reduced" || ms == 0 {
            ensure!(passage == &json!([1., 0.]));
        } else if ms == 560 || ms == 1100 {
            ensure!(passage[1].as_f64().unwrap_or_default() > 0.99);
        }
        if matches!(mode, "late" | "reduced") {
            ensure!(film.as_f64() == Some(0.));
        }
        if mode == "normal" && ms == 2000 {
            ensure!(
                film.as_f64().unwrap_or_default() > 0.,
                "expected the Fields of Summer loop to have started"
            );
        }
        picture(client, dir, &format!("{ms:04}"))?;
        last = ms;
    }
    fs::write(dir.join("frames.tsv"), log)?;
    client.pause(false)?;
    if rapid {
        seek(client, steps[0].0, steps[0].1)?;
        picture(client, dir, "rewound")?;
    }
    Ok(())
}

#[test]
#[ignore = "opens a recorded local game with the trial worlds"]
fn plane_passages() -> Result<()> {
    let output = env::var("BAYLEE_PLANE_SHOTS")?;
    let record = env::var("BAYLEE_PLANE_FIXTURE")?;
    let fixture = fs::read(Path::new(&record).with_extension("json"))?;
    let steps = serde_json::from_slice(&fixture)?;
    for mode in ["normal", "reduced", "rapid", "late"] {
        let dir = Path::new(&output).join(mode);
        if dir.join("done").exists() {
            continue;
        }
        let mut worlds = PathBuf::from(env::var("BAYLEE_DEV_WORLDS")?);
        if mode == "late" {
            worlds.set_file_name("stills");
        }
        let launch = Launch::new()
            .lang("de")
            .viewport(Viewport::DESKTOP_FLOOR)
            // Software Vulkan starts on Low, which would make the
            // normal run indistinguishable from a missing film.
            .setting("graphics", json!({"preset":"medium","effects":"medium"}))
            .env("BAYLEE_DEV_WORLDS", &worlds.to_string_lossy())
            .env("BAYLEE_REPLAY", &record)
            .preference("reduce_motion", (mode == "reduced").into());
        run(&launch, &dir, |client| strip(client, &dir, mode, steps))?;
        fs::write(dir.join("done"), mode)?;
    }
    Ok(())
}

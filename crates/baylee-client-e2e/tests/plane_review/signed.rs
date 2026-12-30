//! A private review of the public, content-addressed pack. A miss is a
//! real 404. The client can read only the prints already in the test cache.
use super::*;
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};

struct Site {
    port: u16,
    worker: Option<std::thread::JoinHandle<()>>,
}

impl Drop for Site {
    fn drop(&mut self) {
        drop(TcpStream::connect(("127.0.0.1", self.port)));
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

impl Site {
    fn start(first_only: bool) -> Result<Self> {
        let public = PathBuf::from(env::var("BAYLEE_PLANE_PACK")?);
        let server = TcpListener::bind(("127.0.0.1", 0))?;
        let port = server.local_addr()?.port();
        let worker = std::thread::spawn(move || {
            for (index, mut peer) in server.incoming().flatten().enumerate() {
                let _ = peer.set_read_timeout(Some(Duration::from_secs(3)));
                let mut lines = BufReader::new(&peer).lines();
                let Some(Ok(line)) = lines.next() else { break };
                eprintln!("{line}");
                while matches!(lines.next(), Some(Ok(header)) if !header.is_empty()) {}
                let bytes = line
                    .split_whitespace()
                    .nth(1)
                    .and_then(|path| path.strip_prefix("/play/assets/planes/"))
                    .filter(|file| {
                        file.split_once('.').is_some_and(|(digest, ext)| {
                            digest.len() == 64
                                && digest.bytes().all(|n| n.is_ascii_hexdigit())
                                && matches!(ext, "avif" | "mp4")
                        })
                    })
                    .filter(|_| !first_only || index == 0)
                    .and_then(|name| fs::read(public.join(name)).ok());
                let status = if bytes.is_some() {
                    "200 OK"
                } else {
                    "404 Not Found"
                };
                let bytes = bytes.unwrap_or_default();
                let _ = write!(
                    peer,
                    "HTTP/1.1 {status}\r\nConnection: close\r\nContent-Length: {}\r\n\r\n",
                    bytes.len()
                );
                let _ = peer.write_all(&bytes);
            }
        });
        Ok(Self {
            port,
            worker: Some(worker),
        })
    }
}

fn review(
    name: &str,
    launch: Launch,
    check: impl FnOnce(&mut Client, &Path) -> Result<()>,
) -> Result<()> {
    let dir = PathBuf::from(env::var("BAYLEE_PLANE_SHOTS")?).join(name);
    if dir.join("done").exists() {
        return Ok(());
    }
    let site = Site::start(name == "faults")?;
    if let Some(cache) = env::var_os("BAYLEE_PLANE_ART") {
        let target = dir.join("cache/baylee/art/shelf");
        fs::create_dir_all(&target)?;
        for file in fs::read_dir(cache)?.flatten() {
            let path = file.path();
            if path.extension().is_some_and(|ext| ext == "jpg") && file.file_type()?.is_file() {
                let copy = target.join(file.file_name());
                if !copy.exists() {
                    fs::hard_link(&path, &copy).or_else(|_| fs::copy(path, copy).map(drop))?;
                }
            }
        }
    }
    let launch = launch
        .env("BAYLEE_DEV_PLANE_PORT", &site.port.to_string())
        .env("BAYLEE_DEV_WORLDS", &env::var("BAYLEE_DEV_WORLDS")?);
    run(&launch, &dir, |client| check(client, &dir))?;
    fs::write(dir.join("done"), name)?;
    Ok(())
}

fn launch(material: &str, low: bool, reduced: bool) -> Launch {
    let level = if low { "low" } else { "medium" };
    Launch::new()
        .lang("de")
        .viewport(Viewport::DESKTOP_FLOOR)
        .setting("graphics", json!({"preset":level,"effects":level}))
        .preference("reduce_motion", reduced.into())
        .preference("dice", json!({"throws":"on", "material":material}))
}

fn tick(client: &Client, ms: u16) -> Result<Screen> {
    let seed = client.devctl().post("seed", &json!({"plane_step_ms":ms}))?;
    ensure!(seed.get("error").is_none(), "{seed}");
    client.screen()?;
    client.screen()
}

fn die(screen: &Screen) -> &serde_json::Value {
    screen.at("/arrangement/dice/table/0")
}

fn check_landing(state: &Screen) -> Result<()> {
    let cast = die(state);
    ensure!(
        cast["rolling"] == false,
        "expected a settled die, got {cast}"
    );
    let [x, y, w, h]: [f32; 4] = serde_json::from_value(cast["parts"][0].clone())?;
    let area = Rect::new(x, y, w, h);
    for card in state.cards_in("table") {
        ensure!(area.overlap(&card.rect).is_empty(), "{area} over {card:?}");
    }
    for control in state.controls() {
        ensure!(
            control.rect.h > 300. || area.overlap(&control.rect).is_empty(),
            "{area} over {control:?}"
        );
    }
    Ok(())
}

#[test]
#[ignore = "opens a recorded local game against a loopback copy of the pack"]
fn signed_passage() -> Result<()> {
    use std::fmt::Write as _;
    if env::var_os("BAYLEE_PLANE_PACK").is_none() {
        return Ok(());
    }
    let record = env::var("BAYLEE_PLANE_FIXTURE")?;
    let fixture = fs::read(Path::new(&record).with_extension("json"))?;
    let [_, (before, old), (walk, new)]: [(usize, usize); 3] = serde_json::from_slice(&fixture)?;
    for (mode, material) in [
        ("desktop", "rainbow"),
        ("phone", "sapphire"),
        ("reduced", "rock"),
        ("low", "ruby"),
    ] {
        let launch =
            launch(material, mode == "low", mode == "reduced").env("BAYLEE_REPLAY", &record);
        review(mode, launch, |client, dir| {
            client.wait_for("replay", Duration::from_secs(120), |s| {
                s.at("/replay/steps").as_u64().unwrap_or_default() > 0
                    && s.at("/replay/loading").is_null()
            })?;
            client
                .devctl()
                .post("replay", &json!({"command":"pause"}))?;
            seek(client, before, old)?;
            if mode == "phone" {
                phone(client)?;
            } else {
                client.resize(Viewport::FULL_HD)?;
            }
            client.settled()?;
            client.pause(true)?;
            picture(client, dir, "0000")?;
            advance(client, before, walk, new)?;
            let mut last = 0;
            let mut log = String::from("ms\tworld\tradius\tfade\tfilm\tdie\n");
            let mut result = false;
            for ms in [
                140, 320, 560, 780, 1050, 1300, 1550, 1800, 2050, 2300, 2600, 2900, 3200, 3550,
                3900, 4300, 4700,
            ] {
                let state = tick(client, ms - last)?;
                let cast = die(&state);
                let passage = state.at("/arrangement/plane_passage");
                let film = state.at("/arrangement/plane_film");
                writeln!(
                    log,
                    "{ms}\t{new}\t{}\t{}\t{film}\t{cast}",
                    passage[0], passage[1]
                )?;
                eprintln!("{mode} {ms} {passage} {film} {cast}");
                if cast["rolling"] == false && !result {
                    check_landing(&state)?;
                    result = true;
                }
                if mode == "reduced" || mode == "low" {
                    ensure!(film.as_f64() == Some(0.));
                }
                if mode == "reduced" {
                    ensure!(cast["rolling"] != true);
                }
                if cast["rolling"] == true {
                    ensure!(passage[0].as_f64() == Some(0.));
                }
                if mode == "desktop" || mode == "phone" || matches!(ms, 320 | 1300 | 2300 | 4300) {
                    picture(client, dir, &format!("{ms:04}"))?;
                }
                last = ms;
            }
            fs::write(dir.join("frames.tsv"), log)?;
            ensure!(result, "no planar throw");
            seek(client, before, old)?;
            ensure!(die(&client.screen()?).is_null());
            client.pause(false)?;
            Ok(())
        })?;
    }
    Ok(())
}

#[test]
#[ignore = "opens local games with all the table modes"]
fn signed_tables() -> Result<()> {
    if env::var_os("BAYLEE_PLANE_PACK").is_none() {
        return Ok(());
    }
    for (kind, seats) in [
        ("giant", 4),
        ("star", 5),
        ("traitor", 5),
        ("free", 8),
        ("teams", 6),
        ("duel", 2),
    ] {
        let launch = launch("rainbow", true, false)
            .env("BAYLEE_DEV_PLANE_GAME", kind)
            .env("BAYLEE_DEV_PLANE_SEATS", &seats.to_string())
            .env("BAYLEE_DEV_SEED", "1234");
        review(kind, launch, |client, dir| {
            start(client)?;
            client.devctl().post("seed", &json!({"plane_mats":true}))?;
            let state = client.settled()?;
            eprintln!(
                "{kind} {} seats, world {} remaining {}",
                seats,
                state.at("/arrangement/world"),
                state.at("/arrangement/plane_remaining")
            );
            // Only implemented planes are dealt. The catalog also has a
            // painting for each plane whose cards are still being written.
            ensure!(
                state
                    .at("/arrangement/plane_remaining")
                    .as_u64()
                    .is_some_and(|n| n > 0)
            );
            row(&state, false)?;
            picture(client, dir, "row")?;
            client.click(press("TogglePlane"))?;
            client.wait_until("plane sheet", |s| s.flag("/arrangement/plane_open"))?;
            client.settled()?;
            picture(client, dir, "sheet")?;
            client.click(press("TogglePlane"))?;
            client.wait_until("closed sheet", |s| !s.flag("/arrangement/plane_open"))?;
            phone(client)?;
            row(&client.screen()?, true)?;
            picture(client, dir, "phone")?;
            client.tap(press("TogglePlane"))?;
            client.wait_until("phone sheet", |s| s.flag("/arrangement/plane_open"))?;
            client.settled()?;
            picture(client, dir, "phone-sheet")?;
            client.tap(press("TogglePlane"))?;
            client.wait_until("closed sheet", |s| !s.flag("/arrangement/plane_open"))?;
            if client
                .screen()?
                .controls()
                .iter()
                .any(|c| c.press.starts_with("RollPlanarDie("))
            {
                client.pause(true)?;
                client.tap(press_prefix("RollPlanarDie("))?;
                for _ in 0..18 {
                    let state = tick(client, 180)?;
                    if die(&state)["rolling"] == false {
                        eprintln!("{kind} {}", die(&state));
                        picture(client, dir, "die")?;
                        check_landing(&state)?;
                        break;
                    }
                }
                client.pause(false)?;
            }
            Ok(())
        })?;
    }
    Ok(())
}

#[test]
#[ignore = "opens a recorded local game with the pack and a partial mirror"]
fn signed_end_and_missing_files() -> Result<()> {
    if env::var_os("BAYLEE_PLANE_PACK").is_none() {
        return Ok(());
    }
    let record = env::var("BAYLEE_PLANE_FIXTURE")?;
    let fixture = fs::read(Path::new(&record).with_extension("json"))?;
    let [_, (_, old), (walk, new)]: [(usize, usize); 3] = serde_json::from_slice(&fixture)?;
    for mode in ["end", "faults"] {
        let launch = launch("rock", false, false).env("BAYLEE_REPLAY", &record);
        review(mode, launch, |client, dir| {
            let state = client.wait_for("replay", Duration::from_secs(120), |s| {
                s.at("/replay/steps").as_u64().unwrap_or_default() > 0
                    && s.at("/replay/loading").is_null()
            })?;
            let last = state.at("/replay/steps").as_u64().unwrap() - 1;
            client
                .devctl()
                .post("replay", &json!({"command":"pause"}))?;
            seek(client, walk - 1, old)?;
            client.pause(true)?;
            if mode == "faults" {
                let before = tick(client, 1000)?;
                ensure!(before.at("/arrangement/plane_film") == 0.0);
                picture(client, dir, "no-film")?;
                client
                    .devctl()
                    .post("replay", &json!({"command":"step","by":1}))?;
                client.wait_until("ordinary table", |s| {
                    s.at("/replay/step") == walk
                        && s.at("/arrangement/world").is_null()
                        && s.at("/arrangement/plane_passage") == &json!([1., 0.])
                })?;
                picture(client, dir, "no-still")?;
            } else {
                advance(client, walk - 1, walk, new)?;
                let state = tick(client, 600)?;
                let passage = state.at("/arrangement/plane_passage");
                eprintln!("mid-passage {passage}");
                ensure!(passage[1].as_f64().unwrap_or_default() > 0.5);
                picture(client, dir, "passage")?;
                client
                    .devctl()
                    .post("replay", &json!({"command":"step","by":1}))?;
                let state = client.wait_until("game ends", |s| s.at("/replay/step") == last)?;
                let passage = state.at("/arrangement/plane_passage");
                eprintln!("end {passage}");
                ensure!(passage == &json!([1., 0.]));
                client.pause(false)?;
                client.settled()?;
                picture(client, dir, "verdict")?;
            }
            Ok(())
        })?;
    }
    Ok(())
}

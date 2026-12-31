//! An update that downloads beside a networked game, on a line too narrow for
//! both.
//!
//! It needs a local guest stack, named by its port, and is skipped without one
//! (`docs/dev/e2e.md` §"An update beside a game"):
//!
//! ```bash
//! BAYLEE_E2E_STACK_PORT=28776 cargo dev e2e crowded_line
//! ```
use anyhow::Context as _;
use baylee_client_e2e::{
    prelude::*,
    stack,
    wire::{Line, Wire},
};
use serde_json::json;
use std::{
    io::{BufRead as _, BufReader, Write as _},
    net::{Ipv4Addr, TcpListener, TcpStream},
    thread,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

/// As large as a download that takes the whole test at its most.
const ARCHIVE: u64 = 1_200_000_000;
const RELEASE: &str = "99.0.0";
/// Wide enough for the game and a download at the rate it keeps to beside one.
const WIDE: u64 = 4_000_000;
/// Too narrow for that rate.
const NARROW: u64 = 600_000;
/// The rate a download keeps to beside a game (`baylee-update`'s
/// `QUIET_RATE`), in kilobytes a second.
const GENTLE: u64 = 1_048;
const LATE: Duration = Duration::from_millis(400);

fn archives() -> Vec<String> {
    [
        "x86_64-unknown-linux-gnu.tar.gz",
        "aarch64-unknown-linux-gnu.tar.gz",
        "aarch64-apple-darwin.zip",
        "x86_64-pc-windows-msvc.zip",
    ]
    .map(|target| format!("baylee-client-{RELEASE}-{target}"))
    .into()
}

/// A release whose archive is nothing but zeros, and as slow or fast as the
/// line. It is never finished, so nothing ever looks at the signature.
fn origin() -> anyhow::Result<u16> {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
    let port = listener.local_addr()?.port();
    // Ends with the test's process.
    thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            thread::spawn(move || answer(stream));
        }
    });
    Ok(port)
}

fn answer(mut stream: TcpStream) -> std::io::Result<()> {
    let mut asked = BufReader::new(stream.try_clone()?);
    loop {
        let (mut first, mut range, mut host) = (String::new(), None, String::new());
        if asked.read_line(&mut first)? == 0 {
            return Ok(());
        }
        loop {
            let mut line = String::new();
            if asked.read_line(&mut line)? == 0 || line.trim().is_empty() {
                break;
            }
            let (name, value) = line.split_once(':').unwrap_or_default();
            match name.to_ascii_lowercase().as_str() {
                "range" => range = value.trim().strip_prefix("bytes=").map(str::to_owned),
                "host" => value.trim().clone_into(&mut host),
                _ => {}
            }
        }
        let path = first.split(' ').nth(1).unwrap_or_default().to_owned();
        if archives().iter().any(|name| path.ends_with(name)) {
            let (from, to) = range
                .as_deref()
                .and_then(|r| r.split_once('-'))
                .map_or((0, ARCHIVE - 1), |(from, to)| {
                    (from.parse().unwrap_or(0), to.parse().unwrap_or(ARCHIVE - 1))
                });
            let status = if range.is_some() {
                format!("206 Partial Content\r\nContent-Range: bytes {from}-{to}/{ARCHIVE}")
            } else {
                "200 OK".to_owned()
            };
            let mut left = to + 1 - from;
            write!(
                stream,
                "HTTP/1.1 {status}\r\nAccept-Ranges: bytes\r\nETag: \"zeros\"\r\nContent-Length: {left}\r\n\r\n"
            )?;
            let zeros = [0; 16 * 1024];
            while left > 0 {
                let piece = left.min(zeros.len() as u64);
                stream.write_all(&zeros[..piece as usize])?;
                left -= piece;
            }
            continue;
        }
        let body = if path.starts_with("/releases") {
            releases(&host)
        } else {
            "0".repeat(64)
        };
        write!(
            stream,
            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\n\r\n{body}",
            body.len()
        )?;
    }
}

fn releases(host: &str) -> String {
    let asset = |name: String, size: u64| json!({"name": name, "size": size, "browser_download_url": format!("http://{host}/{name}")});
    let assets: Vec<_> = archives()
        .into_iter()
        .flat_map(|name| {
            [
                asset(format!("{name}.sha256"), 64),
                asset(format!("{name}.sig"), 64),
                asset(name, ARCHIVE),
            ]
        })
        .collect();
    json!([{
        "tag_name": format!("v{RELEASE}"), "draft": false, "prerelease": false,
        "html_url": format!("http://{host}/page"), "body": "", "assets": assets,
    }])
    .to_string()
}

/// What the line carried in one second.
struct Second {
    /// The download's kilobytes.
    update: u64,
    /// The longest a frame of the table took over it.
    game: Duration,
}

/// Watches the line for `seconds`, and that the table stays up.
fn watch(client: &Client, (game, update): (&Wire, &Wire), seconds: usize) -> Result<Vec<Second>> {
    let mut seen = Vec::new();
    let _ = game.waited();
    for second in 0..seconds {
        let before = update.carried();
        thread::sleep(Duration::from_secs(1));
        seen.push(Second {
            update: (update.carried() - before) / 1000,
            game: game.waited(),
        });
        if second % 10 == 9 {
            let screen = client.screen()?;
            ensure!(screen.in_duel(), "the table closed");
            ensure!(!screen.shows("Connection lost"), "the table was lost");
        }
    }
    let row = |of: fn(&Second) -> u64| -> Vec<u64> { seen.iter().map(of).collect() };
    eprintln!("update KB/s {:?}", row(|s| s.update));
    eprintln!("game ms     {:?}", row(|s| s.game.as_millis() as u64));
    Ok(seen)
}

fn rate(seconds: &[Second]) -> u64 {
    seconds.iter().map(|s| s.update).sum::<u64>() / seconds.len() as u64
}

/// A full socket can leave the line idle even before the first late frame.
/// Only a pause after the game has had to wait counts as yielding to it.
fn pause(seconds: &[Second]) -> Option<usize> {
    let crowded = seconds.iter().position(|s| s.game > LATE)?;
    seconds
        .windows(3)
        .enumerate()
        .skip(crowded + 1)
        .find(|(_, three)| three.iter().all(|s| s.update < 20))
        .map(|(start, _)| start)
}

#[test]
fn quiet_before_the_first_late_frame_is_not_a_pause() {
    let seconds = [0, 0, 0, 0, 297, 603, 16, 0, 0, 603].map(|update| Second {
        update,
        game: Duration::from_millis(if update == 603 { 807 } else { 0 }),
    });
    assert_eq!(pause(&seconds[..8]), None);
    assert_eq!(pause(&seconds), Some(6));
}

/// The download keeps to its rate while there is room, stands still when the
/// table's frames come late, goes on more slowly, and is as fast as before a
/// few minutes after the line is.
#[test]
#[ignore = "opens a client window and needs a local stack: cargo dev e2e"]
fn a_download_makes_room_for_the_game_and_recovers() {
    let Some(port) = stack::port() else { return };
    let line = Line::new(WIDE);
    let game = Wire::over(&line, port).unwrap();
    let update = Wire::over(&line, origin().unwrap()).unwrap();
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    let into = std::env::temp_dir().join(format!("baylee-crowded-{}", now.as_nanos()));
    std::fs::create_dir(&into).unwrap();
    let launch = stack::launch(&game.origin())
        .env(
            "BAYLEE_UPDATE_API",
            &format!("{}/releases", update.origin()),
        )
        .env("BAYLEE_UPDATE_VERSION", "0.0.1")
        .env("BAYLEE_UPDATE_INTO", &into.display().to_string());
    let done = std::panic::catch_unwind(|| {
        e2e::run_with(launch, |client| {
            // The first press can meet the lobby still arriving.
            if client.enter_as_a_guest("Arven").is_err() {
                client.open_the_tables()?;
            }
            client.play_the_house_as_a_guest()?;
            let wires = (&game, &update);
            client.wait_for("the first question", Duration::from_secs(60), |s| {
                s.in_duel() && !s.at("/interaction/pending").is_null()
            })?;
            eprintln!("a wide line");
            let wide = watch(client, wires, 40)?;
            let before = rate(&wide[10..]);
            ensure!(
                (GENTLE * 7 / 10..=GENTLE * 11 / 10).contains(&before),
                "{before} KB/s beside a game"
            );

            eprintln!("a narrow line");
            line.set(NARROW);
            let narrow = watch(client, wires, 60)?;
            let still = pause(&narrow).context("no pause after a late game frame")?;
            ensure!(still < 30, "it stood still only after {still} s");
            let late = narrow[still + 3..].iter().filter(|s| s.game > LATE).count();
            ensure!(late < 10, "the table waited in {late} seconds after that");
            client.screenshot("narrow")?;

            eprintln!("a wide line again");
            line.set(WIDE);
            let slower = rate(&watch(client, wires, 30)?[10..]);
            ensure!(slower * 10 < before * 8, "{slower} KB/s after {before}");
            for minutes in 1..=8 {
                let again = rate(&watch(client, wires, 60)?[30..]);
                if again * 10 >= before * 9 {
                    eprintln!("{again} KB/s after {minutes} minutes");
                    client.screenshot("recovered")?;
                    return Ok(());
                }
            }
            anyhow::bail!("the rate never came back");
        });
    });
    let _ = std::fs::remove_dir_all(&into);
    if let Err(failed) = done {
        std::panic::resume_unwind(failed);
    }
}

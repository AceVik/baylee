//! The first turns of a game against the house, as a visitor plays them: a
//! guest signs in, takes a starter deck, opens a table for four, seats three
//! house players and plays until their second turn has come.
//!
//! The page is one canvas, so a step is keys where the client has them and a
//! press where a control stands at 1920 × 1080 otherwise. No step is believed:
//! each names the request it leads to, and the game itself is followed by the
//! turn its views show (`table`). A control that moved fails its own step, and
//! the picture beside the message shows where it went.

use std::time::{Duration, Instant};

use anyhow::{Context as _, Result, bail, ensure};

use super::drive::{Drive, Look};

/// The page's size, in the pixels the presses below are in.
pub(super) const LOOK: Look = Look {
    size: (1920, 1080),
    scale: 1.0,
    software: false,
};

/// How long one step may take to show an effect.
const PATIENCE: Duration = Duration::from_secs(30);

/// The turn at which the first turns are over: each of the four seats had one,
/// whoever began.
const LAST_TURN: u32 = 5;

struct Step {
    /// What the visitor does.
    what: &'static str,
    orders: &'static [&'static str],
    /// The request it leads to, `*` for any one part of the path.
    asks: &'static str,
}

const TO_THE_TABLE: [Step; 6] = [
    Step {
        what: "play as a guest",
        orders: &[
            "click 789 754",
            "sleep 1",
            "click 960 675",
            "type Wanderer",
            "key Enter",
        ],
        asks: "POST /auth/guest",
    },
    Step {
        what: "take a starter deck",
        orders: &[
            "sleep 6",
            // The guests' terms, to their end.
            "move 960 600",
            "wheel 960 600 0 20000",
            "wheel 960 600 0 20000",
            "sleep 1",
            "click 1352 898",
            "sleep 2",
            "click 291 28",
            "sleep 3",
            "click 1095 714",
        ],
        asks: "POST /decks/*/copy",
    },
    Step {
        what: "open a table",
        orders: &[
            "sleep 1",
            "click 185 28",
            "sleep 2",
            "click 382 276",
            "sleep 2",
            // Without a clock: a slow machine is not to lose on time.
            "click 1230 612",
            "sleep 1",
            // Endless loops broken: a development engine hosts no other table.
            "click 1124 784",
            "sleep 1",
            "click 1236 914",
        ],
        asks: "POST /lobby/games",
    },
    Step {
        what: "seat a first house player",
        orders: &["sleep 3", "click 995 383", "sleep 1", "click 840 533"],
        asks: "POST /lobby/games/*/seats/*",
    },
    Step {
        what: "seat a second",
        orders: &["sleep 2", "click 1316 383", "sleep 1", "click 1160 533"],
        asks: "POST /lobby/games/*/seats/*",
    },
    Step {
        what: "seat a third",
        orders: &["sleep 2", "click 1636 383", "sleep 1", "click 1480 533"],
        asks: "POST /lobby/games/*/seats/*",
    },
];

/// Plays, and says how long each step took. `limit` is for all of it.
pub(super) fn play(drive: &mut Drive, limit: Duration) -> Result<()> {
    let began = Instant::now();
    if let Err(error) = first_turns(drive, began, limit) {
        let picture = drive.order("shot failed").unwrap_or_default();
        let table = drive.server().table(|table| {
            format!(
                "{} views, turn {}, refused {:?}",
                table.views, table.turn, table.refused
            )
        });
        bail!(
            "{error:#}\n  asked: {}\n  table: {table}\n  complaints: {}\n  picture: {picture}",
            drive.server().asked().join(", "),
            drive.order("complaints").unwrap_or_default(),
        );
    }
    println!("web play: ok after {:.0} s", began.elapsed().as_secs_f64());
    Ok(())
}

/// The moving background plays from the approved file and from no other.
fn films(drive: &mut Drive, began: Instant, limit: Duration) -> Result<()> {
    drive.server().forges_films(true);
    obey(drive, &["go"])?;
    drive.drawn(limit)?;
    until(drive, "fetch a film", |drive| {
        !drive.server().films().is_empty()
    })?;
    obey(drive, &["sleep 6"])?;
    let shown = film(drive)?;
    ensure!(shown == 0, "{shown} pictures of a film with a wrong digest");
    println!("no forged film ({:.0} s)", began.elapsed().as_secs_f64());

    drive.server().forges_films(false);
    obey(drive, &["go"])?;
    println!("{}", drive.drawn(limit)?);
    let asked = Instant::now();
    // More than the first: they follow one another.
    while film(drive)? < 30 {
        ensure!(
            asked.elapsed() < PATIENCE,
            "the moving background does not move"
        );
        obey(drive, &["sleep 1"])?;
    }
    println!("the film runs ({:.0} s)", began.elapsed().as_secs_f64());
    Ok(())
}

/// How many of a film's pictures the page has drawn.
fn film(drive: &mut Drive) -> Result<u32> {
    let shown = drive.order("eval window.__watch.film")?;
    shown
        .trim()
        .parse()
        .with_context(|| format!("no number of pictures: {shown}"))
}

fn first_turns(drive: &mut Drive, began: Instant, limit: Duration) -> Result<()> {
    films(drive, began, limit)?;
    obey(drive, &["sleep 3"])?;
    for step in &TO_THE_TABLE {
        let before = drive.server().answered(step.asks);
        obey(drive, step.orders)?;
        until(drive, step.what, |drive| {
            drive.server().answered(step.asks) > before
        })?;
        println!("{} ({:.0} s)", step.what, began.elapsed().as_secs_f64());
    }
    obey(drive, &["sleep 3", "click 1745 95"])?;
    until(drive, "sit down", |drive| {
        drive.server().table(|table| table.views > 0)
    })?;
    println!("sat down ({:.0} s)", began.elapsed().as_secs_f64());
    // The table arrives beneath its cover, and the hand is asked about when
    // that is gone. Until then a key says nothing, so it is pressed again.
    let views = drive.server().table(|table| table.views);
    let asked = Instant::now();
    while drive.server().table(|table| table.views) == views {
        ensure!(asked.elapsed() < 2 * PATIENCE, "the hand cannot be kept");
        obey(drive, &["sleep 2", "key k", "sleep 1"])?;
    }
    println!("kept the hand ({:.0} s)", began.elapsed().as_secs_f64());

    while drive.server().table(|table| table.turn) < LAST_TURN {
        ensure!(
            began.elapsed() < limit,
            "turn {} after {} s, which is not {LAST_TURN}",
            drive.server().table(|table| table.turn),
            limit.as_secs()
        );
        let views = drive.server().table(|table| table.views);
        obey(drive, &["key Space", "sleep 1"])?;
        if drive.server().table(|table| table.views) == views {
            // Nothing to pass: a card too many is asked for at the end of the
            // first turn. The first of the hand, and yes.
            obey(
                drive,
                &["click 610 985", "sleep 0.5", "key Space", "sleep 1"],
            )?;
        }
        is_well(drive)?;
    }
    println!(
        "turn {LAST_TURN} ({:.0} s): {}",
        began.elapsed().as_secs_f64(),
        drive.order("watch 5")?
    );
    is_well(drive)
}

/// Fails on anything the browser's console calls an error, on a file the
/// build does not hold, and on a table that refused something.
fn is_well(drive: &mut Drive) -> Result<()> {
    let complaints = drive.order("complaints")?;
    ensure!(complaints.is_empty(), "the page complains");
    let missing = drive.server().missing();
    ensure!(missing.is_empty(), "missing from the build: {missing:?}");
    ensure!(
        drive.server().table(|table| table.refused.is_empty()),
        "the table refused something"
    );
    Ok(())
}

fn obey(drive: &mut Drive, orders: &[&str]) -> Result<()> {
    for order in orders {
        drive.order(order)?;
    }
    Ok(())
}

fn until(drive: &mut Drive, what: &str, done: impl Fn(&Drive) -> bool) -> Result<()> {
    let began = Instant::now();
    while !done(drive) {
        ensure!(
            began.elapsed() < PATIENCE,
            "could not {what}: nothing came of it in {} s",
            PATIENCE.as_secs()
        );
        std::thread::sleep(Duration::from_millis(100));
    }
    is_well(drive)
}

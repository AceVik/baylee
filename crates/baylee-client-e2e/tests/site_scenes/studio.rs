//! What every scene needs: a client with the card pictures at hand, a camera,
//! and one lossless take with the list of card pictures it could have shown.
use anyhow::Context as _;
use baylee_client_e2e::prelude::*;
use serde_json::{Value, json};
use std::{
    env, fs,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

/// Where the takes go; a run without it films nothing.
const FILM: &str = "BAYLEE_SITE_FILM";
/// The website's frame, 1200×703, at the size the desktop layout begins: the
/// smallest window has the largest cards and words in the picture.
pub const FRAME: Viewport = Viewport::new("site", 1280, 750);
/// Physical pixels to a logical one: 1920 across, which the website's 1200
/// are scaled down from.
const SCALE: &str = "1.5";

/// A window of another shape than the picture, which `cargo tools site film
/// --crop` cuts out of it.
pub struct Frame {
    pub viewport: Viewport,
    pub scale: &'static str,
}

impl Frame {
    pub fn of(&self, launch: Launch) -> Launch {
        launch
            .viewport(self.viewport)
            .env("BAYLEE_DEV_SCALE", self.scale)
    }
}

/// The table above, the hand and the bars under the picture's foot: cards of
/// the fight stand larger than in a window as low as the picture.
pub const FRAME_TALL: Frame = Frame {
    viewport: Viewport::new("site-tall", 1280, 1010),
    scale: "1.4",
};

/// A client for a scene: English, by day, with motion, in the frame, and
/// with a picture cache every scene shares, so a card is never half loaded.
pub fn launch(film: &Path) -> Launch {
    Launch::new()
        .lang("en")
        .viewport(FRAME)
        .preference("reduce_motion", json!(false))
        .preference("sky", json!("day"))
        .env("BAYLEE_DEV_SCALE", SCALE)
        .env("BAYLEE_DEV_IDLE_EXIT", "600")
        .env("BAYLEE_DEV_SEED", "1218")
        .env("XDG_CACHE_HOME", &film.join("cache").to_string_lossy())
        .env("BAYLEE_DEV_LOOKS", &looks().to_string_lossy())
}

/// The sleeves and playmats the scenes wear: `BAYLEE_DEV_LOOKS`, else the
/// example designs. Their keys are the scenes' own names for them.
fn looks() -> PathBuf {
    env::var_os("BAYLEE_DEV_LOOKS").map_or_else(
        || PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data/looks/examples"),
        PathBuf::from,
    )
}

/// Runs one scene and closes its client, whatever happened. Without
/// `BAYLEE_SITE_FILM` it does nothing: the ordinary suite films no scene.
pub fn scene(
    name: &str,
    launch: impl FnOnce(Launch) -> Launch,
    play: impl FnOnce(&mut Client, &Studio) -> Result<()>,
) {
    let Some(film) = env::var_os(FILM).map(PathBuf::from) else {
        return;
    };
    assert!(film.is_absolute(), "{FILM} names an absolute directory");
    let studio = Studio {
        dir: film.join(name),
    };
    fs::create_dir_all(&studio.dir).expect("the scene's directory");
    e2e::run_with(launch(self::launch(&film)), |client| play(client, &studio));
}

/// How a take is recorded.
#[derive(Clone, Copy)]
pub struct Take {
    /// Seconds of the picture's own time.
    pub seconds: f32,
    /// Frames a second of the loop.
    pub fps: u32,
    /// How many times slower than the picture's time the clock runs, so the
    /// recorder keeps up. One for what moves on the wall clock.
    pub slower: u32,
}

pub struct Studio {
    dir: PathBuf,
}

/// The harness answered what was asked.
fn asked(client: &Client, route: &str, body: &Value) -> Result<Value> {
    let answer = client
        .devctl()
        .post_within(route, body, Duration::from_secs(60))?;
    ensure!(answer["error"].is_null(), "{route} {body}: {answer}");
    Ok(answer)
}

/// Asks the harness for a staged piece of a scene (`/seed`, `/advent`, …).
pub fn stage(client: &Client, route: &str, body: &Value) -> Result<Value> {
    asked(client, route, body)
}

/// Waits until every card picture the client asked for has arrived, and
/// answers which it holds.
fn arrived(client: &Client) -> Result<Value> {
    let deadline = Instant::now() + Duration::from_secs(60);
    loop {
        let answer = asked(client, "images", &json!({"pictures": true}))?;
        if answer["waiting"] == 0 {
            return Ok(answer);
        }
        ensure!(
            Instant::now() < deadline,
            "{} card pictures never arrived",
            answer["waiting"]
        );
        std::thread::sleep(Duration::from_millis(250));
    }
}

/// Lets go of every card picture an earlier screen loaded, so that the lists
/// beside the take name what its own screens draw.
pub fn start_over(client: &Client) -> Result<()> {
    asked(client, "images", &json!({"start_over": true}))?;
    arrived(client)?;
    client.settled()?;
    Ok(())
}

impl Studio {
    /// Every card picture the client holds has arrived; written down for
    /// `cargo tools site pictures`.
    pub fn pictures(&self, client: &Client, when: &str) -> Result<()> {
        let path = self.dir.join(format!("pictures-{when}.json"));
        Ok(fs::write(
            path,
            serde_json::to_vec_pretty(&arrived(client)?)?,
        )?)
    }

    /// A still for looking at, beside the take.
    pub fn still(&self, client: &Client, name: &str) -> Result<()> {
        let path = self.dir.join(format!("{name}.png"));
        asked(client, "screenshot", &json!({"path": path}))?;
        // The answer comes before the file.
        std::thread::sleep(Duration::from_millis(600));
        Ok(())
    }

    /// Records one take while `act` plays, at `take`'s pace. The frames
    /// replace the scene's last ones in `<scene>/take`.
    pub fn roll(
        &self,
        client: &Client,
        take: Take,
        act: impl FnOnce(&Client, &dyn Fn(f32)) -> Result<()>,
    ) -> Result<()> {
        self.pictures(client, "before")?;
        // A covered window's first frames are black: the still lifts it.
        self.still(client, "opening")?;
        #[allow(clippy::cast_precision_loss)]
        let slower = take.slower as f32;
        client.timescale(1.0 / slower)?;
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let wall_ms = (take.seconds * slower * 1000.0).round() as u32;
        ensure!(
            take.fps.is_multiple_of(take.slower),
            "a whole recording rate"
        );
        let started = asked(
            client,
            "recording/start",
            &json!({"duration_ms": wall_ms, "fps": take.fps / take.slower}),
        )?;
        let began = Instant::now();
        let recorded = PathBuf::from(
            started["recording"]["directory"]
                .as_str()
                .context("a recording has a directory")?,
        );
        // Waits until this second of the picture.
        let cue = |second: f32| {
            let due = Duration::from_secs_f32(second * slower);
            std::thread::sleep(due.saturating_sub(began.elapsed()));
        };
        act(client, &cue)?;
        let deadline = began + Duration::from_millis(u64::from(wall_ms)) + Duration::from_secs(60);
        let status = loop {
            std::thread::sleep(Duration::from_millis(250));
            let answer = client
                .devctl()
                .get("recording/status", Duration::from_secs(10))?;
            let status = answer["recording"].clone();
            match status["phase"].as_str() {
                Some("complete") => break status,
                Some("cancelled" | "failed") | None => bail!("the take broke off: {status}"),
                Some(_) => ensure!(Instant::now() < deadline, "the take never ended: {status}"),
            }
        };
        client.timescale(1.0)?;
        self.pictures(client, "after")?;
        let kept = self.dir.join("take");
        let _ = fs::remove_dir_all(&kept);
        fs::rename(&recorded, &kept)
            .with_context(|| format!("moving {} to {}", recorded.display(), kept.display()))?;
        println!(
            "{}: {} frames, {} dropped",
            kept.display(),
            status["written"],
            status["dropped"]
        );
        Ok(())
    }
}

/// Takes the tools out of the picture and stages what happened before the
/// deal: turns, buried cards and the chairs' names.
pub fn film_set(client: &Client, past: &Value) -> Result<()> {
    asked(client, "seed", &json!({"past": past}))?;
    asked(client, "shell", &json!({"filming": "true"}))?;
    Ok(())
}

/// The pointer over nothing at a table: the hand drawer's right end.
pub fn park(client: &Client) -> Result<()> {
    let window = client.viewport();
    #[allow(clippy::cast_precision_loss)] // a window of a few thousand pixels
    let (width, height) = (window.width as f32, window.height as f32);
    pointer_away(client, (width - 65.0, height - 60.0))
}

/// The pointer to a place where nothing answers it.
pub fn pointer_away(client: &Client, to: (f32, f32)) -> Result<()> {
    client.hover(at(to.0, to.1))
}

/// A drag with the middle button, in steps as a hand makes it.
fn middle_drag(client: &Client, from: (f32, f32), by: (f32, f32)) -> Result<()> {
    const STEPS: u8 = 6;
    let put = |part: f32| {
        asked(
            client,
            "pointer",
            &json!({
                "x": from.0 + by.0 * part,
                "y": from.1 + by.1 * part,
                "button": "middle",
                "hold": true,
            }),
        )
    };
    for step in 0..=STEPS {
        put(f32::from(step) / f32::from(STEPS))?;
    }
    asked(
        client,
        "pointer",
        &json!({"release": true, "button": "middle"}),
    )?;
    Ok(())
}

/// The camera as a player moves it: nearer by dragging `up` pixels with
/// Control held, then across the table by `pan`. Ends with the pointer
/// parked and the picture at rest.
pub fn camera(client: &Client, up: f32, pan: (f32, f32)) -> Result<()> {
    const HANDLE: (f32, f32) = (640.0, 300.0);
    if up != 0.0 {
        asked(client, "key", &json!({"name": "ControlLeft", "hold": true}))?;
        let dragged = middle_drag(client, HANDLE, (0.0, -up));
        asked(
            client,
            "key",
            &json!({"name": "ControlLeft", "release": true}),
        )?;
        dragged?;
    }
    if pan != (0.0, 0.0) {
        middle_drag(client, HANDLE, pan)?;
    }
    park(client)?;
    std::thread::sleep(Duration::from_millis(800));
    Ok(())
}

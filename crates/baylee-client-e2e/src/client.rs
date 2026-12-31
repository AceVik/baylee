//! A client under test: started isolated, driven and read through its
//! harness, and always closed.
//!
//! Each client gets directories of its own for configuration, cache and data,
//! a free loopback port, a passive and silent window at scale 1,
//! and dead loopback addresses for the gateway and the updater: without
//! `BAYLEE_GATEWAY` a client takes the production gateway, even one that is
//! only ever asked to play offline. Dropping a [`Client`] kills it and waits
//! for it; [`Client::close`] also proves its port closed. A test process that
//! aborts leaves the client to its own idle exit (`BAYLEE_DEV_IDLE_EXIT`).
use crate::{
    devctl::Devctl,
    monitor::Monitor,
    screen::{Reach, Rect, Screen, Target},
    viewport::{TextStep, Viewport},
};
use anyhow::{Context, Result, bail, ensure};
use serde_json::{Map, Value, json};
use std::{
    fs,
    io::ErrorKind,
    net::{SocketAddr, TcpListener, TcpStream},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    time::{Duration, Instant},
};

mod pad;
mod touch;

/// How a client is started. Everything has a default; a test names only
/// what it is about.
#[derive(Clone, Debug)]
pub struct Launch {
    viewport: Viewport,
    text_step: TextStep,
    lang: String,
    settings: Map<String, Value>,
    preferences: Map<String, Value>,
    env: Vec<(String, String)>,
    args: Vec<String>,
    monitor: Option<Monitor>,
}

impl Default for Launch {
    fn default() -> Self {
        Self {
            viewport: Viewport::LAPTOP,
            text_step: TextStep::M,
            lang: "en".to_owned(),
            settings: Map::new(),
            preferences: Map::from_iter([(
                // Every game would begin with a roll for the first turn, and a
                // walk that is about something else would wait for it to go.
                "dice".to_owned(),
                serde_json::json!({"throws": "off"}),
            )]),
            env: Vec::new(),
            args: Vec::new(),
            monitor: None,
        }
    }
}

impl Launch {
    /// The defaults: 1440 × 900, English, text step M.
    pub fn new() -> Self {
        Self::default()
    }

    /// The window size to open at.
    #[must_use]
    pub fn viewport(mut self, viewport: Viewport) -> Self {
        self.viewport = viewport;
        self
    }

    /// The interface's text step (fixed for the client's life:
    /// `BAYLEE_TEXT_STEP`).
    #[must_use]
    pub fn text_step(mut self, step: TextStep) -> Self {
        self.text_step = step;
        self
    }

    /// The interface language (`"en"`, `"de"`).
    #[must_use]
    pub fn lang(mut self, lang: &str) -> Self {
        lang.clone_into(&mut self.lang);
        self
    }

    /// One device setting written to `client-settings.json` before launch.
    #[must_use]
    pub fn setting(mut self, key: &str, value: Value) -> Self {
        self.settings.insert(key.to_owned(), value);
        self
    }

    /// A player preference in the isolated offline profile, such as `reduce_motion`.
    #[must_use]
    pub fn preference(mut self, key: &str, value: Value) -> Self {
        self.preferences.insert(key.to_owned(), value);
        self
    }

    /// An environment variable for the client.
    #[must_use]
    pub fn env(mut self, key: &str, value: &str) -> Self {
        self.env.push((key.to_owned(), value.to_owned()));
        self
    }

    /// An argument for the client, as a launcher passes a `baylee:` link
    /// on a cold start.
    #[must_use]
    pub fn arg(mut self, arg: &str) -> Self {
        self.args.push(arg.to_owned());
        self
    }

    /// The screen to open on, instead of `BAYLEE_E2E_MONITOR`'s.
    #[must_use]
    pub fn monitor(mut self, monitor: Monitor) -> Self {
        self.monitor = Some(monitor);
        self
    }

    /// The viewport it opens at.
    pub fn opens_at(&self) -> Viewport {
        self.viewport
    }
}

/// A key, with the modifiers held while it is pressed. Physical names
/// (`KeyK`, `Digit1`, `ArrowLeft`, `Space`, `Enter`); a single letter or
/// digit is accepted for its key.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Key {
    name: String,
    /// The modifiers held, by the harness's names for them.
    held: Vec<&'static str>,
    produces: Option<String>,
}

impl Key {
    /// A key by name.
    pub fn named(name: &str) -> Self {
        Self {
            name: name.to_owned(),
            ..Self::default()
        }
    }

    fn holding(mut self, modifier: &'static str) -> Self {
        self.held.push(modifier);
        self
    }

    /// With Shift held.
    #[must_use]
    pub fn shift(self) -> Self {
        self.holding("shift")
    }

    /// With Control held.
    #[must_use]
    pub fn ctrl(self) -> Self {
        self.holding("ctrl")
    }

    /// With Alt/Option held.
    #[must_use]
    pub fn alt(self) -> Self {
        self.holding("alt")
    }

    /// With Command (macOS) or the Windows key held.
    #[must_use]
    pub fn command(self) -> Self {
        self.holding("super")
    }

    /// The character the key types on the layout under test (`Digit7` with
    /// Shift is `/` on a German keyboard).
    #[must_use]
    pub fn producing(mut self, character: &str) -> Self {
        self.produces = Some(character.to_owned());
        self
    }

    fn body(&self) -> Value {
        let mut body = json!({"name": self.name});
        for modifier in &self.held {
            body[*modifier] = json!(true);
        }
        if let Some(character) = &self.produces {
            body["char"] = json!(character);
        }
        body
    }
}

impl From<&str> for Key {
    fn from(name: &str) -> Self {
        Self::named(name)
    }
}

/// How long the waits wait.
const STARTUP: Duration = Duration::from_secs(90);
const WAIT: Duration = Duration::from_secs(20);
const POLL: Duration = Duration::from_millis(100);
const READ: Duration = Duration::from_secs(15);
const SHOT: Duration = Duration::from_secs(120);
/// What one line of the harness's wheel moves a list, in logical pixels
/// (`baylee_client_kit::scroll::WHEEL_LINE`).
const WHEEL_LINE: f32 = 32.0;
/// How often the wheel is turned to bring one target into view.
const REACH_TURNS: usize = 6;

/// A running client, owned by one test.
pub struct Client {
    devctl: Devctl,
    child: Option<Child>,
    binary: PathBuf,
    dir: PathBuf,
    viewport: Viewport,
    shots: u32,
}

impl Client {
    /// Starts the client at `binary` with its files under `dir`, and returns
    /// once the startup veil has lifted and the first screen is still.
    pub fn start(binary: &Path, launch: &Launch, dir: &Path) -> Result<Self> {
        ensure!(
            binary.is_file(),
            "no client at {}: build it with `cargo build -p baylee-client -p baylee-engine-local --features dev-control` \
             or run the suite through `cargo dev e2e`",
            binary.display()
        );
        let config = dir.join("config");
        fs::create_dir_all(config.join("baylee"))?;
        // A client started again keeps what it wrote itself, such as the
        // guest it is at a gateway.
        let kept = config.join("baylee/client-settings.json");
        let mut settings = match fs::read(&kept) {
            Ok(bytes) => serde_json::from_slice(&bytes).context("the client's own settings")?,
            Err(_) => json!({
                "lang": launch.lang,
                "feedback_url": "",
                "report_url": "",
                "usage_count": false,
                "gateways": [],
            }),
        };
        for (key, value) in &launch.settings {
            settings[key] = value.clone();
        }
        fs::write(&kept, serde_json::to_vec_pretty(&settings)?)?;
        if !launch.preferences.is_empty() {
            fs::write(
                config.join("baylee/preferences.json"),
                serde_json::to_vec_pretty(&launch.preferences)?,
            )?;
        }
        let (monitor, built_in) = launch
            .monitor
            .map_or_else(Monitor::from_env, Ok)?
            .resolve()?;
        let port = free_port()?;
        let home = dir.join("home");
        let runtime = dir.join("runtime");
        fs::create_dir_all(&home)?;
        fs::create_dir_all(&runtime)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&runtime, fs::Permissions::from_mode(0o700))?;
        }
        let mut command = Command::new(binary);
        // A relative Wayland socket belongs to the compositor's runtime
        // directory. Resolve it before giving this client its own directory.
        if let (Some(parent), Some(socket)) = (
            std::env::var_os("XDG_RUNTIME_DIR"),
            std::env::var_os("WAYLAND_DISPLAY"),
        ) {
            command.env("WAYLAND_DISPLAY", Path::new(&parent).join(socket));
        }
        command
            .env("HOME", home)
            .env("XDG_RUNTIME_DIR", runtime)
            .env("XDG_STATE_HOME", dir.join("state"))
            .env("XDG_CONFIG_HOME", &config)
            .env("XDG_CACHE_HOME", dir.join("cache"))
            .env("XDG_DATA_HOME", dir.join("data"))
            .env("BAYLEE_DEV_CONTROL", port.to_string())
            .env("BAYLEE_DEV_PASSIVE", "1")
            .env("BAYLEE_DEV_SOUND", "")
            .env("BAYLEE_DEV_SCALE", "1")
            .env("BAYLEE_DEV_WINDOW", launch.viewport.spelled())
            .env("BAYLEE_DEV_IDLE_EXIT", "120")
            .env("BAYLEE_TEXT_STEP", launch.text_step.stored().to_string())
            // A dead loopback port: nothing a test does reaches a real gateway.
            .env("BAYLEE_GATEWAY", "http://127.0.0.1:9")
            .env("BAYLEE_UPDATE_API", "http://127.0.0.1:9/updates-disabled")
            .env_remove("BAYLEE_DEV_MONITOR")
            .stdin(Stdio::null())
            .stdout(fs::File::create(dir.join("client.stdout.log"))?)
            .stderr(fs::File::create(dir.join("client.stderr.log"))?);
        if let Some(monitor) = &monitor {
            command.env("BAYLEE_DEV_MONITOR", monitor);
        }
        for (key, value) in &launch.env {
            command.env(key, value);
        }
        command.args(&launch.args);
        let child = command
            .spawn()
            .with_context(|| format!("starting {}", binary.display()))?;
        let mut client = Self {
            devctl: Devctl::new(port),
            child: Some(child),
            binary: binary.to_owned(),
            dir: dir.to_owned(),
            viewport: launch.viewport,
            shots: 0,
        };
        client.await_harness()?;
        if let Some(display) = built_in {
            client.confirm_monitor(display)?;
        }
        client.wait_for("the startup veil to lift", WAIT * 3, Screen::at_rest)?;
        client.confirm_size(launch.viewport)?;
        client.settled()?;
        Ok(client)
    }

    /// Starts another client from the same program, its files under `name`
    /// in this one's folder. It closes when it is dropped.
    pub fn beside(&self, name: &str, launch: &Launch) -> Result<Self> {
        Self::start(&self.binary, launch, &self.dir.join(name))
    }

    /// The harness answers, or the client died trying.
    fn await_harness(&mut self) -> Result<()> {
        let deadline = Instant::now() + STARTUP;
        loop {
            if self.devctl.get("health", Duration::from_secs(2)).is_ok() {
                return Ok(());
            }
            if let Some(status) = self
                .child
                .as_mut()
                .and_then(|c| c.try_wait().ok().flatten())
            {
                bail!(
                    "the client exited during startup ({status}); was it built with \
                     `--features dev-control`? Its log: {}",
                    self.dir.join("client.stderr.log").display()
                );
            }
            ensure!(
                Instant::now() < deadline,
                "the client's harness did not answer within {STARTUP:?}"
            );
            std::thread::sleep(Duration::from_millis(250));
        }
    }

    /// The built-in display is where the index said it would be.
    fn confirm_monitor(&self, display: crate::monitor::BuiltIn) -> Result<()> {
        let monitors = self.devctl.get("monitors", READ)?;
        let listed = monitors["monitors"]
            .as_array()
            .into_iter()
            .flatten()
            .find(|m| m["index"] == display.index);
        let size = listed.map(|m| (m["width"].as_u64(), m["height"].as_u64()));
        ensure!(
            size == Some((Some(display.width.into()), Some(display.height.into()))),
            "monitor {} is not the built-in display ({}×{}): {monitors}; \
             set BAYLEE_E2E_MONITOR",
            display.index,
            display.width,
            display.height
        );
        Ok(())
    }

    /// The window is the size asked for, or the screen cannot hold it.
    fn confirm_size(&mut self, viewport: Viewport) -> Result<()> {
        let deadline = Instant::now() + WAIT;
        loop {
            let health = self.devctl.get("health", READ)?;
            let size = (number(&health, "width"), number(&health, "height"));
            if viewport.is(size.0, size.1) {
                self.viewport = viewport;
                return Ok(());
            }
            ensure!(
                Instant::now() < deadline,
                "the window stays {}×{} where {viewport} was asked for: \
                 the screen cannot hold it at scale 1",
                size.0,
                size.1
            );
            std::thread::sleep(POLL);
        }
    }

    /// The harness itself, for a route this type has no word for.
    pub fn devctl(&self) -> &Devctl {
        &self.devctl
    }

    /// The process, while it runs: for what is read from outside it.
    pub fn pid(&self) -> Option<u32> {
        self.child.as_ref().map(Child::id)
    }

    /// Where this test's files are: logs, screenshots, failure dumps.
    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// The viewport the window is at.
    pub fn viewport(&self) -> Viewport {
        self.viewport
    }

    /// What the client shows now.
    pub fn screen(&self) -> Result<Screen> {
        let health = self.devctl.get("health", READ)?;
        let state = self.devctl.get("state", READ)?;
        Ok(Screen::new(
            state,
            (number(&health, "width"), number(&health, "height")),
        ))
    }

    /// The screen once nothing on it moves: the startup veil is gone, the
    /// front door is still, and two readings a beat apart draw the same lobby
    /// tree and the same controls. The HUD's nodes (`ui_nodes`) are not
    /// compared: the seat chips and clocks breathe, and a table would never
    /// settle. At the table this waits for the buttons to hold still.
    pub fn settled(&self) -> Result<Screen> {
        let deadline = Instant::now() + WAIT;
        let mut last = self.screen()?;
        loop {
            std::thread::sleep(POLL * 2);
            let now = self.screen()?;
            if now.at_rest() && now.fingerprint() == last.fingerprint() {
                return Ok(now);
            }
            if Instant::now() >= deadline {
                self.keep("unsettled", &now);
                bail!("the screen did not come to rest within {WAIT:?}");
            }
            last = now;
        }
    }

    /// Wait for a specific on-screen control to keep its geometry across
    /// consecutive readings. A spinner or blinking caret elsewhere in the
    /// same sheet must not prevent a pointer action.
    pub fn steady_control(&self, name: &str) -> Result<Screen> {
        let last = std::cell::Cell::new(None);
        self.wait_until(name, |screen| {
            let rect = screen.control(name).map(|c| c.rect);
            let previous = last.replace(rect);
            screen.at_rest()
                && rect == previous
                && rect.is_some_and(|r| !r.is_empty() && screen.window().contains(&r, 1.))
        })
    }

    /// The first screen on which `holds` is true, waiting up to 20 s.
    pub fn wait_until(&self, what: &str, holds: impl Fn(&Screen) -> bool) -> Result<Screen> {
        self.wait_for(what, WAIT, holds)
    }

    /// [`Client::wait_until`] with a deadline of its own.
    pub fn wait_for(
        &self,
        what: &str,
        limit: Duration,
        holds: impl Fn(&Screen) -> bool,
    ) -> Result<Screen> {
        let deadline = Instant::now() + limit;
        loop {
            let screen = self.screen()?;
            if holds(&screen) {
                return Ok(screen);
            }
            if Instant::now() >= deadline {
                self.keep("timeout", &screen);
                bail!("waited {limit:?} for {what}");
            }
            std::thread::sleep(POLL);
        }
    }

    /// Where a target is drawn once a pointer can reach its middle, and the
    /// screen that says so. One that a scrolling box holds below or above
    /// the fold is scrolled to first, the wheel turned over that box as a
    /// player turns it; one that no wheel brings back is refused
    /// ([`Screen::reach`]).
    pub fn reach(&self, target: &Target) -> Result<(Screen, Rect)> {
        let mut screen = self.screen()?;
        let mut was = None;
        for _ in 0..REACH_TURNS {
            let (rect, reach) = screen
                .reach(target)
                .inspect_err(|_| self.keep("miss", &screen))?;
            let Reach::Scroll { over, by } = reach else {
                return Ok((screen, rect));
            };
            if was == Some(rect) {
                self.keep("unscrolled", &screen);
                bail!("the wheel over {over} does not move {target} at {rect} into view");
            }
            was = Some(rect);
            let (x, y) = over.centre();
            self.devctl.post("pointer", &json!({"x": x, "y": y}))?;
            self.devctl
                .post("scroll", &json!({"y": -(by / WHEEL_LINE)}))?;
            screen = self.settled()?;
        }
        self.keep("unscrolled", &screen);
        bail!("{target} is still out of view after {REACH_TURNS} turns of the wheel")
    }

    /// Clicks a target where it is drawn, once its middle is in view.
    pub fn click(&self, target: impl Into<Target>) -> Result<()> {
        let (screen, rect) = self.reach(&target.into())?;
        let (x, y) = rect.centre();
        screen.refuse_a_real_gateway(x, y)?;
        self.devctl.post(
            "pointer",
            &json!({"x": x, "y": y, "button": "left", "press": true}),
        )?;
        Ok(())
    }

    /// Clicks with the right button, once the target's middle is in view.
    pub fn right_click(&self, target: impl Into<Target>) -> Result<()> {
        let (screen, rect) = self.reach(&target.into())?;
        let (x, y) = rect.centre();
        screen.refuse_a_real_gateway(x, y)?;
        self.devctl.post(
            "pointer",
            &json!({"x": x, "y": y, "button": "right", "press": true}),
        )?;
        Ok(())
    }

    /// Moves the pointer over a target, once its middle is in view, and
    /// leaves it there.
    pub fn hover(&self, target: impl Into<Target>) -> Result<()> {
        let (_, rect) = self.reach(&target.into())?;
        let (x, y) = rect.centre();
        self.devctl.post("pointer", &json!({"x": x, "y": y}))?;
        Ok(())
    }

    /// Presses the left button over `from`, moves to `to` and lets go there.
    pub fn drag(&self, from: impl Into<Target>, to: impl Into<Target>) -> Result<()> {
        let (fx, fy) = self.locate(&from.into())?.centre();
        let (tx, ty) = self.locate(&to.into())?.centre();
        self.devctl.post(
            "pointer",
            &json!({"x": fx, "y": fy, "button": "left", "hold": true}),
        )?;
        self.devctl.post("pointer", &json!({"x": tx, "y": ty}))?;
        self.devctl.post("pointer", &json!({"release": true}))?;
        Ok(())
    }

    /// Presses the left button at a place and holds it there, for a drag that
    /// is looked at on its way: [`Self::hover`] carries on, [`Self::let_go`]
    /// ends it.
    pub fn hold(&self, x: f32, y: f32) -> Result<()> {
        self.devctl.post(
            "pointer",
            &json!({"x": x, "y": y, "button": "left", "hold": true}),
        )?;
        Ok(())
    }

    /// Lets go of what [`Self::hold`] pressed.
    pub fn let_go(&self) -> Result<()> {
        self.devctl.post("pointer", &json!({"release": true}))?;
        Ok(())
    }

    /// Spins the wheel over a target, `lines` down (negative: up).
    pub fn scroll(&self, over: impl Into<Target>, lines: f32) -> Result<()> {
        self.hover(over)?;
        self.devctl.post("scroll", &json!({"y": -lines}))?;
        Ok(())
    }

    /// Presses and releases a key, with its modifiers.
    pub fn press(&self, key: impl Into<Key>) -> Result<()> {
        self.devctl.post("key", &key.into().body())?;
        Ok(())
    }

    /// Types text into whatever has the keyboard.
    pub fn type_text(&self, words: &str) -> Result<()> {
        self.devctl.post("text", &json!({"text": words}))?;
        Ok(())
    }

    /// Resizes the window and waits for the new layout to come to rest.
    pub fn resize(&mut self, viewport: Viewport) -> Result<Screen> {
        if self.resized_by_sway(viewport)? {
            self.confirm_size(viewport)?;
            return self.settled();
        }
        let size = json!({"width": viewport.width, "height": viewport.height});
        self.devctl.post("window", &size)?;
        if self.confirm_size(viewport).is_err() {
            // A size event already on its way may put the window back.
            eprintln!("{viewport} was dropped by the window, asked for again");
            self.devctl.post("window", &size)?;
            self.confirm_size(viewport)?;
        }
        self.settled()
    }

    /// Under sway (a machine without a screen) the compositor is asked for the
    /// size, over the socket `SWAYSOCK` names. A window that asks for itself is
    /// offered its old size again with every frame, and never keeps either.
    fn resized_by_sway(&self, viewport: Viewport) -> Result<bool> {
        if std::env::var_os("SWAYSOCK").is_none() {
            return Ok(false);
        }
        let pid = self.pid().context("no client to resize")?;
        let Viewport { width, height, .. } = viewport;
        let command = format!("[pid={pid}] resize set {width} px {height} px");
        let status = Command::new("swaymsg").arg("-q").arg(&command).status()?;
        ensure!(status.success(), "sway refused `{command}`");
        Ok(true)
    }

    /// Runs `check` at every viewport in turn and fails naming each one it
    /// failed at, with a screenshot and the screen's reading for each;
    /// the window is put back to the size it had.
    pub fn across(
        &mut self,
        viewports: &[Viewport],
        mut check: impl FnMut(&mut Self, Viewport) -> Result<()>,
    ) -> Result<()> {
        let home = self.viewport;
        let mut failed = Vec::new();
        for &viewport in viewports {
            let outcome = self.resize(viewport).and_then(|_| check(self, viewport));
            if let Err(error) = outcome {
                if let Ok(screen) = self.screen() {
                    self.keep(&format!("failure-{}", viewport.name), &screen);
                }
                let _ = self.screenshot(&format!("failure-{}", viewport.name));
                failed.push(format!("at {viewport}: {error:#}"));
            }
        }
        self.resize(home)?;
        if failed.is_empty() {
            return Ok(());
        }
        bail!(
            "failed at {} of {} viewports:\n{}",
            failed.len(),
            viewports.len(),
            failed.join("\n")
        )
    }

    /// Saves a screenshot as `<n>-<name>.png` in the test's directory.
    pub fn screenshot(&mut self, name: &str) -> Result<PathBuf> {
        self.shots += 1;
        let path = self.dir.join(format!("{:02}-{name}.png", self.shots));
        self.devctl
            .post_within("screenshot", &json!({"path": path}), SHOT)?;
        Ok(path)
    }

    /// Begin a native video capture. The caller can drive the client between
    /// this request and `finish_clip` without blocking the render thread.
    pub fn start_clip(&self, length_ms: u32) -> Result<String> {
        let start = self.devctl.post(
            "recording/start",
            &json!({"duration_ms": length_ms, "fps": 24, "video": true}),
        )?;
        let id = start["recording"]["id"]
            .as_str()
            .context("missing recording id")?;
        Ok(id.to_owned())
    }

    /// Poll an isolated clip, optionally sampling the scene during capture.
    /// Only take the file belonging to this request from the recorder.
    pub fn finish_clip(
        &self,
        id: &str,
        name: &str,
        mut sample: impl FnMut() -> Result<()>,
    ) -> Result<()> {
        ensure!(id.len() == 36 && id.bytes().all(|b| b.is_ascii_hexdigit() || b == b'-'));
        let directory = std::env::temp_dir().join(format!("baylee-recording-{id}"));
        let deadline = Instant::now() + Duration::from_secs(60);
        loop {
            ensure!(Instant::now() < deadline, "{name} recording timed out");
            std::thread::sleep(Duration::from_millis(150));
            let response = self
                .devctl
                .get("recording/status", Duration::from_secs(8))?;
            let status = &response["recording"];
            ensure!(status["id"] == id && status["error"].is_null(), "{status}");
            match status["phase"].as_str() {
                Some("starting" | "draining") => {}
                Some("capturing") => sample()?,
                Some("complete") => {
                    ensure!(
                        status["reason"] == "duration"
                            && status["written"].as_u64().is_some_and(|n| n >= 8),
                        "{status}"
                    );
                    let recording = directory.join("recording.mp4");
                    ensure!(
                        directory.symlink_metadata()?.is_dir()
                            && recording.symlink_metadata()?.is_file()
                    );
                    ensure!(
                        fs::copy(recording, self.dir.join(format!("{name}.mp4")))? > 32,
                        "empty recording"
                    );
                    return Ok(());
                }
                _ => bail!("unexpected recording status: {status}"),
            }
        }
    }

    /// Stops or restarts the game clock (`Time<Virtual>`).
    pub fn pause(&self, paused: bool) -> Result<()> {
        self.devctl.post("pause", &json!({"paused": paused}))?;
        Ok(())
    }

    /// Slows the game clock (`0 < speed`; 1 is real time).
    pub fn timescale(&self, speed: f32) -> Result<()> {
        self.devctl.post("timescale", &json!({"speed": speed}))?;
        Ok(())
    }

    /// Lets a paused clock run for `frames` rendered frames.
    pub fn step(&self, frames: u32) -> Result<()> {
        self.devctl
            .post_within("step", &json!({"frames": frames}), SHOT)?;
        Ok(())
    }

    /// Where a target is drawn now, refusing a miss or an ambiguity.
    pub fn locate(&self, target: &Target) -> Result<Rect> {
        let screen = self.screen()?;
        screen
            .locate(target)
            .inspect_err(|_| self.keep("miss", &screen))
    }

    /// Writes a screen's reading next to the test's logs, for the reader of
    /// a failure. Best effort: the failure being reported matters more.
    pub fn keep(&self, name: &str, screen: &Screen) {
        let _ = fs::write(
            self.dir.join(format!("{name}.state.json")),
            serde_json::to_vec_pretty(&screen.recording()).unwrap_or_default(),
        );
    }

    /// Asks nothing more and waits for the client to close itself
    /// (`BAYLEE_DEV_IDLE_EXIT`), as a run that has to reach its exit handlers
    /// must: a profile's counts are written there. `close` kills it.
    ///
    /// # Errors
    /// When it has not gone by `within` (it is then killed), or left with an
    /// error.
    pub fn finish(mut self, within: Duration) -> Result<()> {
        let started = Instant::now();
        let Some(child) = self.child.as_mut() else {
            return Ok(());
        };
        while started.elapsed() < within {
            if let Some(status) = child.try_wait().context("the client's exit")? {
                self.child = None;
                ensure!(status.success(), "the client ended with {status}");
                return refused(self.devctl.port());
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        bail!("the client did not close itself within {within:?}")
    }

    /// Quits the client and starts it again over the files it left, as the
    /// player's next visit.
    pub fn restart(&mut self, launch: &Launch) -> Result<()> {
        self.stop()?;
        refused(self.devctl.port())?;
        let shots = self.shots;
        *self = Self::start(&self.binary, launch, &self.dir)?;
        self.shots = shots;
        Ok(())
    }

    /// Kills the client, waits for it and proves its port closed.
    pub fn close(mut self) -> Result<()> {
        self.stop()?;
        refused(self.devctl.port())
    }

    fn stop(&mut self) -> Result<()> {
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            child
                .wait()
                .context("the client's exit could not be confirmed")?;
        }
        Ok(())
    }
}

impl Drop for Client {
    fn drop(&mut self) {
        let _ = self.stop();
    }
}

fn number(value: &Value, key: &str) -> f32 {
    value[key].as_f64().unwrap_or(0.0) as f32
}

fn free_port() -> Result<u16> {
    let listener = TcpListener::bind("127.0.0.1:0").context("no free loopback port")?;
    Ok(listener.local_addr()?.port())
}

/// Proves a loopback port refuses connections; a timeout proves nothing.
fn refused(port: u16) -> Result<()> {
    let address = SocketAddr::from(([127, 0, 0, 1], port));
    match TcpStream::connect_timeout(&address, Duration::from_secs(5)) {
        Ok(_) => bail!("the client's harness still listens on {port}"),
        Err(e) if e.kind() == ErrorKind::ConnectionRefused => Ok(()),
        Err(e) => bail!("probing the client's port failed: {e}"),
    }
}

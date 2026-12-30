//! The browser client by hand: a page, a mouse, a keyboard and a clock, one
//! command a line on standard input. What `dev-control` is to the desktop
//! client, from outside: nothing of it is in the build that is driven.

use std::collections::HashMap;
use std::io::{BufRead, Write};
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

use anyhow::{Context, Result, bail};
use serde_json::{Value, json};

use super::STAGE;
use super::chrome::{Browser, Tab};
use super::page::Server;

/// Counts frames, long tasks and the GPU's work inside the page.
const WATCH: &str = include_str!("watch.js");

pub(super) struct Drive {
    server: Server,
    browser: Browser,
    tab: Tab,
    shots: PathBuf,
}

/// How the browser shows the page.
pub(super) struct Look {
    pub(super) size: (u32, u32),
    /// The device pixel ratio.
    pub(super) scale: f64,
    /// Drawn without a GPU.
    pub(super) software: bool,
}

/// What the page's frames cost over a while, in milliseconds.
#[derive(serde::Serialize)]
pub(super) struct Cost {
    /// Pictures drawn, and how many a second.
    frames: usize,
    per_second: f64,
    /// The display's own refreshes a second, as the page saw them.
    refresh: f64,
    /// Between two pictures.
    apart: [f64; 4],
    /// The main thread's time for each: its animation frames and timers.
    main: [f64; 4],
    /// Of the GPU, from the hand-over to the end of the work.
    gpu: [f64; 4],
    long_tasks: usize,
    longest_task: f64,
    /// The page's JavaScript objects, and the client's own memory.
    heap_mb: f64,
    wasm_mb: f64,
    /// What the page's process and the browser's GPU process hold, now and at
    /// their highest: their footprint, without what the browser has given back
    /// and the system has not yet taken.
    page_mb: Held,
    gpu_mb: Held,
}

/// A process's memory in megabytes; 0 where the system does not say.
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize)]
struct Held {
    now: f64,
    peak: f64,
}

/// Median, 95th and 99th percentile and the most.
fn spread(mut of: Vec<f64>) -> [f64; 4] {
    if of.is_empty() {
        return [0.0; 4];
    }
    of.sort_by(f64::total_cmp);
    let at = |share: f64| {
        #[allow(
            clippy::cast_possible_truncation,
            clippy::cast_precision_loss,
            clippy::cast_sign_loss
        )] // An index into a list this machine holds.
        let index = ((of.len() - 1) as f64 * share).round() as usize;
        (of[index] * 100.0).round() / 100.0
    };
    [at(0.5), at(0.95), at(0.99), at(1.0)]
}

impl Drive {
    pub(super) fn start(
        root: &Path,
        dist: &Path,
        program: &Path,
        gateway: Option<SocketAddr>,
        own: Option<super::page::Own>,
        look: &Look,
        shots: PathBuf,
    ) -> Result<Self> {
        let server = Server::before(root, dist, gateway, own, HashMap::new())?;
        Self::before(server, program, look, shots)
    }

    /// As [`Self::start`], on a page's host that stands already.
    pub(super) fn before(
        server: Server,
        program: &Path,
        look: &Look,
        shots: PathBuf,
    ) -> Result<Self> {
        let Look {
            size,
            scale,
            software,
        } = *look;
        let mut browser = Browser::start_sized(program, software, size, scale)?;
        let tab = browser.open("about:blank")?;
        let watch = json!({"source": WATCH});
        browser.call(Some(&tab), "Page.addScriptToEvaluateOnNewDocument", &watch)?;
        let metrics =
            json!({"width": size.0, "height": size.1, "deviceScaleFactor": 0, "mobile": false});
        browser.call(Some(&tab), "Emulation.setDeviceMetricsOverride", &metrics)?;
        std::fs::create_dir_all(&shots)?;
        Ok(Self {
            server,
            browser,
            tab,
            shots,
        })
    }

    /// Obeys the lines of `orders` until `quit` or their end.
    pub(super) fn obey(
        &mut self,
        orders: impl Iterator<Item = std::io::Result<String>>,
    ) -> Result<()> {
        for line in orders {
            let line = line?;
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if line == "quit" {
                break;
            }
            let said = match self.order(line) {
                Ok(said) => said,
                Err(error) => format!("error: {error:#}"),
            };
            let mut out = std::io::stdout().lock();
            writeln!(out, "> {line}\n{said}")?;
            out.flush()?;
        }
        Ok(())
    }

    pub(super) const fn server(&self) -> &Server {
        &self.server
    }

    /// [`Browser::stands_in`] for the driven page.
    pub(super) fn stands_in(&mut self, files: HashMap<String, Vec<u8>>) -> Result<()> {
        self.browser.stands_in(&self.tab, files)
    }

    /// What was asked of the stand-in since it was last given its files.
    pub(super) fn asked_outside(&self) -> &[String] {
        self.browser.asked_outside()
    }

    /// How many lines with `words` in them the page has logged.
    pub(super) fn logged(&mut self, words: &str) -> Result<usize> {
        // What the browser says, and what it asks of the stand-in, is heard
        // while it is being asked something.
        self.evaluate("0")?;
        let lines = self.browser.logged(&self.tab);
        Ok(lines.filter(|line| line.contains(words)).count())
    }

    pub(super) fn evaluate(&mut self, script: &str) -> Result<Value> {
        self.browser.evaluate(&self.tab, script)
    }

    pub(super) fn order(&mut self, line: &str) -> Result<String> {
        let (what, rest) = line.split_once(' ').unwrap_or((line, ""));
        let rest = rest.trim();
        let words: Vec<&str> = rest.split_whitespace().collect();
        match what {
            "go" => {
                let url = self.server.url(&format!("{}{rest}", self.server.door()));
                self.browser.go(&self.tab, &url)?;
                Ok(String::new())
            }
            "drawn" => self.drawn(Duration::from_secs(120)),
            "sleep" => {
                std::thread::sleep(Duration::from_secs_f64(rest.parse()?));
                Ok(String::new())
            }
            "shot" => {
                let png = self.browser.picture(&self.tab)?;
                let path = self.shots.join(format!("{rest}.png"));
                std::fs::write(&path, png)?;
                Ok(path.display().to_string())
            }
            "move" | "down" | "up" | "click" | "wheel" => self.mouse(what, &words),
            "drag" => self.drag(&words),
            "key" => self.key(&words),
            "type" => {
                self.browser
                    .call(Some(&self.tab), "Input.insertText", &json!({"text": rest}))?;
                Ok(String::new())
            }
            // A password of a stack on this machine, which no log repeats.
            "typefile" => {
                let text = std::fs::read_to_string(rest).context("nothing to type there")?;
                let text = json!({"text": text.trim_end()});
                self.browser
                    .call(Some(&self.tab), "Input.insertText", &text)?;
                Ok(String::new())
            }
            "size" => {
                let [width, height] = numbers(&words)?;
                let metrics = json!({"width": width, "height": height, "deviceScaleFactor": 0, "mobile": false});
                self.browser.call(
                    Some(&self.tab),
                    "Emulation.setDeviceMetricsOverride",
                    &metrics,
                )?;
                Ok(String::new())
            }
            "phone" | "tap" | "compose" => self.phone(what, rest, &words),
            "eval" => Ok(self.browser.evaluate(&self.tab, rest)?.to_string()),
            // One of the browser's own, `Emulation.setEmulatedMedia {…}`.
            "cdp" => {
                let (method, params) = rest.split_once(' ').unwrap_or((rest, "{}"));
                let params = serde_json::from_str(params)?;
                let said = self.browser.call(Some(&self.tab), method, &params)?;
                Ok(said.to_string())
            }
            "watch" => {
                let seconds: f64 = rest.parse()?;
                Ok(serde_json::to_string(&self.cost(seconds)?)?)
            }
            "profile" => self.profile(rest),
            "log" => Ok(self.browser.log(&self.tab)),
            "complaints" => {
                let mut said = self.browser.complaints(&self.tab);
                // A page whose renderer stopped logs nothing: it puts its own
                // notice in the game's place.
                let notice = self.browser.evaluate(
                    &self.tab,
                    "document.getElementById('baylee-unsupported')?.innerText ?? ''",
                )?;
                said.extend(
                    notice
                        .as_str()
                        .filter(|text| !text.is_empty())
                        .map(str::to_owned),
                );
                Ok(said.join("\n"))
            }
            "files" => Ok(format!(
                "{} files, {} kB, missing {:?}",
                self.server.files(),
                self.server.bytes() / 1000,
                self.server.missing()
            )),
            _ => bail!("no such order"),
        }
    }

    /// `phone width height`: that size, with a finger for a pointer (its pixels
    /// come with the browser: the canvas does not follow an emulated ratio). `tap x y [seconds]`: the finger, for that long. `compose text`:
    /// what an input method shows before it writes; `type` ends it.
    fn phone(&mut self, what: &str, rest: &str, words: &[&str]) -> Result<String> {
        let mut rests = 0.0;
        let orders = match what {
            "phone" => {
                let [width, height] = numbers(words)?;
                let metrics = json!({"width": width, "height": height, "deviceScaleFactor": 0, "mobile": true});
                let touch = json!({"enabled": true, "maxTouchPoints": 5});
                vec![
                    ("Emulation.setDeviceMetricsOverride", metrics),
                    ("Emulation.setTouchEmulationEnabled", touch),
                ]
            }
            "tap" => {
                let (place, long) = words.split_at(words.len().min(2));
                let [x, y] = numbers(place)?;
                rests = long.first().map_or(Ok(0.08), |long| long.parse())?;
                let down = json!({"type": "touchStart", "touchPoints": [{"x": x, "y": y}]});
                let up = json!({"type": "touchEnd", "touchPoints": []});
                vec![
                    ("Input.dispatchTouchEvent", down),
                    ("Input.dispatchTouchEvent", up),
                ]
            }
            _ => {
                let end = rest.encode_utf16().count();
                let shown = json!({"text": rest, "selectionStart": end, "selectionEnd": end});
                vec![("Input.imeSetComposition", shown)]
            }
        };
        for (method, params) in orders {
            self.browser.call(Some(&self.tab), method, &params)?;
            std::thread::sleep(Duration::from_secs_f64(std::mem::take(&mut rests)));
        }
        Ok(String::new())
    }

    /// `profile seconds [order]`: samples the main thread for so long, from
    /// just before `order` is obeyed.
    fn profile(&mut self, rest: &str) -> Result<String> {
        let (seconds, order) = rest.split_once(' ').unwrap_or((rest, ""));
        let seconds: f64 = seconds.parse()?;
        let tab = Some(&self.tab);
        self.browser.call(tab, "Profiler.enable", &json!({}))?;
        let often = json!({"interval": 500});
        self.browser
            .call(tab, "Profiler.setSamplingInterval", &often)?;
        self.browser.call(tab, "Profiler.start", &json!({}))?;
        let said = if order.is_empty() {
            String::new()
        } else {
            self.order(order)?
        };
        std::thread::sleep(Duration::from_secs_f64(seconds));
        let answer = self
            .browser
            .call(Some(&self.tab), "Profiler.stop", &json!({}))?;
        Ok(said + &super::profile::read(&answer["profile"])?)
    }

    pub(super) fn drawn(&mut self, patience: Duration) -> Result<String> {
        let began = Instant::now();
        while began.elapsed() < patience {
            if let Ok(Value::String(stage)) = self.browser.evaluate(&self.tab, STAGE)
                && stage != "loading"
            {
                return Ok(format!(
                    "{stage} after {:.2} s",
                    began.elapsed().as_secs_f64()
                ));
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        bail!("nothing drawn after {} s", patience.as_secs())
    }

    /// `move x y`, `down x y [button]`, `up …`, `click …`, `wheel x y dx dy`;
    /// a last word of `shift`, `ctrl`, `alt` or `meta` holds that key.
    fn mouse(&mut self, what: &str, words: &[&str]) -> Result<String> {
        let held = words.iter().map(|word| modifier(word)).sum::<u32>();
        let [x, y] = numbers(words)?;
        let button = words
            .iter()
            .copied()
            .find(|word| matches!(*word, "right" | "middle"))
            .unwrap_or("left");
        let say = |kind: &str, button: &str, clicks: u32| {
            json!({"type": kind, "x": x, "y": y, "button": button, "clickCount": clicks,
                "modifiers": held, "pointerType": "mouse"})
        };
        let events = match what {
            "move" => vec![say("mouseMoved", "none", 0)],
            "down" => vec![say("mousePressed", button, 1)],
            "up" => vec![say("mouseReleased", button, 1)],
            "click" => vec![
                say("mouseMoved", "none", 0),
                say("mousePressed", button, 1),
                say("mouseReleased", button, 1),
            ],
            _ => {
                let [_, _, across, along] = numbers(words)?;
                let mut turn = say("mouseWheel", "none", 0);
                turn["deltaX"] = across.into();
                turn["deltaY"] = along.into();
                vec![turn]
            }
        };
        for event in events {
            self.browser
                .call(Some(&self.tab), "Input.dispatchMouseEvent", &event)?;
            std::thread::sleep(Duration::from_millis(40));
        }
        Ok(String::new())
    }

    /// `drag x1 y1 x2 y2 seconds`: sixty steps a second with the left button.
    fn drag(&mut self, words: &[&str]) -> Result<String> {
        let [x1, y1, x2, y2, seconds] = numbers(words)?;
        let say = |kind: &str, x: f64, y: f64| json!({"type": kind, "x": x, "y": y, "button": "left", "buttons": 1, "clickCount": 1});
        let began = Instant::now();
        self.browser.call(
            Some(&self.tab),
            "Input.dispatchMouseEvent",
            &json!({"type": "mouseMoved", "x": x1, "y": y1}),
        )?;
        self.browser.call(
            Some(&self.tab),
            "Input.dispatchMouseEvent",
            &say("mousePressed", x1, y1),
        )?;
        loop {
            let share = (began.elapsed().as_secs_f64() / seconds.max(0.01)).min(1.0);
            let at = say("mouseMoved", x1 + (x2 - x1) * share, y1 + (y2 - y1) * share);
            self.browser
                .call(Some(&self.tab), "Input.dispatchMouseEvent", &at)?;
            if share >= 1.0 {
                break;
            }
            std::thread::sleep(Duration::from_millis(16));
        }
        self.browser.call(
            Some(&self.tab),
            "Input.dispatchMouseEvent",
            &say("mouseReleased", x2, y2),
        )?;
        Ok(String::new())
    }

    /// `key Enter`, `key a`, `key KeyC ctrl`: down and up.
    fn key(&mut self, words: &[&str]) -> Result<String> {
        let name = *words.first().context("which key?")?;
        let held = words[1..].iter().map(|word| modifier(word)).sum::<u32>();
        let (key, code, number, text) = key(name)?;
        let mut event = json!({"type": "keyDown", "key": key, "code": code, "modifiers": held,
            "windowsVirtualKeyCode": number});
        if held & !8 == 0
            && let Some(text) = text
        {
            event["text"] = text.into();
        }
        self.browser
            .call(Some(&self.tab), "Input.dispatchKeyEvent", &event)?;
        std::thread::sleep(Duration::from_millis(40));
        event["type"] = "keyUp".into();
        if let Some(event) = event.as_object_mut() {
            event.remove("text");
        }
        self.browser
            .call(Some(&self.tab), "Input.dispatchKeyEvent", &event)?;
        Ok(String::new())
    }

    /// Watches the page for `seconds` and says what its frames cost.
    pub(super) fn cost(&mut self, seconds: f64) -> Result<Cost> {
        let clear = "(() => { const w = window.__watch; w.drawn.length = 0; \
                     w.tasks.length = 0; w.work.length = 0; w.refresh.length = 0; })()";
        self.browser.evaluate(&self.tab, clear)?;
        std::thread::sleep(Duration::from_secs_f64(seconds));
        let seen = self.browser.evaluate(
            &self.tab,
            "({drawn: window.__watch.drawn, refresh: window.__watch.refresh.length, tasks: window.__watch.tasks, work: window.__watch.work, \
              heap: performance.memory?.usedJSHeapSize ?? 0, \
              wasm: window.__watch.memory?.buffer.byteLength ?? 0})",
        )?;
        let held = self.held()?;
        let pairs = |name: &str| -> Vec<(f64, f64)> {
            seen[name]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|pair| Some((pair[0].as_f64()?, pair[1].as_f64()?)))
                .collect()
        };
        let (frames, tasks, work) = (pairs("drawn"), pairs("tasks"), pairs("work"));
        let megabytes = |name: &str| (seen[name].as_f64().unwrap_or(0.0) / 1e6).round();
        #[allow(clippy::cast_precision_loss)] // A few thousand frames.
        let per_second = (frames.len() as f64 / seconds * 10.0).round() / 10.0;
        Ok(Cost {
            frames: frames.len(),
            per_second,
            refresh: (seen["refresh"].as_f64().unwrap_or(0.0) / seconds * 10.0).round() / 10.0,
            apart: spread(frames.windows(2).map(|w| w[1].0 - w[0].0).collect()),
            main: spread(frames.iter().map(|frame| frame.1).collect()),
            gpu: spread(work.iter().map(|work| work.1).collect()),
            long_tasks: tasks.len(),
            longest_task: tasks.iter().map(|task| task.1).fold(0.0, f64::max),
            heap_mb: megabytes("heap"),
            wasm_mb: megabytes("wasm"),
            page_mb: held[0],
            gpu_mb: held[1],
        })
    }

    /// Megabytes in memory: the largest page process, and the GPU's.
    fn held(&mut self) -> Result<[Held; 2]> {
        let list = self
            .browser
            .call(None, "SystemInfo.getProcessInfo", &json!({}))?;
        let mut held = [Held::default(); 2];
        for process in list["processInfo"].as_array().into_iter().flatten() {
            let slot = match process["type"].as_str() {
                Some("renderer") => 0,
                Some("GPU") => 1,
                _ => continue,
            };
            let Some(id) = process["id"].as_u64() else {
                continue;
            };
            let footprint = footprint(id);
            if footprint.now > held[slot].now {
                held[slot] = footprint;
            }
        }
        Ok(held)
    }
}

/// The resident size counts pages the browser gave back and misses most of the
/// graphics' own, so each system is asked for the figure that means "held".
fn footprint(process: u64) -> Held {
    if cfg!(target_os = "macos") {
        let said = Command::new("footprint").arg(process.to_string()).output();
        let said = said.map_or_default(|said| said.stdout);
        let said = String::from_utf8_lossy(&said);
        return Held {
            now: figure(&said, "phys_footprint:"),
            peak: figure(&said, "phys_footprint_peak:"),
        };
    }
    let read =
        |file: &str| std::fs::read_to_string(format!("/proc/{process}/{file}")).unwrap_or_default();
    Held {
        now: figure(&read("smaps_rollup"), "Pss:"),
        peak: figure(&read("status"), "VmHWM:"),
    }
}

/// The megabytes on the line that begins with `name`, `123 MB`.
fn figure(said: &str, name: &str) -> f64 {
    let line = said
        .lines()
        .find_map(|line| line.trim_start().strip_prefix(name));
    let mut words = line.unwrap_or_default().split_ascii_whitespace();
    let number: f64 = words.next().and_then(|n| n.parse().ok()).unwrap_or(0.0);
    let megabytes = match words.next() {
        Some("KB" | "kB") => number / 1000.0,
        Some("GB") => number * 1000.0,
        _ => number,
    };
    megabytes.round()
}

/// The first `N` numbers among `words`.
fn numbers<const N: usize>(words: &[&str]) -> Result<[f64; N]> {
    let found: Vec<f64> = words
        .iter()
        .filter_map(|word| word.parse().ok())
        .take(N)
        .collect();
    found
        .try_into()
        .map_err(|_| anyhow::anyhow!("{N} numbers are needed"))
}

/// The protocol's bit for a held key, 0 for any other word.
fn modifier(word: &str) -> u32 {
    match word {
        "alt" => 1,
        "ctrl" => 2,
        "meta" => 4,
        "shift" => 8,
        _ => 0,
    }
}

/// A key's value, its place on the board, its number and what it types.
fn key(name: &str) -> Result<(String, String, u32, Option<String>)> {
    let named = |key: &str, code: &str, number: u32, text: Option<&str>| {
        (
            key.to_owned(),
            code.to_owned(),
            number,
            text.map(str::to_owned),
        )
    };
    if let Some(number) = name.strip_prefix('F').and_then(|n| n.parse::<u32>().ok())
        && (1..=12).contains(&number)
    {
        return Ok(named(name, name, 111 + number, None));
    }
    let mut letters = name.strip_prefix("Key").unwrap_or(name).chars();
    if let (Some(letter), None) = (letters.next(), letters.next())
        && letter.is_ascii_alphanumeric()
    {
        let (upper, lower) = (letter.to_ascii_uppercase(), letter.to_ascii_lowercase());
        let code = if letter.is_ascii_digit() {
            format!("Digit{letter}")
        } else {
            format!("Key{upper}")
        };
        return Ok((
            lower.to_string(),
            code,
            u32::from(upper),
            Some(lower.to_string()),
        ));
    }
    Ok(match name {
        "Enter" => named("Enter", "Enter", 13, Some("\r")),
        "Escape" => named("Escape", "Escape", 27, None),
        "Space" => named(" ", "Space", 32, Some(" ")),
        "Tab" => named("Tab", "Tab", 9, None),
        "Backspace" => named("Backspace", "Backspace", 8, None),
        "Left" => named("ArrowLeft", "ArrowLeft", 37, None),
        "Up" => named("ArrowUp", "ArrowUp", 38, None),
        "Right" => named("ArrowRight", "ArrowRight", 39, None),
        "Down" => named("ArrowDown", "ArrowDown", 40, None),
        "Shift" => named("Shift", "ShiftLeft", 16, None),
        "Alt" => named("Alt", "AltLeft", 18, None),
        "Control" => named("Control", "ControlLeft", 17, None),
        "Slash" => named("/", "Slash", 191, Some("/")),
        "PageUp" => named("PageUp", "PageUp", 33, None),
        "PageDown" => named("PageDown", "PageDown", 34, None),
        "Home" => named("Home", "Home", 36, None),
        "End" => named("End", "End", 35, None),
        "Delete" => named("Delete", "Delete", 46, None),
        _ => bail!("the key {name:?} has no name here"),
    })
}

pub(super) fn orders() -> Result<impl Iterator<Item = std::io::Result<String>>> {
    // Let the owner unwind and reap Chrome even when stdin stays open
    // after the terminal disappears.
    let (send, receive) = std::sync::mpsc::sync_channel(1);
    let stop = send.clone();
    ctrlc::set_handler(move || {
        let _ = stop.send(None);
    })?;
    std::thread::Builder::new()
        .name("web drive input".into())
        .spawn(move || {
            for line in std::io::stdin().lock().lines() {
                if send.send(Some(line)).is_err() {
                    return;
                }
            }
            let _ = send.send(None);
        })?;
    Ok(receive.into_iter().map_while(std::convert::identity))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[cfg(unix)]
    fn closing_the_terminal_lets_the_browser_owner_clean_up() -> Result<()> {
        use std::process::Stdio;
        const CHILD: &str = "BAYLEE_DRIVE_CLEANUP_TEST";
        if let Some(dir) = std::env::var_os(CHILD) {
            let mut input = orders()?;
            std::fs::write(Path::new(&dir).join("ready"), [])?;
            assert!(input.next().is_none());
            return Ok(());
        }
        let dir = tempfile::tempdir()?;
        let mut child = Command::new(std::env::current_exe()?)
            .arg("closing_the_terminal_lets_the_browser_owner_clean_up")
            .env(CHILD, dir.path())
            .stdin(Stdio::piped())
            .spawn()?;
        let before = Instant::now();
        while !dir.path().join("ready").exists() && before.elapsed() < Duration::from_secs(10) {
            std::thread::sleep(Duration::from_millis(10));
        }
        let ready = dir.path().join("ready").exists();
        let sent = Command::new("kill")
            .args(["-HUP", &child.id().to_string()])
            .status();
        let before = Instant::now();
        while before.elapsed() < Duration::from_secs(5) {
            if let Some(status) = child.try_wait()? {
                assert!(ready && sent?.success() && status.success(), "{status}");
                return Ok(());
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        let _ = child.kill();
        child.wait()?;
        bail!("still reading orders after hangup")
    }

    #[test]
    fn both_systems_figures_are_read_in_megabytes() {
        let mac =
            "Auxiliary data:\n    phys_footprint: 1193 MB\n    phys_footprint_peak: 2719 MB\n";
        assert!((figure(mac, "phys_footprint:") - 1193.0).abs() < 0.5);
        assert!((figure(mac, "phys_footprint_peak:") - 2719.0).abs() < 0.5);
        assert!((figure("Rss: 9 kB\nPss:   2048000 kB\n", "Pss:") - 2048.0).abs() < 0.5);
        assert!(figure("", "Pss:").abs() < 0.5);
    }

    #[test]
    fn a_spread_names_the_middle_the_slow_and_the_slowest() {
        let of = (1..=100).map(f64::from).collect();
        assert_eq!(spread(of), [51.0, 95.0, 99.0, 100.0]);
        assert_eq!(spread(Vec::new()), [0.0; 4]);
    }

    #[test]
    fn keys_have_the_names_a_browser_gives_them() {
        assert_eq!(key("KeyC").unwrap().1, "KeyC");
        assert_eq!(key("c").unwrap(), key("KeyC").unwrap());
        assert_eq!(key("5").unwrap().1, "Digit5");
        assert_eq!(key("F11").unwrap().2, 122);
        assert!(key("Nothing").is_err());
    }
}

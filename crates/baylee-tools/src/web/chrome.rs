//! Headless Chrome over its own protocol (`DevTools`), for one run: a profile of
//! its own, gone with it, and no browser left behind.

use std::collections::HashMap;
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use anyhow::{Context, Result, bail};
use base64::Engine as _;
use serde_json::{Value, json};
use tungstenite::{Message, WebSocket};

/// How long one command may take.
const ANSWER: Duration = Duration::from_secs(60);

/// How many lines of its log a failure shows.
const LOGGED: usize = 25;

/// Where newer artwork is published. No check asks there: what stands there
/// today is no part of one.
pub(super) const OUTSIDE: &str = "https://raw.githubusercontent.com";

/// winit leaves Rust's `main` by throwing this, and the browser goes on.
const CONTROL_FLOW: &str = "Using exceptions for control flow";

pub(super) struct Browser {
    process: Child,
    profile: tempfile::TempDir,
    socket: WebSocket<TcpStream>,
    next: u64,
    events: Vec<Value>,
    /// What [`Browser::stands_in`] answers with, and what was asked of it.
    outside: HashMap<String, Vec<u8>>,
    asked: Vec<String>,
}

/// One open page.
pub(super) struct Tab {
    target: String,
    session: String,
}

/// The first of the usual browsers that is installed.
pub(super) fn find() -> Result<PathBuf> {
    let named = [
        "google-chrome",
        "google-chrome-stable",
        "chromium",
        "chrome",
    ];
    std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default())
        .flat_map(|dir| named.map(|name| dir.join(name)))
        .chain([PathBuf::from(
            "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
        )])
        .find(|path| path.is_file())
        .context("no Chrome here; name one with --chrome")
}

impl Browser {
    pub(super) fn start(program: &Path, software: bool) -> Result<Self> {
        Self::start_sized(program, software, (1280, 800), 1.0)
    }

    /// As [`Self::start`], with a window of `size` logical pixels on a display
    /// of `scale` pixels to each. The scale is the browser's own: one put on
    /// through the protocol leaves the canvas at half its pixels.
    pub(super) fn start_sized(
        program: &Path,
        software: bool,
        size: (u32, u32),
        scale: f64,
    ) -> Result<Self> {
        let profile = tempfile::tempdir()?;
        let mut command = Command::new(program);
        command
            .arg(format!("--user-data-dir={}", profile.path().display()))
            .args([
                "--headless=new",
                "--remote-debugging-port=0",
                "--no-first-run",
                "--no-default-browser-check",
                "--disable-background-networking",
                "--disable-component-update",
                "--mute-audio",
                // `OUTSIDE`: the page asks, and hears that nobody is there.
                "--host-resolver-rules=MAP raw.githubusercontent.com ~NOTFOUND",
                // The page is not in front of anyone: without these a tab that
                // is not the last one opened draws nothing.
                "--disable-renderer-backgrounding",
                "--disable-backgrounding-occluded-windows",
                "--disable-background-timer-throttling",
            ])
            .arg(format!("--window-size={},{}", size.0, size.1))
            .arg(format!("--force-device-scale-factor={scale}"));
        if software {
            command.args([
                "--enable-unsafe-webgpu",
                "--enable-features=Vulkan",
                "--use-webgpu-adapter=swiftshader",
                // And what puts the picture on the page: without these a
                // Linux without a GPU has no adapter at all.
                "--use-vulkan=swiftshader",
                "--use-angle=swiftshader",
            ]);
        }
        // Ubuntu's runners allow no unprivileged user namespaces, which
        // Chrome's sandbox is made of. The one page it opens is our own.
        if std::env::var_os("CI").is_some() {
            command.arg("--no-sandbox");
        }
        let mut process = command
            .arg("about:blank")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .with_context(|| program.display().to_string())?;
        let connected = endpoint(profile.path(), &mut process).and_then(|(port, path)| {
            let stream = TcpStream::connect(("127.0.0.1", port))?;
            stream.set_read_timeout(Some(ANSWER))?;
            let url = format!("ws://127.0.0.1:{port}{path}");
            let (socket, _) = tungstenite::client(url, stream)
                .map_err(|error| anyhow::anyhow!("no DevTools connection: {error}"))?;
            // From here on a read that brings nothing only looks at the clock.
            let brief = Some(Duration::from_millis(200));
            socket.get_ref().set_read_timeout(brief)?;
            Ok(socket)
        });
        match connected {
            Ok(socket) => Ok(Self {
                process,
                profile,
                socket,
                next: 0,
                events: Vec::new(),
                outside: HashMap::new(),
                asked: Vec::new(),
            }),
            Err(error) => {
                let _ = process.kill();
                let _ = process.wait();
                Err(error)
            }
        }
    }

    pub(super) fn open(&mut self, url: &str) -> Result<Tab> {
        let made = self.call(None, "Target.createTarget", &json!({"url": "about:blank"}))?;
        let target = text(&made, "targetId")?;
        let attached = self.call(
            None,
            "Target.attachToTarget",
            &json!({"targetId": target, "flatten": true}),
        )?;
        let tab = Tab {
            target,
            session: text(&attached, "sessionId")?,
        };
        for domain in ["Page", "Runtime", "Log"] {
            self.call(Some(&tab), &format!("{domain}.enable"), &json!({}))?;
        }
        self.go(&tab, url)?;
        Ok(tab)
    }

    pub(super) fn go(&mut self, tab: &Tab, url: &str) -> Result<()> {
        let went = self.call(Some(tab), "Page.navigate", &json!({"url": url}))?;
        match went["errorText"].as_str() {
            Some(error) => bail!("{url}: {error}"),
            None => Ok(()),
        }
    }

    /// From now on this test answers in the place of [`OUTSIDE`], with `files`
    /// by their addresses and 404 for any other. Nothing reaches the network.
    pub(super) fn stands_in(&mut self, tab: &Tab, files: HashMap<String, Vec<u8>>) -> Result<()> {
        (self.outside, self.asked) = (files, Vec::new());
        let all = json!({"patterns": [{"urlPattern": format!("{OUTSIDE}/*")}]});
        self.call(Some(tab), "Fetch.enable", &all)?;
        Ok(())
    }

    /// What was asked of the stand-in since it was last given its files.
    pub(super) fn asked_outside(&self) -> &[String] {
        &self.asked
    }

    /// Answers one request held for the stand-in. Nobody waits for the
    /// browser's word on it.
    fn stand_in(&mut self, held: &Value) -> Result<()> {
        let url = text(&held["params"]["request"], "url")?;
        let found = self.outside.get(&url);
        let body = base64::engine::general_purpose::STANDARD.encode(found.map_or(&[][..], |f| f));
        self.next += 1;
        let answer = json!({
            "id": self.next,
            "sessionId": held["sessionId"],
            "method": "Fetch.fulfillRequest",
            "params": {
                "requestId": held["params"]["requestId"],
                "responseCode": if found.is_some() { 200 } else { 404 },
                "responseHeaders": [{"name": "Access-Control-Allow-Origin", "value": "*"}],
                "body": body,
            },
        });
        self.asked.push(url);
        self.socket.send(Message::text(answer.to_string()))?;
        Ok(())
    }

    /// Makes the tab a phone's: its first pointer is a finger.
    pub(super) fn is_touched(&mut self, tab: &Tab) -> Result<()> {
        let size = json!({"width": 390, "height": 780, "deviceScaleFactor": 1, "mobile": true});
        self.call(Some(tab), "Emulation.setDeviceMetricsOverride", &size)?;
        let touch = json!({"enabled": true, "maxTouchPoints": 5});
        self.call(Some(tab), "Emulation.setTouchEmulationEnabled", &touch)?;
        Ok(())
    }

    /// Presses Enter on whatever has the focus.
    pub(super) fn enter(&mut self, tab: &Tab) -> Result<()> {
        self.press(
            tab,
            &json!({"key": "Enter", "code": "Enter", "text": "\r", "windowsVirtualKeyCode": 13}),
        )
    }

    /// Moves the focus on.
    pub(super) fn tab_on(&mut self, tab: &Tab) -> Result<()> {
        self.press(
            tab,
            &json!({"key": "Tab", "code": "Tab", "windowsVirtualKeyCode": 9}),
        )
    }

    fn press(&mut self, tab: &Tab, key: &Value) -> Result<()> {
        for kind in ["keyDown", "keyUp"] {
            let mut key = key.clone();
            key["type"] = kind.into();
            self.call(Some(tab), "Input.dispatchKeyEvent", &key)?;
        }
        Ok(())
    }

    pub(super) fn close(&mut self, tab: &Tab) -> Result<()> {
        let target = json!({"targetId": tab.target});
        self.call(None, "Target.closeTarget", &target)?;
        self.events
            .retain(|event| event["sessionId"] != tab.session.as_str());
        Ok(())
    }

    pub(super) fn evaluate(&mut self, tab: &Tab, script: &str) -> Result<Value> {
        let asked = json!({"expression": script, "returnByValue": true, "awaitPromise": true});
        let said = self.call(Some(tab), "Runtime.evaluate", &asked)?;
        if let Some(thrown) = said.get("exceptionDetails") {
            bail!("{script}: {thrown}");
        }
        Ok(said["result"]["value"].clone())
    }

    pub(super) fn picture(&mut self, tab: &Tab) -> Result<Vec<u8>> {
        let taken = self.call(
            Some(tab),
            "Page.captureScreenshot",
            &json!({"format": "png"}),
        )?;
        Ok(base64::engine::general_purpose::STANDARD.decode(text(&taken, "data")?)?)
    }

    /// What the browser wrote down against the page: scripts that fell over,
    /// and every error it logged itself, a refusal by the policy among them.
    /// An answer of 400 and up is none of that: the host of this test plays a
    /// gateway that knows little, and counts the page's own missing files.
    pub(super) fn complaints(&mut self, tab: &Tab) -> Vec<String> {
        self.events
            .iter()
            .filter(|event| event["sessionId"] == tab.session.as_str())
            .filter_map(|event| match event["method"].as_str()? {
                "Runtime.exceptionThrown" => Some(event["params"]["exceptionDetails"].to_string()),
                "Log.entryAdded"
                    if event["params"]["entry"]["level"] == "error"
                        && event["params"]["entry"]["source"] != "network" =>
                {
                    Some(event["params"]["entry"].to_string())
                }
                "Runtime.consoleAPICalled" if event["params"]["type"] == "error" => {
                    Some(event["params"]["args"].to_string())
                }
                _ => None,
            })
            .filter(|said| !said.contains(CONTROL_FLOW))
            .collect()
    }

    /// What the client logged last, for whoever reads a failure.
    pub(super) fn log(&self, tab: &Tab) -> String {
        let said: Vec<&str> = self.logged(tab).collect();
        said[said.len().saturating_sub(LOGGED)..].join("\n")
    }

    /// Every line the client and the browser logged.
    pub(super) fn logged<'a>(&'a self, tab: &'a Tab) -> impl Iterator<Item = &'a str> {
        self.events
            .iter()
            .filter(|event| event["sessionId"] == tab.session.as_str())
            .filter_map(|event| match event["method"].as_str()? {
                "Runtime.consoleAPICalled" => event["params"]["args"][0]["value"].as_str(),
                "Log.entryAdded" => event["params"]["entry"]["text"].as_str(),
                _ => None,
            })
    }

    pub(super) fn call(
        &mut self,
        tab: Option<&Tab>,
        method: &str,
        params: &Value,
    ) -> Result<Value> {
        self.next += 1;
        let id = self.next;
        let mut message = json!({"id": id, "method": method, "params": params});
        if let Some(tab) = tab {
            message["sessionId"] = tab.session.as_str().into();
        }
        self.socket.send(Message::text(message.to_string()))?;
        let deadline = Instant::now() + ANSWER;
        while Instant::now() < deadline {
            let said = match self.socket.read() {
                Ok(Message::Text(text)) => serde_json::from_str::<Value>(&text)?,
                Ok(_) => continue,
                Err(tungstenite::Error::Io(error))
                    if matches!(
                        error.kind(),
                        std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
                    ) =>
                {
                    continue;
                }
                Err(error) => return Err(error).context("the browser is gone"),
            };
            if said["id"] == id {
                if let Some(error) = said.get("error") {
                    bail!("{method}: {error}");
                }
                return Ok(said["result"].clone());
            }
            if said["method"] == "Fetch.requestPaused" {
                self.stand_in(&said)?;
            } else if said.get("method").is_some() {
                self.events.push(said);
            }
        }
        bail!("{method} was not answered")
    }
}

impl Drop for Browser {
    fn drop(&mut self) {
        let _ = self.process.kill();
        let _ = self.process.wait();
        // Its helper processes write on for a moment, and a folder that is
        // written to is not removed: left behind, the profiles of a day's
        // checks filled a build host's `/tmp` (31.12.2026).
        for _ in 0..30 {
            let gone = std::fs::remove_dir_all(self.profile.path());
            if gone.is_ok() || !self.profile.path().exists() {
                break;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
    }
}

/// Where the browser listens, which it writes into its profile once it does.
fn endpoint(profile: &Path, process: &mut Child) -> Result<(u16, String)> {
    let file = profile.join("DevToolsActivePort");
    let deadline = Instant::now() + ANSWER;
    while Instant::now() < deadline {
        if let Ok(said) = std::fs::read_to_string(&file)
            && let Some((port, path)) = said.split_once('\n')
            && !path.trim().is_empty()
        {
            return Ok((port.trim().parse()?, path.trim().to_owned()));
        }
        if let Some(status) = process.try_wait()? {
            bail!("the browser ended at once: {status}");
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    bail!("the browser never said where it listens")
}

fn text(value: &Value, key: &str) -> Result<String> {
    value[key]
        .as_str()
        .map(str::to_owned)
        .with_context(|| format!("no {key} in {value}"))
}

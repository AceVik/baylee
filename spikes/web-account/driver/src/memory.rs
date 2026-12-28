//! What a second instance of the client's module holds, by macOS's own
//! `footprint` of the page's process: `performance.memory` counts neither
//! WebAssembly's memory nor a worker.
use super::{Front, Page};
use anyhow::{Context as _, Result};
use serde_json::{Value, json};
use std::{path::PathBuf, process::Command, time::Duration};

/// Keeps the compiled module the page starts from, for a worker to share, and
/// the worker functions of `page.js` where the page has none.
const KEEP: &str = r#"
const streamed = WebAssembly.instantiateStreaming;
WebAssembly.instantiateStreaming = async (...args) => {
  const made = await streamed(...args);
  window.compiled = made.module;
  window.exported = made.instance.exports;
  return made;
};
"#;

/// The largest page process, in MB: now and at its peak.
fn held(page: &mut Page) -> Result<[f64; 2]> {
    let list = page
        .browser
        .call(None, "SystemInfo.getProcessInfo", &json!({}))?;
    let mut most = [0.0; 2];
    for process in list["processInfo"].as_array().into_iter().flatten() {
        if process["type"] != "renderer" {
            continue;
        }
        let said = Command::new("footprint")
            .arg(process["id"].to_string())
            .output()?;
        let said = String::from_utf8_lossy(&said.stdout).into_owned();
        let read = |name: &str| {
            let line = said
                .lines()
                .find_map(|line| line.trim_start().strip_prefix(name))
                .unwrap_or_default();
            let mut words = line.split_ascii_whitespace();
            let number: f64 = words.next().and_then(|n| n.parse().ok()).unwrap_or(0.0);
            match words.next() {
                Some("KB") => number / 1000.0,
                Some("GB") => number * 1000.0,
                _ => number,
            }
        };
        let these = [read("phys_footprint:"), read("phys_footprint_peak:")];
        if these[0] > most[0] {
            most = these;
        }
    }
    Ok(most)
}

fn row(page: &mut Page, what: &str, more: Value) -> Result<()> {
    std::thread::sleep(Duration::from_secs(3));
    let [now, peak] = held(page)?;
    println!(
        "{}",
        json!({"at": what, "page process MB": now, "peak MB": peak, "more": more})
    );
    Ok(())
}

/// Asks and looks again until it is answered: a game takes longer than one
/// answer of the browser may.
fn long(page: &mut Page, name: &str, what: &str, args: &Value) -> Result<Value> {
    page.eval(&format!("window.later = null; ask({name:?}, {what:?}, ...{args}).then(said => window.later = said); 0"))?;
    loop {
        let said = page.eval("window.later")?;
        if !said.is_null() {
            return Ok(said);
        }
        std::thread::sleep(Duration::from_millis(500));
    }
}

fn host(page: &mut Page, name: &str) -> Result<()> {
    page.eval(&format!("begin({name:?}, '/host.js', window.compiled)"))?;
    Ok(())
}

pub fn run(root: PathBuf, client: PathBuf) -> Result<()> {
    let named = |end: &str| -> Result<String> {
        std::fs::read_dir(&client)?
            .flatten()
            .filter_map(|entry| entry.file_name().into_string().ok())
            .find(|name| name.starts_with("baylee-client-") && name.ends_with(end))
            .context("no built client there")
    };
    let (wasm, glue) = (named("_bg.wasm")?, named(".js")?);
    let page_js = std::fs::read_to_string(root.join("page.js"))?;
    let front = Front::start(9, root, Some(client))?;
    let origin = format!("http://127.0.0.1:{}", front.page);

    // The floor: the module, and its memory in one worker and in two.
    let mut page = Page::open(&format!("{origin}/"))?;
    row(&mut page, "an empty page", Value::Null)?;
    let took = page.eval(&format!("(async () => {{ const at = performance.now(); window.compiled = await WebAssembly.compileStreaming(fetch('/play/{wasm}')); return Math.round(performance.now() - at); }})()"))?;
    row(
        &mut page,
        "the module compiled in the page",
        json!({"ms": took}),
    )?;
    for name in ["first", "second"] {
        host(&mut page, name)?;
        let said = page.ask_host(name, "bare", &json!([]))?;
        row(&mut page, &format!("its memory in the {name} worker"), said)?;
    }
    drop(page);

    // The client itself, and the host beside it.
    let mut page = Page::open("about:blank")?;
    let source = format!("{KEEP}\n{page_js}");
    page.browser.call(
        Some(&page.tab),
        "Page.addScriptToEvaluateOnNewDocument",
        &json!({"source": source}),
    )?;
    page.browser.go(&page.tab, &format!("{origin}/play/"))?;
    std::thread::sleep(Duration::from_secs(45));
    let memory = page.eval("window.exported ? exported.memory.buffer.byteLength : null")?;
    row(
        &mut page,
        "the client in its lobby",
        json!({"its memory": memory}),
    )?;
    if std::env::args().any(|arg| arg == "--picture") {
        std::fs::write("/tmp/esika-wa-lobby.png", page.browser.picture(&page.tab)?)?;
    }
    host(&mut page, "host")?;
    let said = page.ask_host("host", "full", &json!([format!("/play/{glue}")]))?;
    row(&mut page, "a second instance beside it", said)?;
    for (seed, search) in [(42, false), (42, true), (7, true), (11, true)] {
        let dealt = page.ask_host("host", "deal", &json!([seed, search]))?;
        if !dealt["error"].is_null() {
            println!("{dealt}");
            return Ok(());
        }
        let played = long(&mut page, "host", "play", &json!([240_000]))?;
        row(
            &mut page,
            &format!("a game, seed {seed}, search {search}"),
            played,
        )?;
    }
    let memory = page.eval("exported.memory.buffer.byteLength")?;
    row(
        &mut page,
        "at the end",
        json!({"the client's memory": memory}),
    )?;
    page.eval("end('host')")?;
    row(&mut page, "the second instance ended", Value::Null)
}

impl Page {
    fn ask_host(&mut self, name: &str, what: &str, args: &Value) -> Result<Value> {
        self.eval(&format!("ask({name:?}, {what:?}, ...{args})"))
    }
}

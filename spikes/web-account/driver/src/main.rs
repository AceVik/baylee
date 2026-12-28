//! The spike's measurements (web-account, 28.12.2026), each printed as a line.
//!
//! `spike-driver account --central <central-service> --page <dir>`
//! `spike-driver memory --page <dir> --client <dist>`
mod central;
#[path = "../../../../crates/baylee-tools/src/web/chrome.rs"]
#[allow(dead_code)]
mod chrome;
mod front;
mod local;
mod memory;
mod website;

use anyhow::{Context as _, Result, bail};
use baylee_account::{Account, Endpoint, social as api, terms::TermsSubject};
use chrome::{Browser, Tab};
use front::Front;
use local::{Local, NAMES};
use serde_json::{Value, json};
use std::{
    path::PathBuf,
    sync::atomic::Ordering,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

pub struct Page {
    pub browser: Browser,
    pub tab: Tab,
}

impl Page {
    pub fn open(url: &str) -> Result<Self> {
        let mut browser = Browser::start(&chrome::find()?, false)?;
        let tab = browser.open(url)?;
        std::thread::sleep(Duration::from_millis(500));
        Ok(Self { browser, tab })
    }
    pub fn eval(&mut self, script: &str) -> Result<Value> {
        self.browser.evaluate(&self.tab, script)
    }
    fn begin(&mut self, name: &str) -> Result<Value> {
        self.eval(&format!("begin({name:?})"))
    }
    fn ask(&mut self, name: &str, what: &str, args: Value) -> Result<Value> {
        self.eval(&format!("ask({name:?}, {what:?}, ...{args})"))
    }
    /// Asks and does not wait; the answer is read as `window.later`.
    fn leave(&mut self, name: &str, what: &str, args: Value) -> Result<()> {
        self.eval(&format!(
            "ask({name:?}, {what:?}, ...{args}).then(said => window.later = said); 0"
        ))?;
        Ok(())
    }
}

fn now_ms() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs_f64()
        * 1000.0
}

fn option(name: &str) -> Option<PathBuf> {
    let mut args = std::env::args().skip_while(|arg| arg != name);
    args.next();
    args.next().map(PathBuf::from)
}

fn main() -> Result<()> {
    let page = option("--page").context("--page <dir>")?;
    match std::env::args().nth(1).as_deref() {
        Some("account") => account(page),
        Some("memory") => memory::run(page, option("--client").context("--client <dist>")?),
        _ => bail!("account or memory"),
    }
}

fn say(what: &str, value: &Value) {
    println!("{what}: {value}");
}

fn native(local: &Local, name: &str) -> Result<Account> {
    let endpoint =
        Endpoint::development(&local.endpoint()).map_err(|e| anyhow::anyhow!("{e:?}"))?;
    let mut account = Account::login(endpoint, name.into(), local.password.clone(), Vec::new())
        .map_err(|e| anyhow::anyhow!("native sign-in: {e:?}"))?;
    if let Some(terms) = account
        .central_terms()
        .map_err(|e| anyhow::anyhow!("{e:?}"))?
    {
        account
            .accept_terms(TermsSubject::Central, &terms.version)
            .map_err(|e| anyhow::anyhow!("terms: {e:?}"))?;
    }
    Ok(account)
}

fn account(page_dir: PathBuf) -> Result<()> {
    let runtime = tokio::runtime::Runtime::new()?;
    let local = Local::start(
        &option("--central").context("--central <service>")?,
        &runtime,
    )?;
    let front = Front::start(local.port, page_dir, None)?;
    let play = format!("http://127.0.0.1:{}", front.play);

    // The desktop's own, for the comparison and for the first account's tag.
    for _ in 0..3 {
        let at = Instant::now();
        let first = native(&local, NAMES[0])?;
        say(
            "native sign-in and terms, ms",
            &json!(at.elapsed().as_millis()),
        );
        first.logout().ok();
    }
    let first = native(&local, NAMES[0])?;
    let handle = first.profile_handle().context("no handle")?;
    let tag = u32::from_str_radix(handle.rsplit('#').next().unwrap_or_default(), 16)?;
    first.logout().ok();
    let second = native(&local, NAMES[1])?;

    let mut page = Page::open(&format!("http://127.0.0.1:{}/", front.page))?;
    say("browser", &page.eval("navigator.userAgent")?);
    say("worker begun", &page.begin("one")?);
    say(
        "shared memory",
        &page.ask("one", "shared", json!([]))?["said"],
    );

    // What `std` does here, each in a worker that may die of it.
    for what in [
        "std_instant",
        "std_system_time",
        "std_sleep",
        "std_thread",
        "std_recv_timeout",
    ] {
        page.begin(what)?;
        let said = page.ask(what, what, json!([]))?;
        say(what, &json!([said["said"], said["error"]]));
        page.eval(&format!("end({what:?})"))?;
    }
    page.begin("waits")?;
    for ms in [100, 700] {
        say(
            "stop, asked and took ms",
            &json!([ms, page.ask("waits", "stop", json!([ms]))?["took"]]),
        );
    }

    // The sign-in, whole, with the page's requests crossing origins.
    page.ask("one", "route", json!([local.endpoint(), play]))?;
    let sign = json!([local.endpoint(), NAMES[0], local.password]);
    for round in 0..3 {
        let before = [
            front.preflights.load(Ordering::Relaxed),
            front.asked.load(Ordering::Relaxed),
        ];
        let said = page.ask("one", "login", sign.clone())?;
        let after = [
            front.preflights.load(Ordering::Relaxed),
            front.asked.load(Ordering::Relaxed),
        ];
        say(
            "sign-in",
            &json!({"round": round, "said": said, "preflights": after[0] - before[0], "asked": after[1] - before[1]}),
        );
    }
    for what in [
        "document",
        "clock_offset",
        "accept_terms",
        "renew",
        "decks",
        "contacts",
        "chat_device",
    ] {
        say(what, &page.ask("one", what, json!([]))?);
    }
    say(
        "save",
        &page.ask(
            "one",
            "save",
            json!([r#"{"spike":{"written":"in a worker"}}"#]),
        )?,
    );
    say(
        "document after save",
        &page.ask("one", "document", json!([]))?["said"],
    );
    let first_again = page.ask("one", "login", sign.clone())?;
    say(
        "read again after a fresh sign-in",
        &json!([
            first_again["error"],
            page.ask("one", "document", json!([]))?["said"]
        ]),
    );

    // The push socket: one in the worker with the account, one in a worker of
    // its own, both with the token named as a protocol.
    let ws = format!("ws://127.0.0.1:{}/v1/ws", front.play);
    let token = page.ask("one", "token", json!([]))?["said"].clone();
    page.begin("two")?;
    page.ask("one", "socket", json!([ws]))?;
    page.ask("two", "socket", json!([ws, token]))?;
    std::thread::sleep(Duration::from_millis(1500));
    say("frames at the start, one", &page.eval("frames_of('one')")?);
    say("frames at the start, two", &page.eval("frames_of('two')")?);
    let ring = |action| -> Result<f64> {
        let at = now_ms();
        second
            .social(api::SocialRequest::Contact {
                tag,
                change: action,
            })
            .map_err(|e| anyhow::anyhow!("contact: {e:?}"))?;
        Ok(at)
    };
    let mut arrived =
        |page: &mut Page, what: &str, busy: Option<(&str, Value)>, action| -> Result<()> {
            page.eval(
                "frames_of('one').length = 0; frames_of('two').length = 0; window.later = null",
            )?;
            let begun = now_ms();
            if let Some((call, args)) = busy {
                page.leave("one", call, args)?;
                std::thread::sleep(Duration::from_millis(300));
            }
            let at = ring(action)?;
            std::thread::sleep(Duration::from_millis(4500));
            let mut row = json!({"case": what, "rung after ms": (at - begun).round()});
            for name in ["one", "two"] {
                let frames = page.eval(&format!("frames_of({name:?})"))?;
                let first = frames
                    .as_array()
                    .into_iter()
                    .flatten()
                    .find(|f| f["frame"].as_str().is_some_and(|f| f.contains("social")));
                row[name] = first.map_or(Value::Null, |f| {
                    json!((f["at"].as_f64().unwrap_or(0.0) - at).round())
                });
            }
            row["busy for"] = page.eval("window.later && window.later.took")?;
            say("push", &row);
            Ok(())
        };
    use api::ContactAction::{Remove, Request};
    arrived(&mut page, "idle", None, Request)?;
    arrived(
        &mut page,
        "stopped 3000 ms",
        Some(("stop", json!([3000]))),
        Remove,
    )?;
    arrived(&mut page, "idle", None, Request)?;
    arrived(
        &mut page,
        "reading contacts and decks",
        Some(("decks", json!([]))),
        Remove,
    )?;

    // The way a browser is meant to sign in: approved on the website, the
    // master key sealed to a key this worker made. A worker of its own, so
    // that what it holds is this way's and not Argon2's.
    let mut website = local.website();
    website.sign_in(NAMES[1], &local.password)?;
    page.begin("paired")?;
    page.ask("paired", "route", json!([local.endpoint(), play]))?;
    let (handle, secret) = website.start()?;
    let claimed = page.ask("paired", "claim", json!([local.endpoint(), handle, secret]))?;
    let code = website.approve()?;
    say(
        "paired: claimed",
        &json!({"took": claimed["took"], "error": claimed["error"], "same code on both": claimed["said"] == json!(code), "memory": claimed["memory"]}),
    );
    say(
        "paired: redeemed",
        &page.ask("paired", "redeem", json!([]))?,
    );
    say(
        "paired: document",
        &page.ask("paired", "document", json!([]))?["said"],
    );
    say(
        "paired: contacts",
        &page.ask("paired", "contacts", json!([]))?,
    );

    // A blocking request's own rules.
    say(
        "time limit 1000 ms, no answer",
        &page.ask(
            "waits",
            "blocking",
            json!(["POST", format!("{play}/silent"), "x", 1000]),
        )?,
    );
    say(
        "a redirect",
        &page.ask(
            "waits",
            "blocking",
            json!(["POST", format!("{play}/redirects"), "a secret body"]),
        )?,
    );
    say(
        "what the redirect's target got",
        &json!(*front.caught.lock().unwrap()),
    );
    say(
        "a redirect to an origin the policy does not name",
        &page.ask(
            "waits",
            "blocking",
            json!(["POST", format!("{play}/redirects-away"), "a secret body"]),
        )?,
    );
    say(
        "a redirect to the page's origin",
        &page.ask(
            "waits",
            "blocking",
            json!(["POST", format!("{play}/redirects-home"), "a secret body"]),
        )?,
    );
    say("what they got", &json!(*front.caught.lock().unwrap()));
    // Who may reach what, by policy.
    say(
        "the page to Central",
        &page.eval(&format!(
            "fetch('{play}/v1/native', {{method: 'POST'}}).then(r => r.status, String)"
        ))?,
    );
    say(
        "the worker elsewhere",
        &page.ask(
            "waits",
            "blocking",
            json!([
                "POST",
                format!("http://127.0.0.1:{}/v1/native", local.port),
                "x"
            ]),
        )?,
    );
    for said in page.browser.complaints(&page.tab) {
        println!(
            "complaint: {}",
            said.chars()
                .skip(said.find("\"text\"").unwrap_or(0))
                .take(330)
                .collect::<String>()
        );
    }
    page.ask("one", "logout", json!([])).ok();
    second.logout().ok();
    Ok(())
}
